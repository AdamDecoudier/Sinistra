//! Démarre réellement le moteur sur Windows (hook installé, suivi du premier plan),
//! lui envoie des commandes, puis l'arrête. Aucune frappe n'est simulée.
#![cfg(windows)]

use std::sync::mpsc;
use std::time::Duration;

use sinistra_core::{Profile, Settings};
use sinistra_engine::{start, Command, Event};

fn attendre(rx: &mpsc::Receiver<Event>, ok: impl Fn(&Event) -> bool) -> Event {
    loop {
        let e = rx
            .recv_timeout(Duration::from_secs(5))
            .expect("événement attendu dans les 5 s");
        if ok(&e) {
            return e;
        }
    }
}

#[test]
fn demarre_change_de_profil_et_s_arrete() {
    let partout = Profile::from_settings("Partout", "azerty", &Settings::default()).unwrap();
    let (tx, rx) = mpsc::channel();
    let engine = start(vec![partout.clone()], tx).expect("le moteur démarre");

    // Au démarrage, le profil est calculé pour la fenêtre au premier plan.
    let first = attendre(&rx, |e| matches!(e, Event::Foreground { .. }));
    assert!(matches!(first, Event::Foreground { profile: Some(ref p), .. } if p == "Partout"));

    // Nouveaux profils : uniquement pour un programme qui n'est pas au premier plan.
    let mut ailleurs = partout;
    ailleurs.nom = "Ailleurs".into();
    ailleurs.programmes = vec!["programme-absent.exe".into()];
    assert!(engine.send(Command::SetProfiles(vec![ailleurs])));
    let e = attendre(&rx, |e| matches!(e, Event::Foreground { .. }));
    assert!(matches!(e, Event::Foreground { profile: None, .. }));

    // Programme exclu : le programme au premier plan n'est plus remappé, même par un profil « partout ».
    let mut partout2 = Profile::from_settings("Partout", "azerty", &Settings::default()).unwrap();
    partout2.programmes.clear();
    assert!(engine.send(Command::SetProfiles(vec![partout2])));
    let e = attendre(&rx, |e| matches!(e, Event::Foreground { .. }));
    let Event::Foreground { exe, profile } = e else {
        unreachable!()
    };
    assert_eq!(profile.as_deref(), Some("Partout"));
    if !exe.is_empty() {
        assert!(engine.send(Command::SetExcluded(vec![exe])));
        let e = attendre(&rx, |e| matches!(e, Event::Foreground { .. }));
        assert!(matches!(e, Event::Foreground { profile: None, .. }));
    }

    assert!(engine.send(Command::SetEnabled(false)));
    assert_eq!(
        attendre(&rx, |e| matches!(e, Event::Enabled(_))),
        Event::Enabled(false)
    );
    assert!(engine.send(Command::SetEnabled(true)));
    assert_eq!(
        attendre(&rx, |e| matches!(e, Event::Enabled(_))),
        Event::Enabled(true)
    );

    let stats = engine.stop();
    assert_eq!(stats.replaced, 0);
}
