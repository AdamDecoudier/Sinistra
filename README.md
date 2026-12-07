# Sinistra

Outil de remappage de clavier pour gauchers, **pour Windows**. Projet bénévole et gratuit.

Le cas visé : la **souris dans la main gauche**, la **main droite sur le clavier**. Les jeux et logiciels placent leurs touches pour la main gauche (ZQSD / WASD et leurs voisines). Sinistra propose un nouveau placement de ces touches sous la main droite et génère le script AutoHotkey qui l'applique.

- Démo en ligne : https://claude.ai/artifact/51NZBsUJyzucb4sRXMXxai
- Code de l'outil : [`web/index.html`](web/index.html). C'est une seule page HTML, sans dépendance ni compilation. Ouvrez-la dans un navigateur.
- **Application Windows** : elle applique le remappage elle-même, sans AutoHotkey, avec des profils par programme. Téléchargement : https://github.com/AdamDecoudier/Sinistra/releases/latest (guide : [docs/installation.md](docs/installation.md)). Plan : [docs/plan-application.md](docs/plan-application.md).

## Les trois modes

| Mode | Ce que vous choisissez | Ce que l'outil fait |
|---|---|---|
| **Proposition automatique** | Rien | ZQSD devient **OKLM**. Les autres actions sont placées en miroir autour. |
| **Mes touches de déplacement** | Les 4 touches Haut, Gauche, Bas, Droite | Les actions sont placées autour de vos touches, en miroir ou en simple décalage. |
| **Miroir complet** | Inverser Maj et Ctrl (option) | Chaque rangée du clavier est inversée autour de son centre (A ↔ P, Q ↔ M, 1 ↔ 0…). |

Le détail est dans [docs/modes.md](docs/modes.md).

## Documentation

- [docs/modes.md](docs/modes.md) : les trois modes, les préréglages, les options et la retouche manuelle.
- [docs/algorithme.md](docs/algorithme.md) : comment les touches sont placées (modèle du clavier, calcul du miroir, ordre de placement).
- [docs/export.md](docs/export.md) : les formats AutoHotkey v2 et JSON, et comment utiliser le script.
- [docs/architecture.md](docs/architecture.md) : l'organisation du code de `web/index.html` et les pistes d'évolution.
- [docs/plan-application.md](docs/plan-application.md) : le plan de l'application Windows (Tauri).
- [docs/phase-0.md](docs/phase-0.md) : le prototype du moteur clavier (`prototype/`), comment le récupérer et les tests à faire.
- [docs/phase-1.md](docs/phase-1.md) : la bibliothèque `sinistra-core` (calcul du remappage en Rust, format des profils).
- [docs/phase-2.md](docs/phase-2.md) : le moteur clavier complet `sinistra-engine` et l'outil de test `sinistra-cli`.
- [docs/phase-3.md](docs/phase-3.md) : l'application Windows (`app/`), son installation et les tests à faire.
- [docs/phase-4.md](docs/phase-4.md) : la publication des versions, la vérification des mises à jour et la signature gratuite.
- [docs/installation.md](docs/installation.md) : le guide d'installation pour les utilisateurs.

## Démarrage rapide

1. Ouvrez `web/index.html` dans un navigateur.
2. Choisissez la disposition (AZERTY ou QWERTY) et un mode.
3. Renommez les actions selon votre jeu et décochez celles qui ne servent pas.
4. Si besoin, cliquez une touche bleue puis une autre pour déplacer une action.
5. Dans « Exporter », choisissez « AutoHotkey v2 », cliquez « Copier », puis suivez [docs/export.md](docs/export.md).

> Le plus sûr est de réassigner les touches dans les options du jeu, en vous servant du tableau comme référence. Certains anti-triche de jeux compétitifs n'acceptent pas les outils de remappage comme AutoHotkey.

## Confidentialité

L'application n'enregistre aucune frappe et n'en envoie aucune. Sa seule connexion à Internet est la vérification des mises à jour au lancement (désactivable), qui lit le numéro de la dernière version sur GitHub. Les profils restent sur l'ordinateur. L'outil web fonctionne aussi hors ligne ; ouvert dans un navigateur, il charge seulement ses polices depuis Google Fonts.

## Licence

MIT, voir [LICENSE](LICENSE).
