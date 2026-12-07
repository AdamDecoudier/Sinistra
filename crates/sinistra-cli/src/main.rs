//! Sinistra : outil console pour tester le moteur de la phase 2 sur Windows.

mod args;

#[cfg(windows)]
mod run;

use sinistra_core::{Profile, Settings};

/// Charge les profils demandés, ou la proposition automatique s'il n'y en a aucun.
fn load_profiles(cfg: &args::Config) -> Result<Vec<Profile>, String> {
    if cfg.profiles.is_empty() {
        return Profile::from_settings(
            "Proposition auto (par défaut)",
            "azerty",
            &Settings::default(),
        )
        .map(|p| vec![p])
        .map_err(|e| e.to_string());
    }
    cfg.profiles
        .iter()
        .map(|a| {
            let text = std::fs::read_to_string(&a.path)
                .map_err(|e| format!("impossible de lire {} : {e}", a.path))?;
            let mut p = Profile::parse(&text).map_err(|e| format!("{} : {e}", a.path))?;
            if p.nom.is_empty() {
                p.nom = a.path.clone();
            }
            if let Some(prog) = &a.program {
                p.programmes = vec![prog.clone()];
            }
            Ok(p)
        })
        .collect()
}

fn main() {
    let cfg = match args::parse(std::env::args().skip(1)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Erreur : {e}");
            std::process::exit(2);
        }
    };
    if cfg.help {
        print!("{}", args::AIDE);
        return;
    }
    let profiles = match load_profiles(&cfg) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Erreur : {e}");
            std::process::exit(2);
        }
    };

    #[cfg(windows)]
    std::process::exit(run::run(profiles, cfg.journal));

    #[cfg(not(windows))]
    {
        let _ = profiles;
        eprintln!("Cet outil ne fonctionne que sur Windows.\n\n{}", args::AIDE);
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profil_par_defaut_et_profil_pour_un_programme() {
        let d = load_profiles(&args::Config::default()).unwrap();
        assert_eq!(d.len(), 1);
        assert!(d[0].programmes.is_empty());
        assert_eq!(d[0].scancodes()[0], (0x018, 0x011));

        let dir = std::env::temp_dir().join(format!("sinistra-cli-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("p.json");
        std::fs::write(
            &f,
            "\u{feff}{\"remappage\":[{\"nouvelle_touche\":\"KeyO\",\"envoie\":\"KeyW\"}]}",
        )
        .unwrap();
        let path = f.to_string_lossy().to_string();
        let cfg =
            args::parse(["--profil-pour".into(), "notepad.exe".into(), path.clone()]).unwrap();
        let ps = load_profiles(&cfg).unwrap();
        assert_eq!(ps[0].programmes, vec!["notepad.exe".to_string()]);
        assert_eq!(ps[0].nom, path);
        let bad = args::parse([
            "--profil".into(),
            dir.join("absent.json").to_string_lossy().to_string(),
        ])
        .unwrap();
        assert!(load_profiles(&bad).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
