# Algorithme de placement

Cet algorithme existe en deux versions qui donnent exactement les mêmes résultats : `compute()` dans `web/index.html`, et `sinistra_core::compute` en Rust (voir [phase-1.md](phase-1.md)).

## Modèle du clavier

Le clavier est une grille physique en **unités de touche** (1 u = largeur d'une touche de lettre). Elle reprend un clavier ISO 105 touches : bloc principal, bloc de navigation et flèches, pavé numérique, et la rangée Échap / F1-F12 au-dessus (102 touches ; Impr. écran, Arrêt défil. et Pause n'en font pas partie).

Chaque touche a :
- `c` : son code physique (`KeyboardEvent.code`, par exemple `KeyW`, `Semicolon`, `Numpad8`) ;
- `x`, `y` : la position de son coin haut-gauche ;
- `w`, `h` : sa largeur et sa hauteur ;
- `cx`, `cy` : son centre, utilisé pour toutes les distances.

Le décalage des rangées est respecté : Tab mesure 1,5 u, Verr. maj 1,75 u, Maj gauche 1,25 u. Par conséquent, la touche « au-dessus » d'une autre n'est pas exactement alignée avec elle, comme sur un vrai clavier.

| Bloc | x | Rangées |
|---|---|---|
| Principal | 0 → 15 | 0 (chiffres) à 4 (Espace) |
| Navigation et flèches | 15,5 → 18,5 | 0 et 1 (Inser…Pg↓), 3 et 4 (flèches) |
| Pavé numérique | 19 → 23 | 0 à 4 |

## Modes « automatique » et « mes touches »

Entrées :
- `S` : les 4 touches de déplacement d'origine (ZQSD, codes `KeyW KeyA KeyS KeyD`) ;
- `T` : les 4 touches de déplacement choisies (OKLM en mode automatique) ;
- la liste des actions actives, avec leur touche d'origine ;
- les options `miroir` et `garder Espace`, toutes deux activées en mode automatique ;
- les retouches manuelles (`ov` : action → touche).

Étapes :

1. **Déplacement** : chaque sens prend sa touche dans `T`, et ces 4 touches sont réservées.
2. **Espace** : si l'option est active et qu'aucune retouche ne déplace Espace, Espace reste sur Espace.
3. **Retouches manuelles** : elles sont appliquées si la touche visée est libre.
4. **Centres** : on calcule `cs`, le centre de `S`, et `ct`, le centre de `T`. C'est la moyenne des centres des 4 touches.
5. **Ordre** : les actions restantes sont triées de la plus proche à la plus éloignée de `cs`. Les actions les plus utilisées, souvent voisines de ZQSD, sont placées en premier et ont les meilleures places.
6. **Position voulue** pour chaque action d'origine `p` :
   ```
   dx = p.cx - cs.x
   dy = p.cy - cs.y
   voulu = (ct.x + (miroir ? -dx : dx), ct.y + dy)
   ```
   Le miroir inverse l'axe horizontal. Le pouce de la main droite se trouve à gauche de la main, comme l'auriculaire de la main gauche se trouvait à gauche. Les doigts gardent donc leur rôle.
7. **Touche la plus proche** : parmi les touches libres et autorisées, on choisit celle qui a le coût le plus bas :
   ```
   coût = hypot(q.cx - voulu.x, (q.cy - voulu.y) × 1,3)
   coût -= 1,2   si la touche d'origine ET la touche candidate sont des modificateurs (Maj, Ctrl, Alt)
   coût += 0,4   si une seule des deux en est un
   ```
   - Le facteur 1,3 sur l'axe vertical favorise la même rangée : changer de rangée coûte plus aux doigts que glisser sur la même.
   - Le bonus des modificateurs envoie Maj gauche sur Maj droite et Ctrl gauche sur Ctrl droite quand elles sont assez proches.
   - Touches interdites : Windows gauche et droite, Verr. num.
   - Échap et F1 à F12 restent entre elles : une action venue de cette rangée ne peut aller que sur cette rangée, et les autres actions jamais. Les résultats des réglages sans touche ajoutée sont donc identiques à ceux d'avant l'ajout de cette rangée.
8. La touche choisie est réservée, puis on passe à l'action suivante.

### Exemple : ZQSD → OKLM

- `cs` = centre de Z(3,0 ; 1,5), Q(2,25 ; 2,5), S(3,25 ; 2,5), D(4,25 ; 2,5) = (3,19 ; 2,25)
- `ct` = centre de O(10,0 ; 1,5), K(9,25 ; 2,5), L(10,25 ; 2,5), M(11,25 ; 2,5) = (10,19 ; 2,25)
- E est en (4,0 ; 1,5). Donc dx = +0,81, inversé en −0,81, et la position voulue est (9,38 ; 1,5). O est prise, la plus proche est **I** (9,0 ; 1,5).
- Maj gauche est en (0,63 ; 3,5). Donc dx = −2,56, inversé en +2,56, et la position voulue est (12,75 ; 3,5). La plus proche est **Maj droite** (13,63 ; 3,5), aidée par le bonus des modificateurs.

### Cas du pavé numérique et des flèches

Le même calcul s'applique. Les touches les plus éloignées partent alors vers le bloc de navigation, Entrée et Maj droite, ou débordent sur le pavé (Entrée du pavé, `+`, `.`). C'est la façon dont jouent la plupart des gauchers sur le pavé numérique.

## Mode miroir complet

Il n'y a pas de recherche de touche la plus proche. On inverse quatre listes fixes :

```
Chiffres : Digit1 … Digit0
Haut     : KeyQ … KeyP
Milieu   : KeyA … KeyL, Semicolon
Bas      : KeyZ … KeyM, Comma, Period, Slash
```

La touche d'indice `i` est échangée avec celle d'indice `n − 1 − i`, sauf **KeyA et KeyD** (gauche et droite du déplacement) : un miroir strict inverserait la gauche et la droite. KeyA prend donc la place miroir de KeyD (KeyK) et KeyD celle de KeyA (Semicolon). Les autres paires de ces positions restent celles du miroir (KeyK → KeyD, Semicolon → KeyA) : chaque touche reste accessible une seule fois, mais ces quatre lignes ne sont plus des échanges deux à deux. Si l'option est cochée, on ajoute les échanges Maj gauche ↔ Maj droite et Ctrl gauche ↔ Ctrl droite.

## Sens d'un remappage

Chaque ligne du résultat est `{ src, dst, name }` :
- `src` : la touche d'origine, celle que le jeu attend ;
- `dst` : la nouvelle touche, celle sur laquelle l'utilisateur appuie.

Les exports produisent **« appuyer sur `dst` envoie `src` »**. Le jeu voit donc toujours ses touches d'origine et n'a pas besoin d'être reconfiguré. Les lignes où `src = dst` (par exemple Espace) ne sont pas exportées.

### Jeu en QWERTY sur un clavier AZERTY

Avec l'option « Jeu en QWERTY » et la disposition AZERTY, le calcul ci-dessus ne change pas : il se fait sur les positions, que l'on lit alors comme un clavier QWERTY (`KeyW` est la touche W du jeu). Seule la touche envoyée change : `src` est remplacée par la touche AZERTY qui produit la même lettre, avec la table `KeyA ↔ KeyQ`, `KeyW ↔ KeyZ`, `KeyM ↔ Semicolon` (une bijection, pour que chaque touche reste accessible). La traduction a lieu **avant** de retirer les lignes `src = dst` : une action restée sur sa touche A doit quand même envoyer Q. Ensuite, chacune des six touches `KeyQ KeyW KeyA Semicolon KeyZ KeyM` qui n'est la nouvelle touche d'aucune ligne reçoit une ligne « envoie sa lettre QWERTY » : tout le clavier se comporte comme un clavier QWERTY pour ces lettres.

Cette étape est faite à l'export dans l'outil web (`exportText`) et dans `Profile::from_settings` côté Rust (`game_key`). Les deux sont comparées par 7 cas d'export dans le fichier de référence (`tools/golden.js`).
