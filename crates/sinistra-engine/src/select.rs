//! Choix du profil selon le programme au premier plan, sans appel système.

use std::collections::HashMap;

use sinistra_core::{Profile, Sc};

/// Nom de fichier d'un chemin d'exécutable, en minuscules (`C:\Jeux\MonJeu.EXE` → `monjeu.exe`).
pub fn exe_name(path: &str) -> String {
    path.rsplit(['\\', '/'])
        .next()
        .unwrap_or(path)
        .to_lowercase()
}

/// Indice du profil à utiliser pour ce programme.
///
/// 1. Le premier profil dont la liste `programmes` contient ce programme (sans tenir compte
///    des majuscules ni du dossier).
/// 2. Sinon, le premier profil sans liste `programmes` (profil « partout »).
/// 3. Sinon, aucun : les touches ne sont pas remappées.
pub fn select_profile(profiles: &[Profile], exe: &str) -> Option<usize> {
    let exe = exe_name(exe);
    if !exe.is_empty() {
        let specific = profiles
            .iter()
            .position(|p| p.programmes.iter().any(|q| exe_name(q) == exe));
        if specific.is_some() {
            return specific;
        }
    }
    profiles.iter().position(|p| p.programmes.is_empty())
}

/// Comme [`select_profile`], mais les programmes de `excluded` ne sont jamais remappés.
pub fn choose_profile(profiles: &[Profile], exe: &str, excluded: &[String]) -> Option<usize> {
    let name = exe_name(exe);
    if !name.is_empty() && excluded.iter().any(|x| exe_name(x) == name) {
        return None;
    }
    select_profile(profiles, exe)
}

/// Remappage en scancodes d'un profil.
pub fn mapping(profile: &Profile) -> HashMap<Sc, Sc> {
    profile.scancodes().into_iter().collect()
}

/// Nom affichable d'un profil.
pub fn display_name(profile: &Profile, index: usize) -> String {
    if profile.nom.is_empty() {
        format!("profil n°{}", index + 1)
    } else {
        profile.nom.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(nom: &str, programmes: &[&str]) -> Profile {
        let mut p = Profile::parse(r#"{"remappage":[{"nouvelle_touche":"KeyO","envoie":"KeyW"}]}"#)
            .unwrap();
        p.nom = nom.into();
        p.programmes = programmes.iter().map(|s| s.to_string()).collect();
        p
    }

    #[test]
    fn nom_du_programme() {
        assert_eq!(exe_name(r"C:\Jeux\MonJeu.EXE"), "monjeu.exe");
        assert_eq!(exe_name("notepad.exe"), "notepad.exe");
        assert_eq!(exe_name("C:/a/b.exe"), "b.exe");
        assert_eq!(exe_name(""), "");
    }

    #[test]
    fn priorite_au_profil_du_jeu() {
        let ps = vec![
            profile("Partout", &[]),
            profile("FPS", &["MonJeu.exe", "autre.exe"]),
        ];
        assert_eq!(select_profile(&ps, r"C:\Jeux\monjeu.exe"), Some(1));
        assert_eq!(select_profile(&ps, "AUTRE.EXE"), Some(1));
        assert_eq!(select_profile(&ps, "chrome.exe"), Some(0));
        assert_eq!(select_profile(&ps, ""), Some(0));
    }

    #[test]
    fn aucun_profil_partout() {
        let ps = vec![profile("FPS", &["monjeu.exe"])];
        assert_eq!(select_profile(&ps, "chrome.exe"), None);
        assert_eq!(select_profile(&ps, ""), None);
        assert_eq!(select_profile(&[], "monjeu.exe"), None);
    }

    #[test]
    fn programmes_exclus() {
        let ps = vec![
            profile("Partout", &[]),
            profile("Sinistra", &["sinistra.exe"]),
        ];
        let ex = vec!["Sinistra.exe".to_string()];
        assert_eq!(
            choose_profile(&ps, r"C:\Program Files\Sinistra\sinistra.exe", &ex),
            None
        );
        assert_eq!(choose_profile(&ps, "chrome.exe", &ex), Some(0));
        assert_eq!(choose_profile(&ps, "", &ex), Some(0));
        assert_eq!(choose_profile(&ps, "sinistra.exe", &[]), Some(1));
    }

    #[test]
    fn premier_qui_correspond() {
        let ps = vec![
            profile("A", &["jeu.exe"]),
            profile("B", &["jeu.exe"]),
            profile("", &[]),
        ];
        assert_eq!(select_profile(&ps, "jeu.exe"), Some(0));
        assert_eq!(display_name(&ps[2], 2), "profil n°3");
        assert_eq!(display_name(&ps[0], 0), "A");
        assert_eq!(mapping(&ps[0]).get(&0x018), Some(&0x011));
    }
}
