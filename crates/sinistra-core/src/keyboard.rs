//! Modèle physique du clavier : la même grille que l'outil web (`web/index.html`).
//!
//! Unités : 1 = largeur d'une touche de lettre. Clavier ISO 105 touches : bloc principal
//! (x 0 → 15), navigation et flèches (x 15,5 → 18,5), pavé numérique (x 19 → 23), et la rangée
//! Échap / F1-F12 au-dessus (y = -1,25). Impr. écran, Arrêt défil. et Pause n'en font pas partie.

use std::sync::OnceLock;

/// Scancode (jeu 1). Bit `0x100` = touche étendue (préfixe E0), comme `SC11D` dans AutoHotkey.
pub type Sc = u16;

/// Une touche du modèle.
#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    /// Code physique (`KeyboardEvent.code`), par exemple `KeyO`, `ShiftRight`, `Numpad8`.
    pub code: &'static str,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub sc: Sc,
}

impl Key {
    pub fn cx(&self) -> f64 {
        self.x + self.w / 2.0
    }
    pub fn cy(&self) -> f64 {
        self.y + self.h / 2.0
    }
}

/// Scancode de chaque code physique (identique à la table `SC` de l'outil web).
#[rustfmt::skip]
const SCANCODES: &[(&str, Sc)] = &[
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
    ("Escape", 0x001), ("F1", 0x03B), ("F2", 0x03C), ("F3", 0x03D), ("F4", 0x03E),
    ("F5", 0x03F), ("F6", 0x040), ("F7", 0x041), ("F8", 0x042), ("F9", 0x043), ("F10", 0x044),
    ("F11", 0x057), ("F12", 0x058),
];

/// Une entrée de rangée : (code, largeur, hauteur).
type Item = (&'static str, f64, f64);

const fn k(c: &'static str) -> Item {
    (c, 1.0, 1.0)
}

#[rustfmt::skip]
const ROWS: &[(f64, f64, &[Item])] = &[
    (0.0, 0.0, &[k("Backquote"), k("Digit1"), k("Digit2"), k("Digit3"), k("Digit4"), k("Digit5"),
        k("Digit6"), k("Digit7"), k("Digit8"), k("Digit9"), k("Digit0"), k("Minus"), k("Equal"),
        ("Backspace", 2.0, 1.0)]),
    (1.0, 0.0, &[("Tab", 1.5, 1.0), k("KeyQ"), k("KeyW"), k("KeyE"), k("KeyR"), k("KeyT"),
        k("KeyY"), k("KeyU"), k("KeyI"), k("KeyO"), k("KeyP"), k("BracketLeft"),
        k("BracketRight"), ("Enter", 1.5, 2.0)]),
    (2.0, 0.0, &[("CapsLock", 1.75, 1.0), k("KeyA"), k("KeyS"), k("KeyD"), k("KeyF"), k("KeyG"),
        k("KeyH"), k("KeyJ"), k("KeyK"), k("KeyL"), k("Semicolon"), k("Quote"),
        ("Backslash", 0.75, 1.0)]),
    (3.0, 0.0, &[("ShiftLeft", 1.25, 1.0), k("IntlBackslash"), k("KeyZ"), k("KeyX"), k("KeyC"),
        k("KeyV"), k("KeyB"), k("KeyN"), k("KeyM"), k("Comma"), k("Period"), k("Slash"),
        ("ShiftRight", 2.75, 1.0)]),
    (4.0, 0.0, &[("ControlLeft", 1.25, 1.0), ("MetaLeft", 1.25, 1.0), ("AltLeft", 1.25, 1.0),
        ("Space", 6.25, 1.0), ("AltRight", 1.25, 1.0), ("MetaRight", 1.25, 1.0),
        ("ContextMenu", 1.25, 1.0), ("ControlRight", 1.25, 1.0)]),
    (0.0, 15.5, &[k("Insert"), k("Home"), k("PageUp")]),
    (1.0, 15.5, &[k("Delete"), k("End"), k("PageDown")]),
    (3.0, 16.5, &[k("ArrowUp")]),
    (4.0, 15.5, &[k("ArrowLeft"), k("ArrowDown"), k("ArrowRight")]),
    (0.0, 19.0, &[k("NumLock"), k("NumpadDivide"), k("NumpadMultiply"), k("NumpadSubtract")]),
    (1.0, 19.0, &[k("Numpad7"), k("Numpad8"), k("Numpad9"), ("NumpadAdd", 1.0, 2.0)]),
    (2.0, 19.0, &[k("Numpad4"), k("Numpad5"), k("Numpad6")]),
    (3.0, 19.0, &[k("Numpad1"), k("Numpad2"), k("Numpad3"), ("NumpadEnter", 1.0, 2.0)]),
    (4.0, 19.0, &[("Numpad0", 2.0, 1.0), k("NumpadDecimal")]),
    // Rangée Échap / F1-F12, en dernier pour garder l'ordre des autres touches.
    (-1.25, 0.0, &[k("Escape")]),
    (-1.25, 2.0, &[k("F1"), k("F2"), k("F3"), k("F4")]),
    (-1.25, 6.5, &[k("F5"), k("F6"), k("F7"), k("F8")]),
    (-1.25, 11.0, &[k("F9"), k("F10"), k("F11"), k("F12")]),
];

/// Toutes les touches, dans le même ordre que l'outil web (cet ordre départage les égalités).
pub fn keys() -> &'static [Key] {
    static KEYS: OnceLock<Vec<Key>> = OnceLock::new();
    KEYS.get_or_init(|| {
        let mut v = Vec::new();
        for &(y, x0, items) in ROWS {
            let mut x = x0;
            for &(code, w, h) in items {
                let sc = SCANCODES
                    .iter()
                    .find(|(c, _)| *c == code)
                    .map(|&(_, s)| s)
                    .unwrap_or_else(|| panic!("scancode manquant pour {code}"));
                v.push(Key {
                    code,
                    x,
                    y,
                    w,
                    h,
                    sc,
                });
                x += w;
            }
        }
        v
    })
}

/// La touche d'un code physique.
pub fn key(code: &str) -> Option<&'static Key> {
    keys().iter().find(|k| k.code == code)
}

/// Scancode d'un code physique.
pub fn scancode(code: &str) -> Option<Sc> {
    key(code).map(|k| k.sc)
}

/// Code physique d'un scancode.
pub fn code_of(sc: Sc) -> Option<&'static str> {
    keys().iter().find(|k| k.sc == sc).map(|k| k.code)
}

/// Touches jamais proposées par l'algorithme : Windows (menu Démarrer) et Verr. num.
pub fn is_banned(code: &str) -> bool {
    matches!(code, "MetaLeft" | "MetaRight" | "NumLock")
}

/// Rangée du haut : Échap et F1 à F12. Le placement automatique ne les mélange pas avec les
/// autres touches.
pub fn is_function_row(code: &str) -> bool {
    code == "Escape"
        || code
            .strip_prefix('F')
            .and_then(|n| n.parse::<u8>().ok())
            .is_some_and(|n| (1..=12).contains(&n))
}

/// Modificateurs : Maj, Ctrl, Alt (gauche et droite).
pub fn is_modifier(code: &str) -> bool {
    matches!(
        code,
        "ShiftLeft" | "ShiftRight" | "ControlLeft" | "ControlRight" | "AltLeft" | "AltRight"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rangees_completes() {
        assert_eq!(keys().len(), 102);
        assert_eq!(SCANCODES.len(), 102);
        // La rangée F se termine à 15, comme le bloc principal.
        let f12 = key("F12").unwrap();
        assert_eq!((f12.x + f12.w, f12.y), (15.0, -1.25));
        // Chaque rangée du bloc principal fait 15 unités (Entrée occupe la fin des rangées 1 et 2).
        for y in [0.0, 1.0, 3.0, 4.0] {
            let end = keys()
                .iter()
                .filter(|k| k.y == y && k.x < 15.0)
                .map(|k| k.x + k.w)
                .fold(0.0, f64::max);
            assert_eq!(end, 15.0, "rangée {y}");
        }
        let entree = key("Enter").unwrap();
        assert_eq!((entree.x, entree.y, entree.h), (13.5, 1.0, 2.0));
        assert_eq!(
            key("Backslash").unwrap().x + key("Backslash").unwrap().w,
            13.5
        );
    }

    #[test]
    fn codes_et_scancodes() {
        assert_eq!(scancode("KeyO"), Some(0x018));
        assert_eq!(scancode("ControlRight"), Some(0x11D));
        assert_eq!(code_of(0x11D), Some("ControlRight"));
        assert_eq!(scancode("Inconnue"), None);
        assert!(is_banned("MetaLeft") && !is_banned("KeyA"));
        assert!(is_modifier("AltRight") && !is_modifier("CapsLock"));
        assert_eq!(scancode("Escape"), Some(0x001));
        assert_eq!(scancode("F10"), Some(0x044));
        assert_eq!(scancode("F11"), Some(0x057));
        assert!(is_function_row("F1") && is_function_row("F12") && is_function_row("Escape"));
        assert!(!is_function_row("F13") && !is_function_row("F") && !is_function_row("KeyF"));
        // Chaque scancode correspond à une seule touche.
        let mut scs: Vec<_> = keys().iter().map(|k| k.sc).collect();
        scs.sort();
        scs.dedup();
        assert_eq!(scs.len(), keys().len());
    }
}
