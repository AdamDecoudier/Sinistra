# Exports

L'outil génère deux formats : un script **AutoHotkey v2**, qui applique le remappage sur Windows dès aujourd'hui, et un fichier **JSON**. Le bouton « Copier » copie le texte. Si le navigateur refuse l'accès au presse-papiers, le texte est sélectionné et il suffit de faire Ctrl+C.

Dans les deux formats, une ligne veut dire : **appuyer sur la nouvelle touche envoie l'ancienne**. Le jeu continue de recevoir ses touches habituelles.

## AutoHotkey v2

```ahk
#Requires AutoHotkey v2.0
; Clavier gaucher, proposition auto (AZERTY)
; Appuyer sur la nouvelle touche envoie l'ancienne : le jeu n'y voit que du feu.
; #HotIf WinActive("ahk_exe VotreJeu.exe")  ; décommentez pour limiter au jeu

SC018::SC011  ; Avancer : O envoie Z
SC025::SC01E  ; Aller à gauche : K envoie Q
SC026::SC01F  ; Reculer : L envoie S
SC027::SC020  ; Aller à droite : M envoie D
SC036::SC02A  ; Courir : Maj (droite) envoie Maj (gauche)
...
```

- Les touches sont désignées par leur **scancode** (`SCxxx`), pas par leur lettre. Le script marche donc pareil en AZERTY et en QWERTY.
- Installation :
  1. Installer AutoHotkey v2.
  2. Coller le texte dans un fichier `sinistra.ahk`.
  3. Double-cliquer sur le fichier.
- Pour que le remappage ne marche que dans le jeu, décommentez la ligne `#HotIf` et remplacez `VotreJeu.exe` par le nom de l'exécutable du jeu.
- Les échanges, par exemple A ↔ P en mode miroir, fonctionnent : AutoHotkey n'enchaîne pas les remappages entre eux.

Scancodes utilisés (jeu 1), par exemple :

| Touche | SC | Touche | SC |
|---|---|---|---|
| 1 à 0 | 002 à 00B | Maj gauche / droite | 02A / 036 |
| Rangée A–P (Q–P en QWERTY) | 010 à 019 | Ctrl gauche / droite | 01D / 11D |
| Rangée Q–L (A–L en QWERTY) | 01E à 026 | Alt / Alt Gr | 038 / 138 |
| Rangée W–N (Z–M en QWERTY) | 02C à 032 | Espace | 039 |
| Flèches ↑ ← → ↓ | 148 14B 14D 150 | Pavé 7 8 9 / 4 5 6 | 047–049 / 04B–04D |

## JSON

```json
{
  "disposition": "azerty",
  "mode": "auto",
  "remappage": [
    { "action": "Avancer", "nouvelle_touche": "KeyO", "envoie": "KeyW", "libelle": "O → Z" }
  ]
}
```

- Les codes sont ceux de `KeyboardEvent.code`.
- C'est le format prévu pour les profils de la future application Windows (voir [plan-application.md](plan-application.md)).
- Il peut aussi servir de fiche de référence pour réassigner les touches dans les options d'un jeu.

## Jeu en QWERTY

Avec l'option « Jeu en QWERTY » (voir [modes.md](modes.md)), la première ligne du script AutoHotkey l'indique, et la touche envoyée (`envoie` en JSON, partie droite de `SCxxx::SCyyy` en AutoHotkey) est déjà traduite : c'est la touche qui produit, en AZERTY, la lettre QWERTY attendue par le jeu. Les commentaires et le champ `libelle` donnent la lettre vue par le jeu, par exemple `O → W`.

## Conseil

Le plus sûr reste de **réassigner les touches dans les options du jeu**, en suivant le tableau de l'outil. Certains anti-triche de jeux compétitifs peuvent signaler ou bloquer les outils de remappage comme AutoHotkey.
