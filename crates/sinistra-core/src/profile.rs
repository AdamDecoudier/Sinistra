//! Profils : le format JSON des remappages, lu et écrit par l'application.
//!
//! Le format v1 est **compatible avec l'export JSON de l'outil web** : un export sans champ
//! `version` est lu comme un profil v1.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::keyboard::{scancode, Sc};
use crate::layout::{compute, game_key, GameLayout, Mode, Settings, QWERTY_GAME_KEYS};
use crate::Error;

/// Version actuelle du format.
pub const VERSION: u32 = 1;

fn v1() -> u32 {
    1
}
fn azerty() -> String {
    "azerty".into()
}

/// Une ligne : appuyer sur `nouvelle_touche` envoie `envoie`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    #[serde(default)]
    pub action: Option<String>,
    pub nouvelle_touche: String,
    pub envoie: String,
    /// Libellé lisible, fourni par l'outil web ; ignoré à la lecture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub libelle: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default = "v1")]
    pub version: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub nom: String,
    #[serde(default = "azerty")]
    pub disposition: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<Mode>,
    /// Programmes (`jeu.exe`) pour lesquels le profil s'active ; vide = partout.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub programmes: Vec<String>,
    pub remappage: Vec<Row>,
    /// Réglages qui ont produit ce profil, pour pouvoir le modifier ensuite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reglages: Option<Settings>,
}

impl Profile {
    /// Construit un profil à partir de réglages. Les touches qui ne bougent pas ne sont pas incluses.
    pub fn from_settings(nom: &str, disposition: &str, s: &Settings) -> Result<Profile, Error> {
        // Jeu en QWERTY sur clavier AZERTY : la touche envoyée est celle qui produit, en AZERTY,
        // la touche que le jeu attend. La traduction a lieu avant de retirer les lignes sans
        // effet : une action restée en place sur A doit tout de même envoyer Q.
        let qwerty_game = s.jeu == GameLayout::Qwerty && disposition == "azerty";
        let mut remappage: Vec<Row> = compute(s)?
            .into_iter()
            .map(|mut r| {
                if qwerty_game {
                    r.src = game_key(&r.src).to_string();
                }
                r
            })
            .filter(|r| r.src != r.dst)
            .map(|r| Row {
                action: (!r.name.is_empty()).then_some(r.name),
                nouvelle_touche: r.dst,
                envoie: r.src,
                libelle: None,
            })
            .collect();
        if qwerty_game {
            // Les touches A Z Q W M ; restées à leur place envoient aussi leur lettre QWERTY :
            // tout le clavier se comporte comme un clavier QWERTY pour ces lettres.
            for c in QWERTY_GAME_KEYS {
                if !remappage.iter().any(|r| r.nouvelle_touche == c) {
                    remappage.push(Row {
                        action: None,
                        nouvelle_touche: c.into(),
                        envoie: game_key(c).into(),
                        libelle: None,
                    });
                }
            }
        }
        let p = Profile {
            version: VERSION,
            nom: nom.into(),
            disposition: disposition.into(),
            mode: Some(s.mode),
            programmes: Vec::new(),
            remappage,
            reglages: Some(s.clone()),
        };
        p.validate()?;
        Ok(p)
    }

    /// Lit et vérifie un profil JSON (profil v1 ou export de l'outil web).
    /// Une marque d'ordre des octets (BOM, ajoutée par certains éditeurs en « UTF-8 avec BOM ») est acceptée.
    pub fn parse(json: &str) -> Result<Profile, Error> {
        let json = json.strip_prefix('\u{feff}').unwrap_or(json);
        let p: Profile =
            serde_json::from_str(json).map_err(|e| Error(format!("profil JSON invalide : {e}")))?;
        p.validate()?;
        Ok(p)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("un profil se sérialise toujours")
    }

    /// Vérifie la version, les touches et l'absence de doublon.
    pub fn validate(&self) -> Result<(), Error> {
        if self.version != VERSION {
            return Err(Error(format!(
                "version de profil {} non prise en charge (attendu : {VERSION})",
                self.version
            )));
        }
        if !matches!(self.disposition.as_str(), "azerty" | "qwerty") {
            return Err(Error(format!(
                "disposition inconnue : « {} »",
                self.disposition
            )));
        }
        let mut seen = HashSet::new();
        for (i, r) in self.remappage.iter().enumerate() {
            for c in [&r.nouvelle_touche, &r.envoie] {
                if scancode(c).is_none() {
                    return Err(Error(format!("ligne {} : touche inconnue « {c} »", i + 1)));
                }
            }
            if !seen.insert(&r.nouvelle_touche) {
                return Err(Error(format!(
                    "ligne {} : la touche {} est remappée deux fois",
                    i + 1,
                    r.nouvelle_touche
                )));
            }
        }
        Ok(())
    }

    /// Paires (touche appuyée → touche envoyée) en scancodes, pour le moteur clavier.
    pub fn scancodes(&self) -> Vec<(Sc, Sc)> {
        self.remappage
            .iter()
            .filter_map(|r| Some((scancode(&r.nouvelle_touche)?, scancode(&r.envoie)?)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jeu_en_qwerty_sur_clavier_azerty() {
        // La table est une bijection : chaque touche reste accessible.
        let codes = [
            "KeyA",
            "KeyQ",
            "KeyW",
            "KeyZ",
            "KeyM",
            "Semicolon",
            "KeyE",
            "Space",
        ];
        for c in codes {
            assert_eq!(game_key(game_key(c)), c);
        }
        let envoie = |p: &Profile, dst: &str| {
            p.remappage
                .iter()
                .find(|r| r.nouvelle_touche == dst)
                .map(|r| r.envoie.clone())
        };
        let s = Settings {
            jeu: GameLayout::Qwerty,
            ..Settings::default()
        };
        let p = Profile::from_settings("FPS", "azerty", &s).unwrap();
        // O avance : le jeu attend W, produit en AZERTY par la touche physique KeyZ.
        assert_eq!(envoie(&p, "KeyO").as_deref(), Some("KeyZ"));
        assert_eq!(envoie(&p, "KeyK").as_deref(), Some("KeyQ"));
        assert_eq!(envoie(&p, "KeyL").as_deref(), Some("KeyS"));
        // Les touches restées à leur place envoient aussi leur lettre QWERTY : la touche Z
        // d'un clavier AZERTY (KeyW) donne W, la touche A (KeyQ) donne Q.
        assert_eq!(envoie(&p, "KeyW").as_deref(), Some("KeyZ"));
        assert_eq!(envoie(&p, "KeyQ").as_deref(), Some("KeyA"));
        assert_eq!(envoie(&p, "KeyZ").as_deref(), Some("KeyW"));
        // Sans l'option, ces touches ne sont pas touchées.
        let n = Profile::from_settings("FPS", "azerty", &Settings::default()).unwrap();
        assert_eq!(envoie(&n, "KeyW"), None);
        // Sur un clavier QWERTY, l'option ne change rien.
        let q = Profile::from_settings("FPS", "qwerty", &s).unwrap();
        let d = Profile::from_settings("FPS", "qwerty", &Settings::default()).unwrap();
        assert_eq!(q.remappage, d.remappage);
        // Les réglages sans le champ « jeu » (profils déjà enregistrés) restent lisibles.
        let ancien: Settings = serde_json::from_str(r#"{"mode":"auto"}"#).unwrap();
        assert_eq!(ancien.jeu, GameLayout::Clavier);
        let nouveau: Settings = serde_json::from_str(r#"{"jeu":"qwerty"}"#).unwrap();
        assert_eq!(nouveau.jeu, GameLayout::Qwerty);
        assert!(serde_json::from_str::<Settings>(r#"{"jeu":"dvorak"}"#).is_err());
    }

    #[test]
    fn aller_retour_json() {
        let p = Profile::from_settings("FPS", "azerty", &Settings::default()).unwrap();
        assert_eq!(p.remappage.len(), 24); // 26 actions, moins Espace et B qui ne bougent pas
        let back = Profile::parse(&p.to_json()).unwrap();
        assert_eq!(back, p);
        assert_eq!(back.scancodes()[0], (0x018, 0x011)); // O envoie Z
    }

    #[test]
    fn accepte_le_bom_utf8() {
        let p = Profile::parse(
            "\u{feff}{\"remappage\":[{\"nouvelle_touche\":\"KeyO\",\"envoie\":\"KeyW\"}]}",
        )
        .unwrap();
        assert_eq!(p.scancodes(), vec![(0x018, 0x011)]);
    }

    #[test]
    fn refus() {
        let ok = r#"{"remappage":[{"nouvelle_touche":"KeyO","envoie":"KeyW"}]}"#;
        assert!(Profile::parse(ok).is_ok());
        let bad = [
            r#"{"version":2,"remappage":[]}"#,
            r#"{"disposition":"bepo","remappage":[]}"#,
            r#"{"remappage":[{"nouvelle_touche":"Toto","envoie":"KeyW"}]}"#,
            r#"{"remappage":[{"nouvelle_touche":"KeyO","envoie":"KeyW"},{"nouvelle_touche":"KeyO","envoie":"KeyA"}]}"#,
            r#"{"remappage":"non"}"#,
            "pas du json",
        ];
        for b in bad {
            assert!(Profile::parse(b).is_err(), "{b}");
        }
    }
}
