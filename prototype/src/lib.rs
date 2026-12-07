//! Logique du prototype, sans aucun appel à Windows : elle se teste sur n'importe quel système.
//!
//! Une touche est désignée par son **scancode** (jeu 1). Le bit `0x100` indique une touche
//! « étendue » (préfixe E0), comme dans AutoHotkey : `SC11D` = Ctrl droite.

use std::collections::HashMap;

/// Scancode d'une touche. Bit `0x100` = touche étendue.
pub type Sc = u16;

/// Codes physiques (`KeyboardEvent.code`, ceux de l'outil web) et leur scancode.
/// Cette table reprend exactement la table `SC` de `web/index.html`.
#[rustfmt::skip]
pub const CODES: &[(&str, Sc)] = &[
    ("Backquote", 0x029), ("Digit1", 0x002), ("Digit2", 0x003), ("Digit3", 0x004),
    ("Digit4", 0x005), ("Digit5", 0x006), ("Digit6", 0x007), ("Digit7", 0x008),
    ("Digit8", 0x009), ("Digit9", 0x00A), ("Digit0", 0x00B), ("Minus", 0x00C),
    ("Equal", 0x00D), ("Backspace", 0x00E), ("Tab", 0x00F),
    ("KeyQ", 0x010), ("KeyW", 0x011), ("KeyE", 0x012), ("KeyR", 0x013), ("KeyT", 0x014),
    ("KeyY", 0x015), ("KeyU", 0x016), ("KeyI", 0x017), ("KeyO", 0x018), ("KeyP", 0x019),
    ("BracketLeft", 0x01A), ("BracketRight", 0x01B), ("Enter", 0x01C), ("ControlLeft", 0x01D),
    ("KeyA", 0x01E), ("KeyS", 0x01F), ("KeyD", 0x020), ("KeyF", 0x021), ("KeyG", 0x022),
    ("KeyH", 0x023), ("KeyJ", 0x024), ("KeyK", 0x025), ("KeyL", 0x026), ("Semicolon", 0x027),
    ("Quote", 0x028), ("ShiftLeft", 0x02A), ("Backslash", 0x02B),
    ("KeyZ", 0x02C), ("KeyX", 0x02D), ("KeyC", 0x02E), ("KeyV", 0x02F), ("KeyB", 0x030),
    ("KeyN", 0x031), ("KeyM", 0x032), ("Comma", 0x033), ("Period", 0x034), ("Slash", 0x035),
    ("ShiftRight", 0x036), ("NumpadMultiply", 0x037), ("AltLeft", 0x038), ("Space", 0x039),
    ("CapsLock", 0x03A), ("NumLock", 0x145), ("NumpadDivide", 0x135),
    ("Numpad7", 0x047), ("Numpad8", 0x048), ("Numpad9", 0x049), ("NumpadSubtract", 0x04A),
    ("Numpad4", 0x04B), ("Numpad5", 0x04C), ("Numpad6", 0x04D), ("NumpadAdd", 0x04E),
    ("Numpad1", 0x04F), ("Numpad2", 0x050), ("Numpad3", 0x051), ("Numpad0", 0x052),
    ("NumpadDecimal", 0x053), ("IntlBackslash", 0x056), ("NumpadEnter", 0x11C),
    ("ControlRight", 0x11D), ("AltRight", 0x138), ("Home", 0x147), ("ArrowUp", 0x148),
    ("PageUp", 0x149), ("ArrowLeft", 0x14B), ("ArrowRight", 0x14D), ("End", 0x14F),
    ("ArrowDown", 0x150), ("PageDown", 0x151), ("Insert", 0x152), ("Delete", 0x153),
    ("MetaLeft", 0x15B), ("MetaRight", 0x15C), ("ContextMenu", 0x15D),
];

/// Scancode d'un code physique (`"KeyO"` → `0x018`).
pub fn sc_from_code(code: &str) -> Option<Sc> {
    CODES.iter().find(|(c, _)| *c == code).map(|&(_, s)| s)
}

/// Nom lisible d'un scancode : `KeyO (SC018)`, ou `SC0xx` s'il n'est pas dans la table.
pub fn label(sc: Sc) -> String {
    match CODES.iter().find(|&&(_, s)| s == sc) {
        Some((c, _)) => format!("{c} (SC{sc:03X})"),
        None => format!("SC{sc:03X}"),
    }
}

/// Lit une touche : un code physique (`KeyO`), ou un scancode hexadécimal (`SC018`, `0x18`, `18`).
pub fn parse_key(s: &str) -> Result<Sc, String> {
    let t = s.trim();
    if let Some(sc) = sc_from_code(t) {
        return Ok(sc);
    }
    let hex = t
        .strip_prefix("SC")
        .or_else(|| t.strip_prefix("sc"))
        .or_else(|| t.strip_prefix("0x"))
        .or_else(|| t.strip_prefix("0X"))
        .unwrap_or(t);
    match u16::from_str_radix(hex, 16) {
        Ok(v) if v != 0 && v <= 0x1FF => Ok(v),
        _ => Err(format!(
            "touche inconnue : « {t} » (attendu : un code comme KeyO, ou un scancode comme SC018)"
        )),
    }
}

/// Remappage : touche physique appuyée → touche envoyée.
pub type Mapping = HashMap<Sc, Sc>;

/// Remappage par défaut du prototype : O K L M → Z Q S D (en AZERTY), c'est-à-dire
/// les positions physiques O K L ; → W A S D.
pub fn default_mapping() -> Mapping {
    [
        ("KeyO", "KeyW"),
        ("KeyK", "KeyA"),
        ("KeyL", "KeyS"),
        ("Semicolon", "KeyD"),
    ]
    .iter()
    .map(|(a, b)| (sc_from_code(a).unwrap(), sc_from_code(b).unwrap()))
    .collect()
}

/// Lit un argument `--map NOUVELLE=ENVOYEE`, par exemple `KeyO=KeyW` ou `SC018=SC011`.
pub fn parse_map_arg(arg: &str) -> Result<(Sc, Sc), String> {
    let (a, b) = arg
        .split_once('=')
        .ok_or_else(|| format!("--map attend NOUVELLE=ENVOYEE, reçu « {arg} »"))?;
    Ok((parse_key(a)?, parse_key(b)?))
}

/// Lit l'export JSON de l'outil web (`{"remappage":[{"nouvelle_touche":"KeyO","envoie":"KeyW"}, …]}`).
pub fn mapping_from_profile(json: &str) -> Result<Mapping, String> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("JSON invalide : {e}"))?;
    let rows = v.get("remappage").and_then(|r| r.as_array()).ok_or(
        "le JSON ne contient pas de liste « remappage » (utilisez l'export JSON de l'outil web)",
    )?;
    let mut m = Mapping::new();
    for (i, r) in rows.iter().enumerate() {
        let field = |k: &str| {
            r.get(k)
                .and_then(|x| x.as_str())
                .ok_or_else(|| format!("ligne {} : champ « {k} » manquant", i + 1))
        };
        let (new, sent) = (
            parse_key(field("nouvelle_touche")?)?,
            parse_key(field("envoie")?)?,
        );
        if m.insert(new, sent).is_some() {
            return Err(format!(
                "ligne {} : la touche {} est remappée deux fois",
                i + 1,
                label(new)
            ));
        }
    }
    if m.is_empty() {
        return Err("le profil ne contient aucun remappage".into());
    }
    Ok(m)
}

/// Options de la ligne de commande.
#[derive(Debug, Default, PartialEq)]
pub struct Config {
    pub profile: Option<String>,
    pub maps: Vec<(Sc, Sc)>,
    pub journal: bool,
    pub help: bool,
}

pub fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Config, String> {
    let mut c = Config::default();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--profil" => {
                c.profile = Some(it.next().ok_or("--profil attend un chemin de fichier")?)
            }
            "--map" => c.maps.push(parse_map_arg(
                &it.next().ok_or("--map attend NOUVELLE=ENVOYEE")?,
            )?),
            "--journal" => c.journal = true,
            "--aide" | "-h" | "--help" => c.help = true,
            _ => return Err(format!("option inconnue : « {a} » (voir --aide)")),
        }
    }
    Ok(c)
}

/// Ce que le moteur décide pour une frappe.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Action {
    /// Laisser passer la frappe d'origine.
    Pass,
    /// Bloquer la frappe d'origine et envoyer cette touche (appui ou relâchement selon `up`).
    Replace { sc: Sc, up: bool },
}

/// Moteur de remappage, sans appel système.
///
/// Garantit que le relâchement d'une touche est envoyé pour la **même** touche que son appui,
/// même si le remappage est coupé entre les deux : aucune touche ne reste enfoncée.
pub struct Engine {
    map: Mapping,
    held: HashMap<Sc, Sc>,
    enabled: bool,
}

impl Engine {
    pub fn new(map: Mapping) -> Self {
        Engine {
            map,
            held: HashMap::new(),
            enabled: true,
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn on_key(&mut self, sc: Sc, up: bool) -> Action {
        if up {
            // Relâchement : on relâche ce qu'on a réellement envoyé à l'appui, ou rien.
            return match self.held.remove(&sc) {
                Some(dst) => Action::Replace { sc: dst, up: true },
                None => Action::Pass,
            };
        }
        if !self.enabled {
            return Action::Pass;
        }
        match self.map.get(&sc) {
            Some(&dst) => {
                // Répétition automatique : même touche envoyée à chaque appui répété.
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
    pub fn toggle(&mut self) -> Vec<Sc> {
        self.enabled = !self.enabled;
        if self.enabled {
            Vec::new()
        } else {
            self.release_all()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sc(c: &str) -> Sc {
        sc_from_code(c).unwrap()
    }

    #[test]
    fn table_sans_doublon() {
        for (i, (c, s)) in CODES.iter().enumerate() {
            for (c2, s2) in &CODES[i + 1..] {
                assert_ne!(c, c2, "code en double");
                assert_ne!(s, s2, "scancode en double : {c} et {c2}");
            }
        }
        assert_eq!(CODES.len(), 89); // les 89 touches du modèle de l'outil web
    }

    #[test]
    fn lecture_des_touches() {
        assert_eq!(parse_key("KeyO"), Ok(0x018));
        assert_eq!(parse_key("SC11D"), Ok(0x11D));
        assert_eq!(parse_key("0x18"), Ok(0x018));
        assert_eq!(parse_key("18"), Ok(0x018));
        assert!(parse_key("Toto").is_err());
        assert!(parse_key("SC200").is_err());
        assert!(parse_key("0").is_err());
        assert_eq!(label(0x11D), "ControlRight (SC11D)");
        assert_eq!(label(0x1FF), "SC1FF");
    }

    #[test]
    fn mappage_par_defaut_oklm() {
        let m = default_mapping();
        assert_eq!(m.len(), 4);
        assert_eq!(m[&sc("KeyO")], sc("KeyW"));
        assert_eq!(m[&sc("Semicolon")], sc("KeyD"));
    }

    #[test]
    fn arguments() {
        let a = |v: &[&str]| parse_args(v.iter().map(|s| s.to_string()));
        assert_eq!(a(&[]).unwrap(), Config::default());
        let c = a(&["--map", "KeyO=KeyW", "--map", "SC11D=SC01D", "--journal"]).unwrap();
        assert_eq!(c.maps, vec![(0x018, 0x011), (0x11D, 0x01D)]);
        assert!(c.journal);
        assert_eq!(
            a(&["--profil", "p.json"]).unwrap().profile.as_deref(),
            Some("p.json")
        );
        assert!(a(&["--map"]).is_err());
        assert!(a(&["--map", "KeyO"]).is_err());
        assert!(a(&["--inconnu"]).is_err());
    }

    #[test]
    fn profil_json_de_l_outil_web() {
        let j = r#"{"disposition":"azerty","mode":"auto","remappage":[
            {"action":"Avancer","nouvelle_touche":"KeyO","envoie":"KeyW","libelle":"O → Z"},
            {"action":"Courir","nouvelle_touche":"ShiftRight","envoie":"ShiftLeft","libelle":"Maj"},
            {"action":null,"nouvelle_touche":"ControlRight","envoie":"ControlLeft","libelle":"Ctrl"}]}"#;
        let m = mapping_from_profile(j).unwrap();
        assert_eq!(m.len(), 3);
        assert_eq!(m[&0x036], 0x02A);
        assert_eq!(m[&0x11D], 0x01D);
        assert!(mapping_from_profile("{}").is_err());
        assert!(mapping_from_profile(r#"{"remappage":[]}"#).is_err());
        assert!(mapping_from_profile(r#"{"remappage":[{"nouvelle_touche":"KeyO"}]}"#).is_err());
        let doublon = r#"{"remappage":[{"nouvelle_touche":"KeyO","envoie":"KeyW"},{"nouvelle_touche":"KeyO","envoie":"KeyA"}]}"#;
        assert!(mapping_from_profile(doublon).is_err());
    }

    #[test]
    fn appui_relachement_et_repetition() {
        let mut e = Engine::new(default_mapping());
        let (o, z) = (sc("KeyO"), sc("KeyW"));
        assert_eq!(e.on_key(o, false), Action::Replace { sc: z, up: false });
        assert_eq!(e.on_key(o, false), Action::Replace { sc: z, up: false }); // répétition
        assert_eq!(e.on_key(o, true), Action::Replace { sc: z, up: true });
        assert_eq!(e.on_key(sc("KeyE"), false), Action::Pass);
        assert_eq!(e.on_key(sc("KeyE"), true), Action::Pass);
    }

    #[test]
    fn couper_pendant_un_appui_ne_bloque_aucune_touche() {
        let mut e = Engine::new(default_mapping());
        let (o, z) = (sc("KeyO"), sc("KeyW"));
        e.on_key(o, false);
        assert_eq!(e.toggle(), vec![z]); // coupé : Z est relâchée tout de suite
        assert!(!e.enabled());
        assert_eq!(e.on_key(o, false), Action::Pass); // O redevient O
        assert_eq!(e.on_key(o, true), Action::Pass);
        assert_eq!(e.toggle(), Vec::<Sc>::new());
        assert!(e.enabled());
    }

    #[test]
    fn touche_appuyee_avant_activation() {
        let mut e = Engine::new(default_mapping());
        e.toggle();
        let o = sc("KeyO");
        assert_eq!(e.on_key(o, false), Action::Pass);
        e.toggle();
        // Le relâchement de O doit passer tel quel, sinon O resterait enfoncée.
        assert_eq!(e.on_key(o, true), Action::Pass);
    }

    #[test]
    fn echange_de_deux_touches() {
        let mut m = Mapping::new();
        m.insert(sc("KeyQ"), sc("KeyP"));
        m.insert(sc("KeyP"), sc("KeyQ"));
        let mut e = Engine::new(m);
        assert_eq!(
            e.on_key(sc("KeyQ"), false),
            Action::Replace {
                sc: sc("KeyP"),
                up: false
            }
        );
        assert_eq!(
            e.on_key(sc("KeyP"), false),
            Action::Replace {
                sc: sc("KeyQ"),
                up: false
            }
        );
        assert_eq!(e.release_all(), vec![sc("KeyQ"), sc("KeyP")]);
    }
}
