//! Sinistra : moteur de remappage clavier pour Windows.
//!
//! - [`remap`] et [`select`] : les décisions (quelle touche envoyer, quel profil utiliser),
//!   sans appel système, testées sur tout système ;
//! - `start` (Windows uniquement) : lance le moteur sur un fil dédié. Il installe le hook
//!   clavier de bas niveau, envoie les touches avec `SendInput`, suit la fenêtre au premier
//!   plan pour changer de profil, et réinstalle le hook si Windows l'a retiré.

pub mod remap;
pub mod select;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use crate::windows::{start, Handle};

pub use remap::Stats;

/// Raccourci d'urgence, détecté dans le hook même si l'application ne répond plus.
pub const PANIC_SHORTCUT: &str = "Ctrl+Alt+F12";

/// Ce que le moteur signale à l'application.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// Le programme au premier plan a changé.
    Foreground {
        /// Nom du programme (`notepad.exe`), vide s'il n'a pas pu être lu.
        exe: String,
        /// Profil actif (nom affichable), ou `None` si aucun ne s'applique.
        profile: Option<String>,
    },
    /// Le remappage a été coupé (`false`) ou réactivé (`true`), par l'application ou par le
    /// raccourci d'urgence.
    Enabled(bool),
    /// Frappe traitée (seulement si le journal est activé).
    Key {
        sc: sinistra_core::Sc,
        up: bool,
        /// Touche envoyée à la place, ou `None` si la frappe est passée telle quelle.
        sent: Option<sinistra_core::Sc>,
        micros: u64,
    },
}

/// Ce que l'application peut demander au moteur.
#[derive(Debug, Clone)]
pub enum Command {
    /// Remplace la liste des profils (le profil actif est recalculé tout de suite).
    SetProfiles(Vec<sinistra_core::Profile>),
    /// Active ou coupe le remappage.
    SetEnabled(bool),
    /// Active ou coupe le journal des frappes ([`Event::Key`]).
    SetJournal(bool),
    /// Programmes jamais remappés, quel que soit le profil (par exemple l'application
    /// Sinistra elle-même, pour pouvoir y taper normalement).
    SetExcluded(Vec<String>),
}
