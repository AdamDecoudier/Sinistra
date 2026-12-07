# Phase 2 : moteur clavier complet

**But :** transformer le prototype validé en phase 0 en un vrai moteur réutilisable par l'application (phase 3). Le moteur s'appuie sur la bibliothèque `sinistra-core` de la phase 1 et change de profil selon le programme au premier plan.

Le code est dans deux dossiers :
- [`crates/sinistra-engine/`](../crates/sinistra-engine) : le moteur ;
- [`crates/sinistra-cli/`](../crates/sinistra-cli) : un petit outil en console pour le tester, en attendant l'interface.

## Ce que fait le moteur

| Fonction | Détail |
|---|---|
| Remappage | Hook clavier de bas niveau et `SendInput` en scancodes, la méthode validée en phase 0. Toutes les touches du modèle sont prises en charge, y compris les touches étendues (Ctrl droite, Alt Gr, flèches, pavé…). |
| Profils par programme | À chaque changement de fenêtre au premier plan, le moteur choisit le profil (voir ci-dessous) et l'applique immédiatement. |
| Pas de touche bloquée | Un relâchement est toujours envoyé pour la même touche que l'appui, même si le profil change ou si le remappage est coupé entre les deux. La répétition d'une touche maintenue garde aussi la touche de l'appui. |
| Raccourci d'urgence | **Ctrl+Alt+F12** coupe ou réactive le remappage. Il est détecté dans le hook lui-même, donc il marche même si l'application ne répond plus, et il lit les touches Ctrl et Alt **physiques** : il marche même si elles sont remappées. Les touches envoyées encore enfoncées sont relâchées. |
| Chien de garde | Windows retire silencieusement un hook trop lent. Toutes les 2 s, si une saisie a eu lieu sans que le hook soit appelé, il est réinstallé sans interruption. La souris déclenche aussi ces réinstallations préventives, qui sont sans effet visible. |
| Profils « UTF-8 avec BOM » | Désormais acceptés (corrigé dans `sinistra-core`). |
| Mesures | Frappes traitées, frappes remplacées, temps moyen et maximum dans le hook, réinstallations. |

### Choix du profil

Pour le programme au premier plan, par exemple `MonJeu.exe` :
1. le **premier** profil dont la liste `programmes` contient ce programme. La comparaison ignore les majuscules et le dossier ;
2. sinon, le **premier** profil sans liste `programmes`, c'est-à-dire un profil « partout » ;
3. sinon, **aucun** : les touches restent normales.

### Interface pour l'application (phase 3)

```rust
let (tx, rx) = std::sync::mpsc::channel();
let moteur = sinistra_engine::start(profils, tx)?;    // fil dédié, hook installé
moteur.send(Command::SetProfiles(nouveaux_profils));  // changement à chaud
moteur.send(Command::SetEnabled(false));              // couper
moteur.send(Command::SetJournal(true));               // événements Key pour chaque frappe
moteur.send(Command::SetExcluded(vec!["sinistra.exe".into()])); // jamais remappés
// rx reçoit : Event::Foreground { exe, profile }, Event::Enabled(bool), Event::Key { … }
let mesures = moteur.stop();                          // relâche tout, retire les hooks
```

## Vérifications automatiques

- **Logique** (remappage, choix du profil, lecture des options et des profils) : 13 nouveaux tests, en plus des 13 de `sinistra-core`, soit 26 au total. Ils sont lancés sous Linux et sous Windows.
- **Démarrage réel sur Windows**, sur la machine Windows de GitHub Actions : le moteur démarre, installe son hook, calcule le profil de la fenêtre au premier plan, change de profils à chaud, se coupe, se réactive et s'arrête.
- **Comparaison avec l'outil web** (phase 1) : toujours active.
- `cargo clippy` sans avertissement, pour Linux et pour Windows.

Ce qu'aucun test automatique ne peut vérifier : les vraies frappes au clavier. C'est l'objet des tests ci-dessous.

## Tester sur votre PC

### 1. Récupérer l'outil

1. Sur GitHub, ouvrez l'onglet **Actions**, puis le dernier passage réussi de **« Sinistra (Rust) »**, sur la branche de la pull request ou sur `main` une fois celle-ci fusionnée.
2. En bas de la page, dans **Artifacts**, téléchargez **sinistra-cli**, puis décompressez-le dans `C:\Sinistra`.
3. Ouvrez un terminal dans ce dossier : tapez `powershell` dans la barre d'adresse de l'Explorateur.

Comme en phase 0, Windows SmartScreen peut afficher un avertissement : cliquez sur « Informations complémentaires », puis « Exécuter quand même ».

### 2. Utilisation

```
.\sinistra-cli.exe                                  # proposition auto (OKLM…) partout
.\sinistra-cli.exe --journal                        # idem, avec chaque frappe affichée
.\sinistra-cli.exe --profil-pour notepad.exe p.json # p.json seulement dans le Bloc-notes
.\sinistra-cli.exe --profil a.json --profil b.json  # plusieurs profils, par ordre de priorité
.\sinistra-cli.exe --aide
```

Le terminal affiche chaque changement de programme au premier plan et le profil appliqué :
```
Premier plan : notepad.exe  ->  profil « p.json »
Premier plan : chrome.exe  ->  aucun profil, touches normales
```

### 3. Tests à faire

Notez ✅ marche, ⚠️ marche en partie ou ❌ ne marche pas.

| # | Test | Comment | Attendu | Résultat |
|---|---|---|---|---|
| 1 | Remappage partout | `.\sinistra-cli.exe`, puis taper `okml` dans le Bloc-notes | `zqds` | |
| 2 | Touche maintenue | Maintenir O 2 s | Une ligne de `z`, arrêt net au relâchement | |
| 3 | Raccourci d'urgence | Ctrl+Alt+F12, taper `o`, puis Ctrl+Alt+F12, taper `o` | « COUPÉ » puis `o` ; « RÉACTIVÉ » puis `z` | |
| 4 | Profil pour un programme | Exporter le JSON de l'outil web dans `p.json`, puis `.\sinistra-cli.exe --profil-pour notepad.exe p.json`. Taper `o` dans le Bloc-notes, puis dans la barre d'adresse du navigateur | Bloc-notes : `z`. Navigateur : `o`. Le terminal affiche les changements de premier plan. | |
| 5 | Changement en cours d'appui | Même lancement que le test 4. Dans le Bloc-notes, maintenir O, faire Alt+Tab vers le navigateur, relâcher O | Aucune touche ne reste bloquée (taper ensuite dans le navigateur : texte normal) | |
| 6 | Profil « UTF-8 avec BOM » | Enregistrer `p.json` avec l'encodage « UTF-8 avec BOM », puis relancer le test 4 | Le profil est chargé sans erreur | |
| 7 | Jeu sans anti-triche | `.\sinistra-cli.exe --profil-pour NomDuJeu.exe p.json` (nom de l'exécutable du jeu) | Le profil s'active dans le jeu seulement, et le déplacement fonctionne | |
| 8 | Jeu lancé en administrateur | Si possible : un jeu (ou le Bloc-notes) lancé en administrateur | Le remappage fonctionne | |
| 9 | Utilisation prolongée | Laisser tourner pendant une session de jeu ou de travail (30 min ou plus) | Le remappage marche toujours à la fin | |
| 10 | Mesures | Ctrl+C à la fin | Noter le temps moyen, le maximum et le nombre de réinstallations | moyenne : … µs, max : … µs, réinstallations : … |

Pour connaître le nom de l'exécutable d'un jeu : lancez l'outil, mettez le jeu au premier plan, puis lisez la ligne « Premier plan : … » dans le terminal.

## Limites connues

Ces points sont prévus pour la phase 3 ou ensuite :
- pas d'interface : la configuration se fait en ligne de commande (l'application de la [phase 3](phase-3.md) règle ce point) ;
- les profils ne sont pas encore enregistrés dans un dossier de l'application (idem) ;
- la détection des programmes lancés en administrateur n'est pas faite. D'après la phase 0, elle n'est pas nécessaire ; le test 8 permettra de le confirmer avec un jeu.
