//! Application Sinistra (Tauri 2).
//!
//! - fenêtre : l'outil web (`web/index.html`), qui détecte qu'il tourne dans l'application et
//!   affiche en plus la gestion des profils et l'état du moteur ;
//! - moteur clavier (`sinistra-engine`), démarré au lancement, avec les profils enregistrés ;
//! - icône près de l'horloge : couper / réactiver, ouvrir, quitter. Fermer la fenêtre la cache ;
//! - démarrage avec Windows (option), une seule instance à la fois ;
//! - mises à jour : l'interface compare la version à la dernière publiée sur GitHub (option),
//!   et le bouton « Télécharger » ouvre la page de téléchargement dans le navigateur.

mod store;

use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use sinistra_core::{Profile, Settings};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WindowEvent, Wry};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

/// Argument passé par le démarrage automatique : l'application démarre cachée.
const HIDDEN_ARG: &str = "--minimise";

/// Page de téléchargement de la dernière version. Adresse fixe : l'interface ne peut pas
/// faire ouvrir une autre adresse.
const PAGE_TELECHARGEMENT: &str = "https://github.com/AdamDecoudier/Sinistra/releases/latest";

/// État affiché par l'interface.
#[derive(Debug, Clone, Serialize, Default)]
struct Status {
    /// Le moteur tourne.
    moteur: bool,
    /// Le remappage est actif (sinon coupé par l'utilisateur ou Ctrl+Alt+F12).
    actif: bool,
    /// Erreur de démarrage du moteur.
    erreur: Option<String>,
    /// Programme au premier plan.
    programme: String,
    /// Profil appliqué, s'il y en a un.
    profil: Option<String>,
    /// Derniers programmes passés au premier plan, du plus récent au plus ancien, sans
    /// Sinistra ni les programmes du système (barre des tâches, menu Démarrer…), pour les
    /// associer à un profil.
    programmes_recents: Vec<String>,
}

struct AppState {
    dir: PathBuf,
    status: Mutex<Status>,
    toggle: Mutex<Option<MenuItem<Wry>>>,
    #[cfg(windows)]
    engine: Mutex<Option<sinistra_engine::Handle>>,
}

fn show_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

#[cfg(windows)]
fn own_exe() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()))
        .unwrap_or_default()
}

/// Nombre de programmes récents gardés.
const RECENT_MAX: usize = 12;

/// Programmes de Windows qui passent au premier plan quand on change de fenêtre (barre des
/// tâches, Alt+Tab, menu Démarrer, recherche…) : jamais proposés pour un profil.
const SYSTEM_PROGRAMS: &[&str] = &[
    "explorer.exe",
    "searchhost.exe",
    "searchapp.exe",
    "searchui.exe",
    "startmenuexperiencehost.exe",
    "shellexperiencehost.exe",
    "shellhost.exe",
    "applicationframehost.exe",
    "textinputhost.exe",
    "lockapp.exe",
    "dwm.exe",
];

/// Ajoute un programme en tête des programmes récents (`exe` est déjà en minuscules).
#[cfg_attr(not(windows), allow(dead_code))]
fn remember(recents: &mut Vec<String>, exe: &str, me: &str) {
    if exe.is_empty() || exe == me || SYSTEM_PROGRAMS.contains(&exe) {
        return;
    }
    recents.retain(|x| x != exe);
    recents.insert(0, exe.to_string());
    recents.truncate(RECENT_MAX);
}

/// Met à jour l'état, l'icône et l'interface.
fn publish(app: &AppHandle, change: impl FnOnce(&mut Status)) {
    let state = app.state::<AppState>();
    let status = {
        let mut s = state.status.lock().unwrap_or_else(|e| e.into_inner());
        change(&mut s);
        s.clone()
    };
    if let Some(item) = state
        .toggle
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
    {
        let label = if status.actif {
            "Couper le remappage (Ctrl+Alt+F12)"
        } else {
            "Réactiver le remappage (Ctrl+Alt+F12)"
        };
        let _ = item.set_text(label);
    }
    let _ = app.emit("etat", status);
}

fn stored_profiles(state: &AppState) -> Vec<Profile> {
    store::list(&state.dir)
        .0
        .into_iter()
        .map(|s| s.profile)
        .collect()
}

/// Envoie la liste à jour des profils au moteur.
fn reload_engine(state: &AppState) {
    #[cfg(windows)]
    if let Some(engine) = state
        .engine
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
    {
        engine.send(sinistra_engine::Command::SetProfiles(stored_profiles(
            state,
        )));
    }
    #[cfg(not(windows))]
    let _ = stored_profiles(state);
}

fn set_enabled(app: &AppHandle, on: bool) {
    #[cfg(windows)]
    {
        let state = app.state::<AppState>();
        let engine = state.engine.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(engine) = engine.as_ref() {
            engine.send(sinistra_engine::Command::SetEnabled(on));
        }
    }
    #[cfg(not(windows))]
    let _ = (app, on);
}

#[cfg(windows)]
fn start_engine(app: &AppHandle) {
    use sinistra_engine::Event;
    let state = app.state::<AppState>();
    let (tx, rx) = std::sync::mpsc::channel();
    match sinistra_engine::start(stored_profiles(&state), tx) {
        Ok(handle) => {
            // Dans la fenêtre de Sinistra elle-même, on tape toujours normalement.
            handle.send(sinistra_engine::Command::SetExcluded(vec![own_exe()]));
            *state.engine.lock().unwrap_or_else(|e| e.into_inner()) = Some(handle);
            publish(app, |s| {
                s.moteur = true;
                s.actif = true;
            });
            let app = app.clone();
            let me = own_exe();
            std::thread::spawn(move || {
                for event in rx {
                    match event {
                        Event::Foreground { exe, profile } => publish(&app, |s| {
                            remember(&mut s.programmes_recents, &exe, &me);
                            s.programme = exe;
                            s.profil = profile;
                        }),
                        Event::Enabled(on) => publish(&app, |s| s.actif = on),
                        Event::Key { .. } => {}
                    }
                }
            });
        }
        Err(e) => publish(app, |s| s.erreur = Some(e.0)),
    }
}

#[cfg(not(windows))]
fn start_engine(app: &AppHandle) {
    publish(app, |s| {
        s.erreur = Some("le moteur clavier ne fonctionne que sous Windows".into())
    });
}

fn stop_engine(app: &AppHandle) {
    #[cfg(windows)]
    if let Some(engine) = app
        .state::<AppState>()
        .engine
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
    {
        engine.stop();
    }
    #[cfg(not(windows))]
    let _ = app;
}

// ---------- Commandes appelées par l'interface ----------

#[derive(Serialize)]
struct ProfileList {
    profils: Vec<store::Summary>,
    erreurs: Vec<String>,
    dossier: String,
}

#[tauri::command]
fn etat(state: State<'_, AppState>) -> Status {
    state
        .status
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

#[tauri::command]
fn profils(state: State<'_, AppState>) -> ProfileList {
    let (ok, erreurs) = store::list(&state.dir);
    ProfileList {
        profils: ok.iter().map(store::Summary::from).collect(),
        erreurs,
        dossier: state.dir.display().to_string(),
    }
}

#[tauri::command]
fn profil(state: State<'_, AppState>, id: String) -> Result<Profile, String> {
    store::load(&state.dir, &id)
}

/// Nettoie et vérifie la liste des programmes (`jeu.exe`).
fn clean_programs(programmes: Vec<String>) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for p in programmes {
        let p = p.trim().to_string();
        if p.is_empty() {
            continue;
        }
        if !p.to_lowercase().ends_with(".exe") || p.contains(['\\', '/']) {
            return Err(format!(
                "« {p} » n'est pas un nom de programme (attendu : par exemple MonJeu.exe)"
            ));
        }
        if !out.iter().any(|q| q.eq_ignore_ascii_case(&p)) {
            out.push(p);
        }
    }
    Ok(out)
}

#[tauri::command]
fn enregistrer_profil(
    state: State<'_, AppState>,
    id: Option<String>,
    nom: String,
    programmes: Vec<String>,
    disposition: String,
    reglages: Settings,
) -> Result<String, String> {
    let nom = nom.trim();
    if nom.is_empty() {
        return Err("donnez un nom au profil".into());
    }
    let mut p = Profile::from_settings(nom, &disposition, &reglages).map_err(|e| e.0)?;
    p.programmes = clean_programs(programmes)?;
    let id = match id {
        Some(id) if store::valid_id(&id) => id,
        _ => store::new_id(&state.dir),
    };
    store::save(&state.dir, &id, &p)?;
    reload_engine(&state);
    Ok(id)
}

#[tauri::command]
fn supprimer_profil(state: State<'_, AppState>, id: String) -> Result<(), String> {
    store::delete(&state.dir, &id)?;
    reload_engine(&state);
    Ok(())
}

#[tauri::command]
fn activer(app: AppHandle, actif: bool) {
    set_enabled(&app, actif);
}

#[tauri::command]
fn demarrage_auto(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn regler_demarrage_auto(app: AppHandle, actif: bool) -> Result<bool, String> {
    let a = app.autolaunch();
    let r = if actif { a.enable() } else { a.disable() };
    r.map_err(|e| format!("démarrage avec Windows : {e}"))?;
    Ok(a.is_enabled().unwrap_or(actif))
}

/// Ouvre la page de téléchargement dans le navigateur par défaut.
#[tauri::command]
fn ouvrir_telechargement() -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", PAGE_TELECHARGEMENT])
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("impossible d'ouvrir le navigateur : {e}"))
    }
    #[cfg(not(windows))]
    {
        Err(format!(
            "ouvrez {PAGE_TELECHARGEMENT} dans votre navigateur"
        ))
    }
}

// ---------- Lancement ----------

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let toggle = MenuItem::with_id(
        app,
        "toggle",
        "Couper le remappage (Ctrl+Alt+F12)",
        true,
        None::<&str>,
    )?;
    let open = MenuItem::with_id(app, "open", "Ouvrir Sinistra", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quitter Sinistra", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle, &open, &quit])?;
    *app.state::<AppState>()
        .toggle
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = Some(toggle);

    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("Sinistra")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => {
                let on = app
                    .state::<AppState>()
                    .status
                    .lock()
                    .map(|s| s.actif)
                    .unwrap_or(true);
                set_enabled(app, !on);
            }
            "open" => show_window(app),
            "quit" => {
                stop_engine(app);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

pub fn run() {
    let app = tauri::Builder::default()
        // Une seule instance : relancer Sinistra ré-affiche simplement la fenêtre.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_window(app)
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![HIDDEN_ARG]),
        ))
        .invoke_handler(tauri::generate_handler![
            etat,
            profils,
            profil,
            enregistrer_profil,
            supprimer_profil,
            activer,
            demarrage_auto,
            regler_demarrage_auto,
            ouvrir_telechargement
        ])
        .setup(|app| {
            let dir = app.path().app_data_dir()?.join("profils");
            app.manage(AppState {
                dir,
                status: Mutex::new(Status::default()),
                toggle: Mutex::new(None),
                #[cfg(windows)]
                engine: Mutex::new(None),
            });
            let handle = app.handle().clone();
            build_tray(&handle)?;
            start_engine(&handle);
            if !std::env::args().any(|a| a == HIDDEN_ARG) {
                show_window(&handle);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Fermer la fenêtre la cache : Sinistra reste actif près de l'horloge.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("impossible de démarrer Sinistra");

    app.run(|app, event| {
        if let RunEvent::Exit = event {
            stop_engine(app);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{clean_programs, remember, RECENT_MAX};

    #[test]
    fn programmes_recents() {
        let mut r = Vec::new();
        for exe in [
            "monjeu.exe",
            "explorer.exe",
            "sinistra.exe",
            "",
            "chrome.exe",
        ] {
            remember(&mut r, exe, "sinistra.exe");
        }
        assert_eq!(r, ["chrome.exe", "monjeu.exe"]);
        remember(&mut r, "monjeu.exe", "sinistra.exe"); // revient en tête, sans doublon
        assert_eq!(r, ["monjeu.exe", "chrome.exe"]);
        for i in 0..20 {
            remember(&mut r, &format!("p{i}.exe"), "sinistra.exe");
        }
        assert_eq!(r.len(), RECENT_MAX);
        assert_eq!(r[0], "p19.exe");
    }

    #[test]
    fn programmes() {
        let v = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            clean_programs(v(&[" MonJeu.exe ", "", "monjeu.EXE", "autre.exe"])).unwrap(),
            v(&["MonJeu.exe", "autre.exe"])
        );
        assert!(clean_programs(v(&["jeu"])).is_err());
        assert!(clean_programs(v(&[r"C:\Jeux\jeu.exe"])).is_err());
        assert_eq!(clean_programs(vec![]).unwrap(), Vec::<String>::new());
    }
}
