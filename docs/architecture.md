# Architecture

Tout l'outil tient dans [`web/index.html`](../web/index.html) : HTML, CSS et JavaScript, sans dépendance. Seule la police Barlow est chargée depuis Google Fonts. Il suffit d'ouvrir le fichier dans un navigateur pour l'utiliser.

## Données

| Nom | Rôle |
|---|---|
| `K`, `KM` | Liste des touches `{c, x, y, w, h, cx, cy}`, et index par code. Construites par `row(y, x, liste)`. |
| `NAMES`, `LAY` | Libellés affichés : touches spéciales, puis surcharges AZERTY et QWERTY. |
| `SC` | Code de touche → scancode, pour AutoHotkey. |
| `KD` / `kd()` | Code de touche → nom keyd. |
| `ACT0` | Les 26 actions par défaut (`[code, nom]`). |
| `SRC_MV`, `PRESETS` | Touches de déplacement d'origine (ZQSD) et préréglages (OKLM, IJKL, flèches, pavé). |
| `MROWS` | Les 4 rangées inversées en mode miroir. |
| `BAN`, `MOD` | Touches interdites (Windows, Verr. num) et modificateurs (Maj, Ctrl, Alt). |

## État (`S`)

```js
{
  mode: 'auto' | 'move' | 'mirror',
  layout: 'azerty' | 'qwerty',
  move: { up, left, down, right },  // codes choisis en mode « mes touches »
  mirror: true, keep: true, mods: true,
  acts: [{ src, name, on }],
  ov: { [src]: dst },               // retouches manuelles
  fmt: 'ahk' | 'keyd' | 'json'
}
```

- `S` est sauvé dans `localStorage` (clé `clavier-gaucher-v1`) à chaque modification.
- `commit(fn)` enregistre l'état précédent dans la pile d'annulation `U` (60 états au plus), applique `fn`, sauvegarde, puis redessine.

## Fonctions

| Fonction | Rôle |
|---|---|
| `compute()` | Calcule le remappage selon le mode, voir [algorithme.md](algorithme.md). Renvoie `[{src, dst, name, mv}]`. |
| `render()` | Recalcule, puis appelle les fonctions ci-dessous. |
| `renderKb()` | Dessine les touches (positionnées en absolu) et les arcs SVG. L'unité vaut `largeur / 23`, entre 30 et 54 px. Un `ResizeObserver` redessine quand la taille change. |
| `renderSide()` | Panneau de réglages propre au mode. |
| `renderTable()` | Tableau des actions, ou liste des paires en mode miroir. |
| `exportText()` | Texte AutoHotkey, keyd ou JSON. |
| `keyClick()`, `setPick()` | Choix des touches de déplacement et retouches manuelles. |

## Pistes d'évolution

- **Application de bureau** : reprendre `compute()` dans Electron ou Tauri pour appliquer le remappage directement, sans passer par AutoHotkey ou keyd.
- **Export Karabiner-Elements** (macOS) : générer le JSON des « complex modifications ».
- **Profils par jeu** : enregistrer plusieurs listes d'actions, par exemple FPS, MOBA, MMO.
- **Autres dispositions** : QWERTZ, BÉPO.
- **Clavier sans pavé numérique** (TKL ou 60 %) : retirer les blocs absents du modèle pour que l'algorithme ne les propose pas.
- **Neutraliser les anciennes touches** : ajouter une option qui exporte `SCxxx::return` pour les touches libérées.
