//! Sinistra : cœur de l'application, sans aucun accès au système.
//!
//! - [`keyboard`] : modèle physique du clavier et scancodes ;
//! - [`layout`] : calcul du remappage (traduction exacte de l'outil web) ;
//! - [`profile`] : format JSON des profils, compatible avec l'export de l'outil web.

pub mod keyboard;
pub mod layout;
pub mod profile;

pub use keyboard::{Key, Sc};
pub use layout::{compute, game_key, Act, GameLayout, Mode, Movement, Remap, Settings};
pub use profile::Profile;

/// Erreur lisible, en français.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}
