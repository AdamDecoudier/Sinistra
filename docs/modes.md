# Les modes

Les touches sont identifiées par leur **position physique** (les codes `KeyboardEvent.code` comme `KeyW` ou `Semicolon`). Elles ne dépendent pas des lettres imprimées dessus. Le choix AZERTY ou QWERTY change seulement les libellés affichés et ceux écrits dans les commentaires des exports.

Dans ce document, les touches sont nommées en AZERTY.

## 1. Proposition automatique

Pour qui : un gaucher qui joue souris à gauche et veut un résultat immédiat.

- **Déplacement** : ZQSD devient **OKLM**, soit O pour haut, K pour gauche, L pour bas et M pour droite. C'est la même forme en T inversé, sur la même rangée, sous l'index, le majeur et l'annulaire droits. En QWERTY, ce sont les touches O K L ;.
- **Actions** : elles sont placées **en miroir** autour du nouveau groupe de touches.
  - Ce que faisait l'auriculaire gauche (Maj, Ctrl, Tab, Verr. maj) passe à l'auriculaire droit : Maj droite, Ctrl droite, `$`, `ù`.
  - L'index garde ses voisines : E → I, R → U, F → J, A → P.
  - Le pouce garde **Espace**.
  - Les chiffres 1 à 5 passent sur la rangée des chiffres à droite : 1 → `)`, 2 → 0, 3 → 9…
- Le bouton « Partir de mes propres touches » passe au mode 2 avec OKLM déjà choisi, pour l'ajuster.

Exemple complet avec les 26 actions par défaut, en AZERTY :

| Action | Avant | Après |
|---|---|---|
| Avancer / Gauche / Reculer / Droite | Z Q S D | O K L M |
| Sauter | Espace | Espace |
| Courir | Maj (gauche) | Maj (droite) |
| S'accroupir | Ctrl (gauche) | Ctrl (droite) |
| Interagir | E | I |
| Recharger | R | U |
| Capacité 1 | A | P |
| Capacité 2 | F | J |
| Glissade | C | , |
| Grenade | G | H |
| Mêlée | V | N |
| Marqueur (ping) | X | ; |
| Émote | W | : |
| Chat | T | Y |
| Boutique | B | B |
| Carte / scores | Tab | $ |
| Micro (push-to-talk) | Verr. maj | ù |
| Arme 1 à 3 | 1 2 3 | ) 0 9 |
| Objet 4 et 5 | 4 5 | 8 7 |
| Marcher | Alt (gauche) | Alt Gr (droite) |

## 2. Mes touches de déplacement

Pour qui : quelqu'un qui a déjà ses touches de déplacement préférées.

- Cliquez un sens (Haut, Gauche, Bas, Droite), puis la touche voulue. Vous pouvez cliquer sur le clavier affiché ou appuyer sur votre vrai clavier. Le sens suivant est sélectionné tout seul.
- Si vous donnez à un sens une touche déjà prise par un autre sens, les deux échangent leurs touches.
- Préréglages :

| Préréglage | Haut | Gauche | Bas | Droite |
|---|---|---|---|---|
| OKLM | O | K | L | M |
| IJKL | I | J | K | L |
| Flèches | ↑ | ← | ↓ | → |
| Pavé 8 4 5 6 | 8 | 4 | 5 | 6 |

- Options :
  - **Placer les actions en miroir** (activé par défaut). Décochez pour un simple décalage : la disposition gauche est déplacée telle quelle, sans être inversée.
  - **Garder Espace sous le pouce** (activé par défaut).
- Les touches Windows et Verr. num ne sont jamais proposées : elles ouvrent le menu Démarrer ou changent l'état du pavé numérique.

## 3. Miroir complet

Pour qui : quelqu'un qui veut retourner tout le clavier, par exemple pour utiliser tous les raccourcis d'un logiciel avec la main droite.

- Chaque rangée de caractères est inversée autour de son centre :
  - Chiffres : 1 ↔ 0, 2 ↔ 9, 3 ↔ 8, 4 ↔ 7, 5 ↔ 6
  - Rangée du haut : A ↔ P, Z ↔ O, E ↔ I, R ↔ U, T ↔ Y
  - Rangée du milieu : S ↔ L, F ↔ J, G ↔ H (Q, D, K et M : voir ci-dessous)
  - Rangée du bas : W ↔ !, X ↔ :, C ↔ ;, V ↔ ,, B ↔ N
- **Le déplacement garde son sens** : un miroir strict enverrait Q (gauche) sur M et D (droite) sur K, donc inverserait la gauche et la droite. Q va donc sur **K** et D sur **M** : ZQSD devient **OKLM** (haut, gauche, bas, droite), comme dans la proposition automatique. En contrepartie, ces quatre touches ne sont pas de simples échanges : K envoie Q, M envoie D, Q envoie M et D envoie K. Le tableau les liste à part.
- Option : inverser aussi **Maj** et **Ctrl** gauche et droite.
- Chaque raccourci pensé pour la main gauche tombe sous **le même doigt** de la main droite.
- Pour écrire du texte, ce mode oblige à réapprendre la frappe. Limitez-le au jeu ou au logiciel visé avec la ligne `#HotIf` du script AutoHotkey.

## Retouche manuelle (modes 1 et 2)

- Cliquez une touche **bleue** (une action), puis une autre touche : l'action y est déplacée.
- Si la touche visée porte déjà une action, les deux actions s'échangent.
- Les touches de déplacement (orange) ne se déplacent pas ainsi : on les change dans le mode 2.
- **Annuler** revient en arrière, sur 60 étapes au maximum. **Réinitialiser** revient aux réglages par défaut, en gardant le mode et la disposition.
- Changer de mode ou de touches de déplacement efface les retouches manuelles. Le bouton Annuler permet de les récupérer.
- La touche Échap annule la sélection en cours.

## Remapper tout le clavier (modes 1 et 2)

Les 26 actions proposées ne sont qu'un exemple. **Toutes les touches** du clavier peuvent être remappées, y compris Échap et F1 à F12 :
- **cliquer une touche grise** (sans action) l'ajoute comme action : elle est placée automatiquement, et reste sélectionnée pour la déplacer d'un second clic ;
- ou, sous le tableau des actions, choisir une touche dans **« Remapper une autre touche »** puis **Ajouter** ;
- **« Tout le clavier »** ajoute d'un coup toutes les touches restantes : chaque touche du clavier trouve alors sa place, en miroir ou en décalage selon le mode ;
- une touche ajoutée se retire avec **✕**, ou toutes à la fois avec **« Retirer les touches ajoutées »**. Son nom est facultatif.

Les touches Windows et Verr. num. ne sont jamais remappées. Lors du placement automatique, Échap et F1 à F12 restent entre elles : une action venue de cette rangée y reste, les autres n'y vont jamais. Une retouche manuelle peut tout de même les mélanger. Impr. écran, Arrêt défil. et Pause ne font pas partie du modèle.

## Jeu en QWERTY sur un clavier AZERTY

Beaucoup de jeux sont pensés pour un clavier QWERTY : avancer avec **W**, aller à gauche avec **A**, etc.
- Les jeux qui lisent la **position** des touches (la plupart des jeux récents) n'ont besoin de rien : sur un clavier AZERTY, leur WASD devient ZQSD tout seul. Laissez l'option décochée.
- Les jeux qui lisent la **lettre** attendent la vraie lettre W, qui est en bas à gauche d'un clavier AZERTY. Pour eux, cochez **« Jeu en QWERTY »** (visible quand la disposition est AZERTY).

Avec l'option, le placement est calculé comme sur un clavier QWERTY : le tableau donne les touches du jeu en QWERTY (colonne « Touche du jeu (QWERTY) »), les nouvelles touches restent en AZERTY. Sinistra envoie ensuite au jeu la lettre QWERTY qu'il attend. Par exemple, en proposition automatique, la touche O envoie **W** et la touche K envoie **A**.

Seules les touches qui diffèrent entre les deux dispositions sont traduites : **A ↔ Q**, **Z ↔ W** et **M ↔ ;** (le M est à droite du L en AZERTY). Les chiffres et les autres lettres sont identiques. Le reste de la ponctuation n'est pas traduit.

Ces six touches sont traduites **partout**, même celles que le remappage ne déplace pas : la touche Z de votre clavier envoie W, la touche A envoie Q, etc., comme sur un vrai clavier QWERTY.

Si vous ne savez pas comment votre jeu lit les touches : essayez sans l'option ; si le personnage n'avance pas avec la touche O, cochez-la.

## Lire le clavier

| Couleur | Sens |
|---|---|
| Orange | Touche de déplacement |
| Bleu | Touche qui reçoit une action |
| Bleu clair | Touche échangée (mode miroir) |
| Hachures et contour gris | Ancienne touche, libérée |

Les arcs relient chaque ancienne touche à sa nouvelle place. Survolez une touche pour afficher son détail sous le clavier et mettre son arc en évidence.

## Liste des actions

Les 26 actions par défaut sont un exemple de jeu de tir. Dans le tableau, on peut :
- **renommer** une action : le nom est repris dans les commentaires des exports ;
- **désactiver** une action : elle n'est plus placée ni exportée. Les 4 actions de déplacement restent toujours actives.

Les réglages (mode, disposition, touches, noms, retouches) sont gardés dans le `localStorage` du navigateur.
