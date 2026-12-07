//! Calcul du remappage : traduction exacte de `compute()` de l'outil web.
//! L'algorithme est décrit dans `docs/algorithme.md`.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::keyboard::{is_banned, is_function_row, is_modifier, key, keys, Key};
use crate::Error;

/// Mode de calcul.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Proposition automatique : ZQSD devient OKLM, actions en miroir, Espace gardé.
    #[default]
    Auto,
    /// Touches de déplacement choisies par l'utilisateur.
    Move,
    /// Miroir complet du clavier.
    Mirror,
}

/// Touches de déplacement (codes physiques).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Movement {
    pub up: String,
    pub left: String,
    pub down: String,
    pub right: String,
}

impl Movement {
    fn new(up: &str, left: &str, down: &str, right: &str) -> Self {
        Movement {
            up: up.into(),
            left: left.into(),
            down: down.into(),
            right: right.into(),
        }
    }
    /// Dans l'ordre haut, gauche, bas, droite.
    pub fn as_array(&self) -> [&str; 4] {
        [&self.up, &self.left, &self.down, &self.right]
    }
    /// Touches d'origine : ZQSD en AZERTY (positions W A S D).
    pub fn source() -> Self {
        Self::new("KeyW", "KeyA", "KeyS", "KeyD")
    }
    pub fn oklm() -> Self {
        Self::new("KeyO", "KeyK", "KeyL", "Semicolon")
    }
    pub fn ijkl() -> Self {
        Self::new("KeyI", "KeyJ", "KeyK", "KeyL")
    }
    pub fn arrows() -> Self {
        Self::new("ArrowUp", "ArrowLeft", "ArrowDown", "ArrowRight")
    }
    pub fn numpad() -> Self {
        Self::new("Numpad8", "Numpad4", "Numpad5", "Numpad6")
    }
}

/// Une action de jeu et sa touche d'origine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Act {
    pub src: String,
    pub name: String,
    #[serde(default = "yes")]
    pub on: bool,
}

fn yes() -> bool {
    true
}

/// Les 26 actions par défaut (exemple de jeu de tir), comme dans l'outil web.
pub const DEFAULT_ACTS: &[(&str, &str)] = &[
    ("KeyW", "Avancer"),
    ("KeyA", "Aller à gauche"),
    ("KeyS", "Reculer"),
    ("KeyD", "Aller à droite"),
    ("Space", "Sauter"),
    ("ShiftLeft", "Courir"),
    ("ControlLeft", "S'accroupir"),
    ("KeyE", "Interagir"),
    ("KeyR", "Recharger"),
    ("KeyQ", "Capacité 1"),
    ("KeyF", "Capacité 2"),
    ("KeyC", "Glissade"),
    ("KeyG", "Grenade"),
    ("KeyV", "Mêlée"),
    ("KeyX", "Marqueur (ping)"),
    ("KeyZ", "Émote"),
    ("KeyT", "Chat"),
    ("KeyB", "Boutique"),
    ("Tab", "Carte / scores"),
    ("CapsLock", "Micro (push-to-talk)"),
    ("Digit1", "Arme 1"),
    ("Digit2", "Arme 2"),
    ("Digit3", "Arme 3"),
    ("Digit4", "Objet 4"),
    ("Digit5", "Objet 5"),
    ("AltLeft", "Marcher"),
];

/// Disposition attendue par le jeu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameLayout {
    /// Le jeu lit les touches comme le clavier (cas habituel).
    #[default]
    Clavier,
    /// Le jeu attend les lettres d'un clavier QWERTY. Ne change rien si le clavier est en
    /// QWERTY ; sur un clavier AZERTY, voir [`game_key`].
    Qwerty,
}

/// Jeu en QWERTY sur un clavier AZERTY : touche physique AZERTY qui produit la touche `code`
/// d'un clavier QWERTY. Échanges A ↔ Q, Z ↔ W et M ↔ ; (une bijection : chaque touche reste
/// accessible). Les autres touches sont identiques. Même table que `GAME_QW` de l'outil web.
pub fn game_key(code: &str) -> &str {
    match code {
        "KeyA" => "KeyQ",
        "KeyQ" => "KeyA",
        "KeyW" => "KeyZ",
        "KeyZ" => "KeyW",
        "KeyM" => "Semicolon",
        "Semicolon" => "KeyM",
        c => c,
    }
}

/// Touches ajoutées, dans cet ordre, quand le jeu est en QWERTY sur un clavier AZERTY et
/// qu'elles ne sont pas déjà remappées : elles envoient leur lettre QWERTY. Même ordre que
/// `QW_ORDER` dans l'outil web.
pub const QWERTY_GAME_KEYS: [&str; 6] = ["KeyQ", "KeyW", "KeyA", "Semicolon", "KeyZ", "KeyM"];

/// Réglages : les mêmes champs que l'état de l'outil web.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub mode: Mode,
    /// Touches de déplacement choisies (mode `Move`).
    #[serde(rename = "move")]
    pub movement: Movement,
    /// Placer les actions en miroir (mode `Move`).
    pub mirror: bool,
    /// Garder Espace sous le pouce (mode `Move`).
    pub keep: bool,
    /// Inverser aussi Maj et Ctrl (mode `Mirror`).
    pub mods: bool,
    pub acts: Vec<Act>,
    /// Retouches manuelles : touche d'origine d'une action → nouvelle touche.
    pub ov: HashMap<String, String>,
    /// Disposition attendue par le jeu (option « Jeu en QWERTY »).
    pub jeu: GameLayout,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mode: Mode::Auto,
            movement: Movement::ijkl(),
            mirror: true,
            keep: true,
            mods: true,
            acts: DEFAULT_ACTS
                .iter()
                .map(|&(s, n)| Act {
                    src: s.into(),
                    name: n.into(),
                    on: true,
                })
                .collect(),
            ov: HashMap::new(),
            jeu: GameLayout::Clavier,
        }
    }
}

/// Une ligne du résultat : appuyer sur `dst` doit produire `src` (la touche que le jeu attend).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Remap {
    pub src: String,
    pub dst: String,
    pub name: String,
    /// Touche de déplacement.
    pub mv: bool,
}

/// Les 4 rangées inversées en mode miroir.
const MIRROR_ROWS: &[&[&str]] = &[
    &[
        "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Digit6", "Digit7", "Digit8", "Digit9",
        "Digit0",
    ],
    &[
        "KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "KeyY", "KeyU", "KeyI", "KeyO", "KeyP",
    ],
    &[
        "KeyA",
        "KeyS",
        "KeyD",
        "KeyF",
        "KeyG",
        "KeyH",
        "KeyJ",
        "KeyK",
        "KeyL",
        "Semicolon",
    ],
    &[
        "KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "KeyN", "KeyM", "Comma", "Period", "Slash",
    ],
];

fn known(code: &str, what: &str) -> Result<&'static Key, Error> {
    key(code).ok_or_else(|| Error(format!("{what} : touche inconnue « {code} »")))
}

fn centre(codes: &[&str]) -> (f64, f64) {
    let (mut x, mut y) = (0.0, 0.0);
    for c in codes {
        let k = key(c).expect("touche vérifiée");
        x += k.cx();
        y += k.cy();
    }
    (x / codes.len() as f64, y / codes.len() as f64)
}

/// Calcule le remappage. Même résultat, dans le même ordre, que `compute()` de l'outil web.
pub fn compute(s: &Settings) -> Result<Vec<Remap>, Error> {
    for a in &s.acts {
        known(&a.src, "action")?;
    }
    let source = Movement::source();
    let mv_src = source.as_array();

    if s.mode == Mode::Mirror {
        let names: HashMap<&str, &str> = s
            .acts
            .iter()
            .filter(|a| a.on)
            .map(|a| (a.src.as_str(), a.name.as_str()))
            .collect();
        let mut pairs: Vec<(&str, &str)> = Vec::new();
        for row in MIRROR_ROWS {
            let n = row.len();
            for (i, &c) in row.iter().enumerate() {
                // Le miroir inverserait gauche et droite : la touche « gauche » (KeyA) prend la
                // place miroir de la touche « droite » (KeyD) et inversement.
                let k = match c {
                    "KeyA" => row.iter().position(|&x| x == "KeyD").unwrap_or(i),
                    "KeyD" => row.iter().position(|&x| x == "KeyA").unwrap_or(i),
                    _ => i,
                };
                pairs.push((c, row[n - 1 - k]));
            }
        }
        if s.mods {
            for (a, b) in [("ShiftLeft", "ShiftRight"), ("ControlLeft", "ControlRight")] {
                pairs.push((a, b));
                pairs.push((b, a));
            }
        }
        return Ok(pairs
            .into_iter()
            .map(|(a, b)| Remap {
                src: a.into(),
                dst: b.into(),
                name: names.get(a).copied().unwrap_or("").into(),
                mv: mv_src.contains(&a),
            })
            .collect());
    }

    let target = if s.mode == Mode::Auto {
        Movement::oklm()
    } else {
        s.movement.clone()
    };
    let tm = target.as_array();
    for (i, c) in tm.iter().enumerate() {
        known(c, "touche de déplacement")?;
        if tm[..i].contains(c) {
            return Err(Error(format!(
                "la touche {c} est utilisée pour deux directions"
            )));
        }
    }

    let mut out = Vec::new();
    let mut used: HashSet<String> = HashSet::new();
    let default_names = ["Haut", "Gauche", "Bas", "Droite"];
    for d in 0..4 {
        let name = s
            .acts
            .iter()
            .find(|a| a.src == mv_src[d])
            .map(|a| a.name.clone());
        out.push(Remap {
            src: mv_src[d].into(),
            dst: tm[d].into(),
            name: name.unwrap_or_else(|| default_names[d].into()),
            mv: true,
        });
        used.insert(tm[d].into());
    }

    let rest: Vec<&Act> = s
        .acts
        .iter()
        .filter(|a| a.on && !mv_src.contains(&a.src.as_str()))
        .collect();
    let mirror = s.mode == Mode::Auto || s.mirror;
    let keep = s.mode == Mode::Auto || s.keep;
    let mut res: HashMap<&str, String> = HashMap::new();

    if keep
        && !s.ov.contains_key("Space")
        && rest.iter().any(|a| a.src == "Space")
        && !used.contains("Space")
    {
        res.insert("Space", "Space".into());
        used.insert("Space".into());
    }
    for a in &rest {
        if let Some(t) = s.ov.get(&a.src) {
            if !res.contains_key(a.src.as_str()) && !used.contains(t) && key(t).is_some() {
                res.insert(&a.src, t.clone());
                used.insert(t.clone());
            }
        }
    }

    let (csx, csy) = centre(&mv_src);
    let (ctx, cty) = centre(&tm);
    let dist = |c: &str| {
        let k = key(c).expect("touche vérifiée");
        (k.cx() - csx).hypot(k.cy() - csy)
    };
    let mut todo: Vec<&Act> = rest
        .iter()
        .copied()
        .filter(|a| !res.contains_key(a.src.as_str()))
        .collect();
    todo.sort_by(|a, b| {
        dist(&a.src)
            .partial_cmp(&dist(&b.src))
            .expect("distance finie")
    });

    for a in todo {
        let k = key(&a.src).expect("touche vérifiée");
        let (dx, dy) = (k.cx() - csx, k.cy() - csy);
        let wx = ctx + if mirror { -dx } else { dx };
        let wy = cty + dy;
        let mut best: Option<&str> = None;
        let mut best_cost = 1e9;
        for q in keys() {
            // Échap et F1-F12 restent entre elles lors du placement automatique.
            if used.contains(q.code)
                || is_banned(q.code)
                || is_function_row(q.code) != is_function_row(&a.src)
            {
                continue;
            }
            let mut cost = (q.cx() - wx).hypot((q.cy() - wy) * 1.3);
            let (mq, ma) = (is_modifier(q.code), is_modifier(&a.src));
            if mq && ma {
                cost -= 1.2;
            } else if mq != ma {
                cost += 0.4;
            }
            if cost < best_cost {
                best_cost = cost;
                best = Some(q.code);
            }
        }
        if let Some(b) = best {
            res.insert(&a.src, b.into());
            used.insert(b.into());
        }
    }

    for a in rest {
        if let Some(d) = res.get(a.src.as_str()) {
            out.push(Remap {
                src: a.src.clone(),
                dst: d.clone(),
                name: a.name.clone(),
                mv: false,
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn miroir_garde_gauche_et_droite() {
        let s = Settings {
            mode: Mode::Mirror,
            ..Settings::default()
        };
        let r = compute(&s).unwrap();
        let src_de = |dst: &str| r.iter().find(|x| x.dst == dst).map(|x| x.src.as_str());
        // O haut, K gauche, L bas, ; droite : comme la proposition automatique.
        assert_eq!(src_de("KeyO"), Some("KeyW"));
        assert_eq!(src_de("KeyK"), Some("KeyA"));
        assert_eq!(src_de("KeyL"), Some("KeyS"));
        assert_eq!(src_de("Semicolon"), Some("KeyD"));
        // Chaque touche reste accessible une seule fois.
        let mut dst: Vec<_> = r.iter().map(|x| x.dst.as_str()).collect();
        let mut src: Vec<_> = r.iter().map(|x| x.src.as_str()).collect();
        dst.sort();
        src.sort();
        assert_eq!(dst, src);
        dst.dedup();
        assert_eq!(dst.len(), r.len());
    }

    #[test]
    fn auto_place_oklm_et_le_miroir() {
        let r = compute(&Settings::default()).unwrap();
        let dst = |src: &str| r.iter().find(|x| x.src == src).map(|x| x.dst.as_str());
        assert_eq!(dst("KeyW"), Some("KeyO"));
        assert_eq!(dst("KeyE"), Some("KeyI"));
        assert_eq!(dst("ShiftLeft"), Some("ShiftRight"));
        assert_eq!(dst("Space"), Some("Space"));
        assert_eq!(r.len(), 26);
    }

    #[test]
    fn erreurs() {
        let mut s = Settings {
            mode: Mode::Move,
            ..Settings::default()
        };
        s.movement.up = "Inconnue".into();
        assert!(compute(&s).is_err());
        s.movement = Movement::ijkl();
        s.movement.down = "KeyI".into();
        assert!(compute(&s).unwrap_err().0.contains("deux directions"));
        let mut s = Settings::default();
        s.acts.push(Act {
            src: "Toto".into(),
            name: "x".into(),
            on: true,
        });
        assert!(compute(&s).is_err());
    }

    #[test]
    fn jamais_deux_actions_sur_la_meme_touche() {
        for m in [
            Movement::oklm(),
            Movement::ijkl(),
            Movement::arrows(),
            Movement::numpad(),
        ] {
            for mirror in [true, false] {
                let s = Settings {
                    mode: Mode::Move,
                    movement: m.clone(),
                    mirror,
                    ..Settings::default()
                };
                let r = compute(&s).unwrap();
                let mut seen = HashSet::new();
                for x in &r {
                    assert!(seen.insert(&x.dst), "{} utilisée deux fois", x.dst);
                    assert!(!is_banned(&x.dst));
                }
            }
        }
    }
}
