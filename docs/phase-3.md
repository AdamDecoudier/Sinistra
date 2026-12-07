# Phase 3 : l'application Windows

**But :** une vraie application Windows, utilisable sans Claude, sans AutoHotkey et sans terminal. Elle reprend l'interface de l'outil web, enregistre des profils, applique le remappage elle-même avec le moteur de la phase 2 et reste active près de l'horloge.

Le code est dans [`app/src-tauri/`](../app/src-tauri). L'interface est la même page que l'outil web, [`web/index.html`](../web/index.html) : dans l'application, elle affiche en plus la barre d'état et la section « Mes profils ». Dans un navigateur, ces deux parties restent cachées et l'outil web fonctionne comme avant.

## Ce que fait l'application

| Fonction | Détail |
|---|---|
| Interface | Les trois modes, la retouche manuelle et l'export de l'outil web, sans connexion Internet (aucune police ni ressource en ligne n'est chargée). |
| Profils | « Enregistrer le profil » garde le réglage affiché, avec un nom et une liste de programmes (`MonJeu.exe`). Les profils se rouvrent, se modifient et se suppriment (suppression en deux clics, pour éviter les erreurs). |
| Choix du profil | Comme en phase 2 : le premier profil qui cite le programme au premier plan, sinon le premier profil sans programme, sinon aucun. L'ordre est celui de création. |
| Programmes récents | L'application liste les 12 derniers programmes utilisés (sans Sinistra ni les programmes de Windows comme la barre des tâches), avec un bouton « + » pour mettre chacun dans le profil : plus besoin de chercher le nom de l'exécutable. |
| Barre d'état | Remappage actif ou coupé, ou « Aucun profil enregistré » tant qu'il n'y a pas de profil. Indique le profil appliqué dans le dernier programme utilisé (« Dans notepad.exe : profil « Jeu » »), ou une erreur. |
| Icône près de l'horloge | Clic gauche : ouvrir la fenêtre. Clic droit : couper ou réactiver le remappage, ouvrir, quitter. Fermer la fenêtre ne quitte pas l'application. |
| Raccourci d'urgence | **Ctrl+Alt+F12**, comme en phase 2. La barre d'état et le menu de l'icône suivent. |
| Fenêtre Sinistra | Jamais remappée : vous y tapez toujours normalement, même si un profil s'applique « partout ». |
| Démarrage avec Windows | Case à cocher. Au démarrage de Windows, l'application se lance cachée, près de l'horloge. |
| Une seule instance | Relancer Sinistra ré-affiche la fenêtre déjà ouverte. |

Au premier lancement, aucun profil n'existe : **rien n'est remappé** tant que vous n'avez pas enregistré un profil.

Les profils sont des fichiers JSON, au même format que l'export JSON de l'outil web (voir [export.md](export.md)), dans :
```
%APPDATA%\io.github.adamdecoudier.sinistra\profils
```
Le chemin exact est affiché sous la liste des profils.

## Vérifications automatiques

Le workflow GitHub Actions **« Application Windows »** ([`app.yml`](../.github/workflows/app.yml)), sur une machine Windows :
- mise en forme et analyse du code (`cargo fmt`, `cargo clippy` sans avertissement) ;
- tests : enregistrement, lecture et suppression des profils, refus des identifiants dangereux (`../`), nettoyage des noms de programmes ;
- construction de l'installeur.

Le workflow **« Sinistra (Rust) »** de la phase 2 vérifie toujours le moteur, dont le nouveau réglage « programmes jamais remappés », et l'égalité avec l'outil web.

## Tester sur votre PC

### 1. Installer

1. Sur GitHub, ouvrez l'onglet **Actions**, puis le dernier passage réussi de **« Application Windows »**, sur la branche de la pull request ou sur `main` une fois celle-ci fusionnée.
2. En bas de la page, dans **Artifacts**, téléchargez **sinistra-installeur**, puis décompressez-le.
3. Lancez `Sinistra_…_x64-setup.exe` (le numéro dépend de la version). L'installation se fait pour votre compte seulement, sans droits administrateur.

L'installeur n'est pas signé (une signature coûte de l'argent chaque année, hors budget). Windows SmartScreen affiche donc un avertissement : cliquez sur « Informations complémentaires », puis « Exécuter quand même ».

Pour désinstaller : Paramètres Windows, « Applications installées », Sinistra. Si vos profils restent dans le dossier indiqué plus haut, supprimez-le si vous n'en voulez plus.

### 2. Tests à faire

Fermez d'abord `sinistra-cli` s'il tourne encore (deux remappages en même temps se mélangeraient). Notez ✅ marche, ⚠️ marche en partie ou ❌ ne marche pas.

| # | Test | Comment | Attendu | Résultat |
|---|---|---|---|---|
| 1 | Installation | Lancer l'installeur | Sinistra s'installe et s'ouvre ; la barre d'état indique « Aucun profil enregistré : aucune touche n'est remappée » (point orange) | |
| 2 | Rien par défaut | Taper `okml` dans le Bloc-notes | `okml` : aucun profil, touches normales | |
| 3 | Profil partout | Proposition automatique, nom « Test », programmes vides, « Enregistrer le profil ». Taper `okml` dans le Bloc-notes | `zqds` | |
| 4 | Fenêtre Sinistra | Taper dans le champ « Nom du profil » | Texte normal, jamais remappé | |
| 5 | Profil pour un programme | Rouvrir « Test », cliquer dans le Bloc-notes puis revenir dans Sinistra : dans « Programmes récents », cliquer « + notepad.exe », puis « Enregistrer le profil ». Taper `o` dans le Bloc-notes puis dans le navigateur | Bloc-notes : `z`. Navigateur : `o`. La barre d'état suit le programme au premier plan | |
| 6 | Raccourci d'urgence | Ctrl+Alt+F12 dans le Bloc-notes, taper `o`, puis encore Ctrl+Alt+F12, taper `o` | `o` puis `z` ; la barre d'état indique « Remappage coupé » puis « Remappage actif », le menu de l'icône suit | |
| 7 | Icône près de l'horloge | Fermer la fenêtre, taper `o` dans le Bloc-notes. Clic droit sur l'icône : « Couper le remappage », puis « Ouvrir Sinistra » | `z` fenêtre fermée ; `o` après la coupure ; la fenêtre se rouvre | |
| 8 | Une seule instance | Relancer Sinistra depuis le menu Démarrer alors qu'il tourne | La fenêtre existante s'affiche, pas de seconde icône | |
| 9 | Démarrage avec Windows | Cocher « Démarrer avec Windows », redémarrer le PC | Sinistra démarre caché près de l'horloge, le profil s'applique | |
| 10 | Supprimer un profil | Supprimer « Test » (deux clics) | Le Bloc-notes reçoit de nouveau `o` | |
| 11 | Jeu | Un profil avec le nom de l'exécutable du jeu | Le profil s'active dans le jeu seulement, le déplacement fonctionne | |
| 12 | Quitter | Clic droit sur l'icône, « Quitter Sinistra » | L'icône disparaît, les touches sont normales | |
| 13 | Programmes récents | Ouvrir le jeu, passer par la barre des tâches pour revenir dans Sinistra | Le jeu apparaît dans « Programmes récents », sans `explorer.exe` ; « + MonJeu.exe » l'ajoute au champ Programmes | |
| 14 | Tout le clavier | Proposition automatique, « Tout le clavier », enregistrer le profil (programmes vides). Taper quelques touches dans le Bloc-notes, dont F5 et Échap | Chaque touche envoie celle indiquée dans le tableau | |
| 15 | Raccourci avec Ctrl remappé | Avec le profil du test 14 (Ctrl et Alt gauches remappées), Ctrl+Alt+F12 | Le remappage se coupe quand même | |
| 16 | Jeu en QWERTY | Clavier AZERTY, proposition automatique, cocher « Jeu en QWERTY », enregistrer un profil (programmes vides). Taper `okml` puis `zaqw` dans le Bloc-notes | `wasd` puis `wqaz` (sans l'option : `zqsd` puis `zaqw`) | |
| 17 | Miroir et déplacement | Miroir complet, enregistrer un profil (programmes vides). Taper `okml` dans le Bloc-notes | `zqsd` : K va à gauche (Q), M à droite (D) | |

## Limites connues

- L'installeur n'est pas signé : avertissement SmartScreen (voir plus haut).
- Pas encore de mise à jour automatique ni de page de téléchargement : l'installeur se récupère dans GitHub Actions. Une publication dans les « Releases » GitHub viendra avec la phase suivante.
- Les profils s'appliquent dans l'ordre de création ; il n'est pas encore possible de les réordonner.
- Le comportement avec les anti-triche n'est pas testé (voir [phase-0.md](phase-0.md)).
