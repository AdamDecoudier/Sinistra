//! Décisions du moteur pour chaque frappe, sans appel système (testable partout).
//!
//! Reprise du moteur validé en phase 0, avec en plus le changement de remappage à chaud
//! (changement de profil quand la fenêtre au premier plan change).

use std::collections::HashMap;
use std::time::Duration;

use sinistra_core::Sc;

/// Ce que le moteur décide pour une frappe physique.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Action {
    /// Laisser passer la frappe d'origine.
    Pass,
    /// Bloquer la frappe d'origine et envoyer cette touche (appui ou relâchement selon `up`).
    Replace { sc: Sc, up: bool },
}

/// État du remappage.
///
/// Garantie : le relâchement d'une touche est envoyé pour la **même** touche que son appui,
/// même si le remappage est coupé ou change de profil entre les deux. Aucune touche ne reste
/// enfoncée.
#[derive(Debug, Default)]
pub struct Remapper {
    map: HashMap<Sc, Sc>,
    held: HashMap<Sc, Sc>,
    disabled: bool,
}

impl Remapper {
    pub fn new(map: HashMap<Sc, Sc>) -> Self {
        Remapper {
            map,
            ..Default::default()
        }
    }

    /// Change le remappage actif (changement de profil). Les touches déjà enfoncées
    /// seront relâchées telles qu'elles ont été envoyées.
    pub fn set_map(&mut self, map: HashMap<Sc, Sc>) {
        self.map = map;
    }

    pub fn map_len(&self) -> usize {
        self.map.len()
    }

    pub fn enabled(&self) -> bool {
        !self.disabled
    }

    pub fn on_key(&mut self, sc: Sc, up: bool) -> Action {
        if up {
            return match self.held.remove(&sc) {
                Some(dst) => Action::Replace { sc: dst, up: true },
                None => Action::Pass,
            };
        }
        if self.disabled {
            return Action::Pass;
        }
        if let Some(&previous) = self.held.get(&sc) {
            // Répétition automatique : on renvoie la touche de l'appui initial,
            // même si le profil a changé depuis.
            return Action::Replace {
                sc: previous,
                up: false,
            };
        }
        match self.map.get(&sc) {
            Some(&dst) => {
                self.held.insert(sc, dst);
                Action::Replace { sc: dst, up: false }
            }
            None => Action::Pass,
        }
    }

    /// Touches envoyées encore enfoncées, à relâcher ; vide la liste.
    pub fn release_all(&mut self) -> Vec<Sc> {
        let mut v: Vec<Sc> = self.held.drain().map(|(_, d)| d).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Active ou coupe le remappage. Renvoie les touches à relâcher.
    pub fn set_enabled(&mut self, on: bool) -> Vec<Sc> {
        self.disabled = !on;
        if on {
            Vec::new()
        } else {
            self.release_all()
        }
    }
}

/// Mesures du moteur.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    /// Frappes physiques traitées.
    pub keys: u64,
    /// Frappes remplacées.
    pub replaced: u64,
    /// Temps total passé dans le hook.
    pub total: Duration,
    /// Temps maximum pour une frappe.
    pub max: Duration,
    /// Réinstallations du hook par le chien de garde.
    pub reinstalls: u64,
}

impl Stats {
    pub fn record(&mut self, spent: Duration, replaced: bool) {
        self.keys += 1;
        self.replaced += u64::from(replaced);
        self.total += spent;
        self.max = self.max.max(spent);
    }

    /// Temps moyen par frappe, en microsecondes.
    pub fn mean_us(&self) -> f64 {
        if self.keys == 0 {
            0.0
        } else {
            self.total.as_secs_f64() * 1e6 / self.keys as f64
        }
    }
}

/// État des touches Ctrl et Alt **physiques**, pour le raccourci d'urgence.
///
/// Windows ne peut pas servir ici : si Ctrl ou Alt sont remappées, la touche physique envoie
/// autre chose et Windows ne les voit plus enfoncées. Alt Gr compte comme Ctrl + Alt, comme
/// sous Windows.
#[derive(Debug, Default, Clone, Copy)]
pub struct PhysicalMods {
    ctrl: [bool; 2],
    alt: [bool; 2],
}

impl PhysicalMods {
    /// À appeler pour chaque frappe physique, avant le remappage.
    pub fn update(&mut self, sc: Sc, up: bool) {
        let down = !up;
        match sc {
            0x01D => self.ctrl[0] = down,
            0x11D => self.ctrl[1] = down,
            0x038 => self.alt[0] = down,
            0x138 => self.alt[1] = down, // Alt Gr : vaut Ctrl + Alt à elle seule
            _ => {}
        }
    }

    /// Ctrl et Alt sont enfoncées (Alt Gr suffit).
    pub fn ctrl_alt(&self) -> bool {
        (self.ctrl.contains(&true) && self.alt.contains(&true)) || self.alt[1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const O: Sc = 0x018;
    const Z: Sc = 0x011;
    const K: Sc = 0x025;
    const Q: Sc = 0x01E;
    const E: Sc = 0x012;

    fn oklm() -> HashMap<Sc, Sc> {
        [(O, Z), (K, Q)].into_iter().collect()
    }

    #[test]
    fn appui_repetition_relachement() {
        let mut r = Remapper::new(oklm());
        assert_eq!(r.on_key(O, false), Action::Replace { sc: Z, up: false });
        assert_eq!(r.on_key(O, false), Action::Replace { sc: Z, up: false });
        assert_eq!(r.on_key(O, true), Action::Replace { sc: Z, up: true });
        assert_eq!(r.on_key(E, false), Action::Pass);
        assert_eq!(r.on_key(E, true), Action::Pass);
    }

    #[test]
    fn couper_relache_tout() {
        let mut r = Remapper::new(oklm());
        r.on_key(O, false);
        r.on_key(K, false);
        assert_eq!(r.set_enabled(false), vec![Z, Q]);
        assert!(!r.enabled());
        assert_eq!(r.on_key(O, false), Action::Pass);
        assert_eq!(r.on_key(O, true), Action::Pass);
        assert_eq!(r.set_enabled(true), Vec::<Sc>::new());
    }

    #[test]
    fn changement_de_profil_pendant_un_appui() {
        let mut r = Remapper::new(oklm());
        assert_eq!(r.on_key(O, false), Action::Replace { sc: Z, up: false });
        // Nouveau profil : O envoie désormais E.
        r.set_map([(O, E)].into_iter().collect());
        // La répétition et le relâchement restent sur Z : rien ne reste enfoncé.
        assert_eq!(r.on_key(O, false), Action::Replace { sc: Z, up: false });
        assert_eq!(r.on_key(O, true), Action::Replace { sc: Z, up: true });
        // L'appui suivant utilise le nouveau profil.
        assert_eq!(r.on_key(O, false), Action::Replace { sc: E, up: false });
    }

    #[test]
    fn profil_vide_laisse_tout_passer() {
        let mut r = Remapper::new(HashMap::new());
        assert_eq!(r.on_key(O, false), Action::Pass);
        assert_eq!(r.on_key(O, true), Action::Pass);
    }

    #[test]
    fn touche_appuyee_avant_activation() {
        let mut r = Remapper::new(oklm());
        r.set_enabled(false);
        assert_eq!(r.on_key(O, false), Action::Pass);
        r.set_enabled(true);
        assert_eq!(r.on_key(O, true), Action::Pass);
    }

    #[test]
    fn mesures() {
        let mut s = Stats::default();
        assert_eq!(s.mean_us(), 0.0);
        s.record(Duration::from_micros(40), true);
        s.record(Duration::from_micros(80), false);
        assert_eq!((s.keys, s.replaced), (2, 1));
        assert_eq!(s.max, Duration::from_micros(80));
        assert!((s.mean_us() - 60.0).abs() < 1e-9);
    }

    #[test]
    fn modificateurs_physiques() {
        let mut m = PhysicalMods::default();
        assert!(!m.ctrl_alt());
        m.update(0x01D, false); // Ctrl gauche
        assert!(!m.ctrl_alt());
        m.update(0x038, false); // Alt gauche
        assert!(m.ctrl_alt());
        m.update(0x01D, true);
        assert!(!m.ctrl_alt());
        m.update(0x11D, false); // Ctrl droite
        assert!(m.ctrl_alt());
        m.update(0x038, true);
        m.update(0x11D, true);
        assert!(!m.ctrl_alt());
        m.update(0x138, false); // Alt Gr seule
        assert!(m.ctrl_alt());
        m.update(0x138, true);
        m.update(0x021, false); // autre touche : sans effet
        assert!(!m.ctrl_alt());
    }
}
