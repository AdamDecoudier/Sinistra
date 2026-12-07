# Phase 1 : bibliothèque commune `sinistra-core`

**But :** disposer en Rust du modèle du clavier, du calcul du remappage et du format des profils, avec **exactement** les mêmes résultats que l'outil web. Cette bibliothèque n'accède pas au système : elle sera utilisée par le moteur clavier (phase 2) et par l'application (phase 3).

Le code est dans [`crates/sinistra-core/`](../crates/sinistra-core).

## Contenu

| Module | Rôle |
|---|---|
| `keyboard` | Les 102 touches du modèle (89 à l'origine, plus Échap et F1-F12) (position, taille, scancode), dans le même ordre que l'outil web. Fonctions `keys()`, `key(code)`, `scancode(code)`, `code_of(sc)`, `is_banned`, `is_modifier`. |
| `layout` | Les réglages (`Settings`, mêmes champs que l'état de l'outil web), les 26 actions par défaut, les préréglages (`Movement::oklm()`, `ijkl()`, `arrows()`, `numpad()`) et `compute()`, la traduction exacte de l'algorithme décrit dans [algorithme.md](algorithme.md). |
| `profile` | Le format JSON des profils, sa lecture, sa vérification et sa conversion en scancodes pour le moteur. |

Exemple :

```rust
use sinistra_core::{Mode, Movement, Profile, Settings};

let reglages = Settings { mode: Mode::Move, movement: Movement::arrows(), ..Settings::default() };
let profil = Profile::from_settings("Mon jeu", "azerty", &reglages)?;
let paires = profil.scancodes(); // [(0x148, 0x011), …] : ↑ envoie Z, etc.
std::fs::write("mon-jeu.json", profil.to_json())?;
```

`compute()` renvoie une erreur lisible, en français, si une touche est inconnue ou si deux directions de déplacement utilisent la même touche.

## Format de profil, version 1

```json
{
  "version": 1,
  "nom": "Mon jeu",
  "disposition": "azerty",
  "mode": "auto",
  "programmes": ["MonJeu.exe"],
  "remappage": [
    { "action": "Avancer", "nouvelle_touche": "KeyO", "envoie": "KeyW" }
  ],
  "reglages": { "mode": "auto", "move": { "up": "KeyI", "left": "KeyJ", "down": "KeyK", "right": "KeyL" }, "…": "…" }
}
```

| Champ | Obligatoire | Sens |
|---|---|---|
| `version` | non (1 par défaut) | Version du format. Toute autre valeur que 1 est refusée. |
| `nom` | non | Nom affiché du profil. |
| `disposition` | non (`azerty` par défaut) | `azerty` ou `qwerty`. Ne change que les libellés : les touches sont des positions physiques. |
| `mode` | non | `auto`, `move` ou `mirror`, pour information. |
| `programmes` | non | Programmes (`.exe`) pour lesquels le profil s'active. Vide : partout. Utilisé à partir de la phase 2. |
| `remappage` | **oui** | Appuyer sur `nouvelle_touche` envoie `envoie`. Codes physiques (`KeyboardEvent.code`). `action` et `libelle` sont facultatifs. |
| `reglages` | non | Les réglages qui ont produit le profil, pour pouvoir le modifier ensuite. |

**Compatibilité :** l'export JSON de l'outil web, qui n'a pas de champ `version`, est lu directement comme un profil version 1.

Un profil est refusé si :
- une touche est inconnue ;
- une même touche est remappée deux fois ;
- la disposition n'est ni `azerty` ni `qwerty` ;
- la version n'est pas 1.

## Garantie : mêmes résultats que l'outil web

[`tools/golden.js`](../tools/golden.js) ouvre `web/index.html` dans Chromium, exécute la fonction `compute()` de l'outil sur 18 cas et enregistre les résultats dans `crates/sinistra-core/tests/fixtures/web-golden.json`. Les 18 cas couvrent :
- le mode auto ;
- les 4 préréglages ;
- le miroir et Espace activés ou non ;
- des touches de déplacement qui chevauchent ZQSD ;
- des retouches manuelles, y compris ignorées ;
- des actions désactivées ;
- le mode miroir avec et sans Maj et Ctrl.

Ce fichier contient aussi la géométrie du clavier, la table des scancodes, les actions par défaut et un export JSON réel.

Les tests `crates/sinistra-core/tests/web_golden.rs` vérifient que Rust donne **exactement** la même chose : mêmes touches, même géométrie, mêmes scancodes, mêmes actions, et pour chaque cas le même remappage dans le même ordre. Pour s'assurer que ces tests détectent bien une erreur, on a volontairement modifié un coefficient de l'algorithme : le test a échoué, puis le coefficient a été rétabli.

Si l'algorithme de l'outil web change, il faut régénérer le fichier de référence :

```
npm install --no-save playwright@1.63.0
npx playwright install chromium
node tools/golden.js
```

Le workflow GitHub Actions **« Sinistra (Rust) »** fait notamment deux choses :
1. Sur Windows, il vérifie la mise en forme, lance clippy (avertissements bloquants) et les tests.
2. Sur une machine séparée, il régénère le fichier de référence et échoue s'il diffère de celui du dépôt. Ainsi l'outil web et le code Rust ne peuvent pas diverger sans que ce soit visible.

## Lancer les tests en local

À la racine du dépôt :

```
cargo test
```

Résultat attendu : 12 tests réussis (7 dans la bibliothèque, 5 de comparaison avec l'outil web).
