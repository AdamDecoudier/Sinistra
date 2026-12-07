# Sinistra

**Français** · [English](README.en.md)

Remappage du clavier pour gauchers, **pour Windows**. Projet bénévole, gratuit et open source.

Le cas visé : la **souris dans la main gauche**, la **main droite sur le clavier**. Les jeux et logiciels placent leurs touches pour la main gauche (ZQSD / WASD et leurs voisines). Sinistra déplace ces touches sous la main droite : ZQSD devient par exemple **OKLM**, et les actions voisines suivent en miroir.

## Deux façons de l'utiliser

| | Application Windows (conseillée) | Outil web |
|---|---|---|
| Ce que c'est | Une application qui applique le remappage elle-même, près de l'horloge | Une page qui calcule le remappage et génère un script AutoHotkey v2 |
| Installation | Installeur, sans droits administrateur | Aucune : une seule page HTML |
| Profils par programme | Oui : un profil par jeu, appliqué automatiquement | Non |
| Accès | [Télécharger](https://github.com/AdamDecoudier/Sinistra/releases/latest) · [guide d'installation](docs/installation.md) | [Démo en ligne](https://claude.ai/artifact/51NZBsUJyzucb4sRXMXxai) ou [`web/index.html`](web/index.html) à ouvrir dans un navigateur |

> **État du projet :** l'application est en phase de test avant la version 1.0. Tant que la première version n'est pas publiée, l'installeur de test se récupère dans l'onglet **Actions** de GitHub (workflow « Application Windows », artifact `sinistra-installeur`), voir [docs/phase-3.md](docs/phase-3.md).

## Les trois modes

| Mode | Ce que vous choisissez | Ce que Sinistra fait |
|---|---|---|
| **Proposition automatique** | Rien | ZQSD devient **OKLM** (O K L ; en QWERTY). Les autres actions sont placées en miroir autour. |
| **Mes touches de déplacement** | Les 4 touches Haut, Gauche, Bas, Droite | Les actions sont placées autour de vos touches, en miroir ou en simple décalage. |
| **Miroir complet** | Inverser Maj et Ctrl (option) | Chaque rangée du clavier est inversée autour de son centre (A ↔ P, F ↔ J, 1 ↔ 0…), sans inverser la gauche et la droite du déplacement (ZQSD devient OKLM). |

Ensuite, cliquez une touche puis une autre pour déplacer une action à la main. Toutes les touches du clavier peuvent être remappées, y compris Échap et F1 à F12 (bouton « Tout le clavier »). Pour un jeu en QWERTY qui lit les lettres (W pour avancer) avec un clavier AZERTY, cochez « Jeu en QWERTY ». Le détail est dans [docs/modes.md](docs/modes.md).

## Démarrage rapide

**Application Windows**
1. Téléchargez et lancez l'installeur. Si Windows affiche « Windows a protégé votre ordinateur », cliquez « Informations complémentaires », puis « Exécuter quand même » (voir [docs/installation.md](docs/installation.md)).
2. Choisissez la disposition (AZERTY ou QWERTY) et un mode.
3. Dans **Mes profils**, nommez le profil, ajoutez le programme du jeu (choisissez-le dans « Programmes récents » après être passé par le jeu), puis **Enregistrer le profil**. C'est actif tout de suite.
4. **Ctrl+Alt+F12** coupe ou réactive le remappage à tout moment.

**Outil web**
1. Ouvrez la démo ou `web/index.html` dans un navigateur.
2. Choisissez la disposition et un mode, renommez les actions selon votre jeu.
3. Dans « Exporter », choisissez « AutoHotkey v2 », cliquez « Copier », puis suivez [docs/export.md](docs/export.md).

> Avec un jeu compétitif, le plus sûr est de réassigner les touches dans les options du jeu, en vous servant du clavier affiché comme référence : certains anti-triche refusent les touches envoyées par un logiciel.

## Confidentialité

L'application n'enregistre aucune frappe et n'en envoie aucune. Sa seule connexion à Internet est la vérification des mises à jour au lancement (désactivable), qui lit le numéro de la dernière version sur GitHub. Les profils restent sur l'ordinateur. L'outil web n'envoie rien non plus ; ouvert dans un navigateur, il charge seulement ses polices depuis Google Fonts.

## Documentation

La documentation est en français.

Pour les utilisateurs :
- [docs/installation.md](docs/installation.md) : installer, utiliser, mettre à jour et désinstaller l'application.
- [docs/modes.md](docs/modes.md) : les trois modes, les préréglages, les options et la retouche manuelle.
- [docs/export.md](docs/export.md) : les formats AutoHotkey v2 et JSON (le JSON est aussi le format des profils de l'application).

Pour le développement :
- [docs/plan-application.md](docs/plan-application.md) : le plan de l'application Windows (Tauri), les choix techniques et les risques.
- [docs/algorithme.md](docs/algorithme.md) : comment les touches sont placées.
- [docs/architecture.md](docs/architecture.md) : l'organisation du code de `web/index.html`.
- [docs/phase-0.md](docs/phase-0.md) à [docs/phase-4.md](docs/phase-4.md) : le prototype, la bibliothèque `sinistra-core`, le moteur `sinistra-engine`, l'application, la publication des versions. Chaque page contient les tests à faire sur PC.

Organisation du dépôt : `web/` (outil web et interface de l'application), `crates/` (bibliothèque, moteur clavier, outil console), `app/` (application Tauri), `prototype/` (phase 0).

## Licence

MIT, voir [LICENSE](LICENSE).
