//! Exécution sur Windows : démarre le moteur et affiche ses événements.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use sinistra_core::{keyboard::code_of, Profile, Sc};
use sinistra_engine::{start, Event, PANIC_SHORTCUT};
use windows_sys::Win32::Foundation::BOOL;
use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;

static STOP: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn on_console_event(_event: u32) -> BOOL {
    STOP.store(true, Ordering::SeqCst);
    1
}

fn key(sc: Sc) -> String {
    match code_of(sc) {
        Some(c) => format!("{c} (SC{sc:03X})"),
        None => format!("SC{sc:03X}"),
    }
}

pub fn run(profiles: Vec<Profile>, journal: bool) -> i32 {
    println!(
        "Sinistra, outil de test du moteur (phase 2)\n\nProfils chargés, par ordre de priorité :"
    );
    for p in &profiles {
        let quand = if p.programmes.is_empty() {
            "partout".to_string()
        } else {
            format!("pour {}", p.programmes.join(", "))
        };
        println!("  « {} » : {} touches, {quand}", p.nom, p.remappage.len());
    }
    println!(
        "\n{PANIC_SHORTCUT} : couper / réactiver.   Ctrl+C : quitter et afficher les mesures.\n"
    );

    let (tx, rx) = mpsc::channel();
    let engine = match start(profiles, tx) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("Erreur : {e}");
            return 1;
        }
    };
    if journal {
        engine.send(sinistra_engine::Command::SetJournal(true));
    }
    unsafe { SetConsoleCtrlHandler(Some(on_console_event), 1) };

    while !STOP.load(Ordering::SeqCst) {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(Event::Foreground { exe, profile }) => {
                let exe = if exe.is_empty() {
                    "(programme inconnu)".to_string()
                } else {
                    exe
                };
                match profile {
                    Some(p) => println!("Premier plan : {exe}  ->  profil « {p} »"),
                    None => println!("Premier plan : {exe}  ->  aucun profil, touches normales"),
                }
            }
            Ok(Event::Enabled(true)) => println!("Remappage RÉACTIVÉ"),
            Ok(Event::Enabled(false)) => {
                println!("Remappage COUPÉ ({PANIC_SHORTCUT} pour réactiver)")
            }
            Ok(Event::Key {
                sc,
                up,
                sent,
                micros,
            }) => {
                let what = if up { "relâchée" } else { "appuyée " };
                match sent {
                    Some(d) => println!("{what} {}  ->  {}  [{micros} µs]", key(sc), key(d)),
                    None => println!("{what} {}  (inchangée)", key(sc)),
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    let s = engine.stop();
    println!("\nMesures du moteur :");
    println!("  frappes traitées        : {}", s.keys);
    println!("  frappes remplacées      : {}", s.replaced);
    println!("  temps moyen dans le hook: {:.1} µs", s.mean_us());
    println!("  temps maximum           : {} µs", s.max.as_micros());
    println!("  réinstallations du hook : {}", s.reinstalls);
    0
}
