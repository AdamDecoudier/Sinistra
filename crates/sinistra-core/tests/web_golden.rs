//! Vérifie que sinistra-core donne exactement les mêmes résultats que l'outil web.
//! Le fichier de référence est produit par `node tools/golden.js`.

use serde::Deserialize;
use sinistra_core::{compute, keyboard, layout::DEFAULT_ACTS, Profile, Remap, Settings};
use std::collections::HashMap;

#[derive(Deserialize)]
struct WebKey {
    code: String,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[derive(Deserialize)]
struct WebAct {
    src: String,
    nom: String,
}

#[derive(Deserialize)]
struct Case {
    nom: String,
    etat: Settings,
    attendu: Vec<Remap>,
}

#[derive(Deserialize)]
struct ExportCase {
    nom: String,
    etat: Settings,
    disposition: String,
    attendu: serde_json::Value,
}

#[derive(Deserialize)]
struct Golden {
    scancodes: HashMap<String, u16>,
    touches: Vec<WebKey>,
    actions_par_defaut: Vec<WebAct>,
    cas: Vec<Case>,
    export_json_auto: serde_json::Value,
    exports: Vec<ExportCase>,
}

fn golden() -> Golden {
    serde_json::from_str(include_str!("fixtures/web-golden.json"))
        .expect("fichier de référence lisible")
}

#[test]
fn meme_clavier_que_l_outil_web() {
    let g = golden();
    let keys = keyboard::keys();
    assert_eq!(keys.len(), g.touches.len());
    for (k, w) in keys.iter().zip(&g.touches) {
        assert_eq!(k.code, w.code, "ordre des touches");
        assert_eq!(
            (k.x, k.y, k.w, k.h),
            (w.x, w.y, w.w, w.h),
            "géométrie de {}",
            k.code
        );
        assert_eq!(
            Some(&k.sc),
            g.scancodes.get(k.code),
            "scancode de {}",
            k.code
        );
    }
    assert_eq!(g.scancodes.len(), keys.len());
}

#[test]
fn memes_actions_par_defaut() {
    let g = golden();
    let ours: Vec<(&str, &str)> = DEFAULT_ACTS.to_vec();
    let web: Vec<(&str, &str)> = g
        .actions_par_defaut
        .iter()
        .map(|a| (a.src.as_str(), a.nom.as_str()))
        .collect();
    assert_eq!(ours, web);
}

#[test]
fn memes_remappages_que_l_outil_web() {
    let g = golden();
    assert!(g.cas.len() >= 18);
    for c in &g.cas {
        let got = compute(&c.etat).unwrap_or_else(|e| panic!("{} : {e}", c.nom));
        assert_eq!(got, c.attendu, "cas « {} »", c.nom);
    }
}

#[test]
fn reglages_par_defaut_identiques() {
    // Le premier cas est le mode auto avec l'état par défaut de l'outil web.
    let g = golden();
    let auto = &g.cas[0];
    assert_eq!(auto.nom, "auto");
    assert_eq!(auto.etat, Settings::default());
}

#[test]
fn lit_l_export_json_de_l_outil_web() {
    let g = golden();
    let p = Profile::parse(&g.export_json_auto.to_string()).expect("export lisible");
    let attendu = Profile::from_settings("", "azerty", &Settings::default()).unwrap();
    assert_eq!(p.scancodes(), attendu.scancodes());
    assert_eq!(p.remappage.len(), 24);
}

#[test]
fn memes_exports_que_l_outil_web_dont_jeu_en_qwerty() {
    let g = golden();
    assert!(g.exports.len() >= 7);
    for e in &g.exports {
        let p = Profile::from_settings("", &e.disposition, &e.etat).expect(&e.nom);
        let ours: Vec<(&str, &str)> = p
            .remappage
            .iter()
            .map(|r| (r.nouvelle_touche.as_str(), r.envoie.as_str()))
            .collect();
        let web: Vec<(&str, &str)> = e.attendu["remappage"]
            .as_array()
            .expect("remappage")
            .iter()
            .map(|r| {
                (
                    r["nouvelle_touche"].as_str().unwrap(),
                    r["envoie"].as_str().unwrap(),
                )
            })
            .collect();
        assert_eq!(ours, web, "export {}", e.nom);
        // L'export de l'outil web se relit aussi tel quel.
        let relu = Profile::parse(&e.attendu.to_string()).expect(&e.nom);
        assert_eq!(relu.scancodes(), p.scancodes(), "relecture {}", e.nom);
    }
}
