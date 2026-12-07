# Plan : application Windows Sinistra

## Objectif

Une application Windows installable. Elle propose le remappage comme l'outil web, puis **l'applique elle-même**, sans AutoHotkey et sans copier-coller.

## Cadre du projet

| Contrainte | Décision |
|---|---|
| Système | **Windows 10 et 11, 64 bits, uniquement.** Pas de version Linux ni macOS. |
| Technologie | **Tauri 2** : interface web, moteur en Rust. |
| Budget | **0 €.** Projet bénévole : uniquement des outils et services gratuits. |
| Jeux visés | **Aucun en particulier.** L'application doit marcher de façon générale. Les tests se font sur des catégories de logiciels (voir la phase 0). |
| Licence | MIT, code ouvert sur GitHub. |

## Outils, tous gratuits

| Besoin | Outil | Coût |
|---|---|---|
| Langage et compilation | Rust (`rustup`), outils de compilation Visual Studio (édition Community) | 0 € |
| Application | Tauri 2, crate `windows` (accès officiel aux fonctions de Windows) | 0 € |
| Installeur | Installeur NSIS (`.exe`) généré par Tauri | 0 € |
| Compilation automatique | GitHub Actions, machine `windows-latest` (gratuit pour un dépôt public) | 0 € |
| Distribution | GitHub Releases | 0 € |
| Mises à jour | L'application signale les nouvelles versions publiées sur GitHub et ouvre la page de téléchargement (désactivable). Pas de clé secrète à conserver ; le module de mise à jour de Tauri reste possible plus tard (voir [phase-4.md](phase-4.md)). | 0 € |
| Signature de code | **Aucun certificat payant.** En option : demande à SignPath Foundation, qui signe gratuitement certains projets open source (acceptation non garantie). | 0 € |

## Architecture

```
sinistra/
├─ web/                     # outil web actuel, conservé (aperçu en ligne, export AutoHotkey)
├─ prototype/               # phase 0 : prototype console du moteur (voir phase-0.md)
├─ crates/
│  ├─ sinistra-core/        # modèle du clavier, algorithme, profils, sans accès au système
│  ├─ sinistra-engine/      # moteur clavier Windows
│  └─ sinistra-cli/         # outil console pour tester le moteur (phase 2)
└─ app/                     # application Tauri
   └─ src-tauri/            # Rust : commandes, icône de notification, profils, démarrage auto
                            # (l'interface est web/index.html, partagée avec l'outil web)
```

### Moteur clavier (`sinistra-engine`)

1. **Intercepter** chaque frappe avec un hook clavier de bas niveau (`SetWindowsHookExW(WH_KEYBOARD_LL)`), sur un fil d'exécution dédié qui fait tourner sa propre boucle de messages.
2. **Remplacer** : si le scancode de la touche est remappé, bloquer la frappe d'origine et envoyer la touche voulue avec `SendInput`, en scancode (`KEYEVENTF_SCANCODE`). Ajouter `KEYEVENTF_EXTENDEDKEY` pour les touches étendues : Ctrl droite, Alt Gr, flèches, Entrée du pavé, etc.
3. **Ne pas se rattraper soi-même** : chaque frappe envoyée porte une marque dans `dwExtraInfo`. Le hook laisse passer toute frappe qui porte cette marque.
4. **Appui et relâchement par paire** : le relâchement d'une touche est toujours envoyé pour la même touche que l'appui, même si le profil change entre les deux. Sinon une touche reste « enfoncée ».
5. **Tout relâcher** à l'arrêt et à l'appui sur le raccourci d'urgence. Au changement de profil, une touche déjà enfoncée garde la touche envoyée (y compris pour la répétition) jusqu'à son relâchement : rien n'est relâché à la place de l'utilisateur, et rien ne reste bloqué.
6. **Rapidité** : le traitement dans le hook reste immédiat, avec une simple recherche dans une table. Windows retire silencieusement un hook qui répond trop lentement (délai `LowLevelHooksTimeout`). Le moteur a donc un chien de garde : toutes les 2 secondes, si une saisie (clavier ou souris) a eu lieu plus de 0,5 s après le dernier appel du hook, il le réinstalle. Le nouveau hook est posé avant le retrait de l'ancien, sans interruption. Comme Windows ne permet pas de distinguer une saisie au clavier d'une saisie à la souris, ces réinstallations préventives arrivent aussi quand seule la souris bouge : elles sont sans effet visible.
7. **Raccourci d'urgence** (par défaut Ctrl+Alt+F12) : détecté directement dans le hook. Il coupe tout remappage, même si l'interface ne répond plus.

### Application (`app/`)

- **Profils** : un profil = une liste de remappages au format JSON de l'outil web (voir [export.md](export.md)), plus un numéro de version et une liste facultative de programmes `.exe`.
- **Activation par jeu** : quand la fenêtre au premier plan change (`SetWinEventHook(EVENT_SYSTEM_FOREGROUND)`), l'application retrouve le nom du programme (`QueryFullProcessImageNameW`) et active le profil associé, ou aucun.
- **Icône près de l'horloge** : activer ou désactiver, changer de profil, ouvrir la fenêtre, quitter.
- **Démarrage avec Windows** : option désactivée par défaut.
- **Mode administrateur** : d'après la documentation de Microsoft, un programme normal ne peut pas envoyer de touches à un programme lancé en administrateur (protection UIPI). Le test 10 de la phase 0 montre pourtant que le remappage fonctionne avec le Bloc-notes lancé en administrateur sur Windows 11 (voir [phase-0.md](phase-0.md)). La détection et l'option « relancer en administrateur » ne seront donc ajoutées que si un cas réel le demande, par exemple un jeu lancé en administrateur où le remappage ne passe pas. Le cas échéant, le démarrage avec Windows en administrateur passera par le Planificateur de tâches.
- **Confidentialité** : aucune frappe n'est enregistrée, aucune connexion réseau à part la vérification des mises à jour (désactivable). Ces points sont écrits dans le README.

## Étapes

Chaque étape fait l'objet d'au moins une pull request vers `main`.

| Phase | Contenu | Livrable | Durée estimée* |
|---|---|---|---|
| **0. Prototype du moteur** | Petit programme Rust en console : hook et `SendInput`, remappage O → Z, raccourci d'urgence, mesure du délai ajouté. Tests sur la grille ci-dessous. | Preuve que la méthode marche, résultats des tests dans [phase-0.md](phase-0.md) | 1 semaine |
| **1. Bibliothèque commune** | Traduire en Rust le modèle du clavier et l'algorithme de `compute()` ([algorithme.md](algorithme.md)). Format de profil versionné. Tests qui comparent le résultat Rust à celui de l'outil web pour tous les modes et préréglages. | `sinistra-core` testé, voir [phase-1.md](phase-1.md) | 1 à 2 semaines |
| **2. Moteur complet** | Toutes les touches du modèle, y compris les étendues. Répétition des touches maintenues, appuis et relâchements par paire, tout relâcher, réinstallation du hook, changement de profil selon la fenêtre active, lecture des profils « UTF-8 avec BOM ». Nouveau test avec un jeu lancé en administrateur. | `sinistra-engine`, voir [phase-2.md](phase-2.md) | 2 semaines |
| **3. Application v0.1** | Interface Tauri reprise de l'outil web, profils, icône, démarrage avec Windows, installeur NSIS. | Première version installable, voir [phase-3.md](phase-3.md) | 2 à 3 semaines |
| **4. Publication v1.0** | Compilation automatique sur GitHub Actions, publication sur GitHub Releases avec empreinte SHA-256, signalement des mises à jour, guide d'installation (avec l'avertissement SmartScreen), demande à SignPath Foundation (facultatif). | Version 1.0 publique, voir [phase-4.md](phase-4.md) | 1 semaine |

**Avancement :** phase 0 validée sur Windows 11 (voir [phase-0.md](phase-0.md)), phase 1 livrée, phase 2 livrée et à tester sur PC (voir [phase-2.md](phase-2.md)), phase 3 livrée et à tester sur PC (voir [phase-3.md](phase-3.md)), phase 4 livrée : la version 1.0 sera publiée après les tests sur PC (voir [phase-4.md](phase-4.md)).

*Estimations pour une personne bénévole à temps partiel, avec l'aide de Claude pour le code.

### Grille de tests (aucun jeu imposé)

Chaque version est testée sur ces catégories :

| Catégorie | Exemple | Ce qu'on vérifie |
|---|---|---|
| Application classique | Bloc-notes | Le remappage marche, pas de doublon, pas de touche bloquée |
| Page web de test clavier | N'importe quel testeur de clavier en ligne | Le bon code de touche arrive, en appui comme en relâchement |
| Jeu ou moteur qui lit le clavier en « raw input » ou DirectInput | Un jeu gratuit sans anti-triche | Le remappage arrive dans le jeu |
| Programme lancé en administrateur | Bloc-notes, puis un jeu, lancés en administrateur | Le remappage fonctionne (déjà vérifié avec le Bloc-notes en phase 0) |
| Jeu avec anti-triche | Si disponible | Noter le résultat : marche, ignoré ou bloqué. Rien d'autre à faire. |

## Risques et parades

| Risque | Parade |
|---|---|
| **Pas de signature de code (budget 0 €)** : Windows SmartScreen affiche « Windows a protégé votre ordinateur » au premier lancement | Guide d'installation ([installation.md](installation.md)) : « Informations complémentaires » → « Exécuter quand même ». Code ouvert et compilé publiquement par GitHub Actions. Empreinte SHA-256 publiée. Demande gratuite à SignPath Foundation. |
| **Faux positif antivirus** : un programme qui intercepte le clavier ressemble à un enregistreur de frappe | Aucun enregistrement ni envoi réseau des frappes. Envoi gratuit du fichier à Microsoft pour analyse (portail Microsoft Security Intelligence) si Defender le signale. |
| **Anti-triche** : certains jeux ignorent ou bloquent les touches envoyées par un logiciel | Pas de pilote système (plus souvent banni). Le tableau « avant / après » reste disponible comme fiche pour réassigner les touches dans les options du jeu. Les résultats connus sont listés dans la doc. |
| **Touche bloquée** | Appui et relâchement par paire, tout relâcher, raccourci d'urgence (voir le moteur). |
| **Hook retiré par Windows** après une réponse trop lente | Traitement immédiat dans le hook, vérification régulière et réinstallation automatique. |
| **Jeu en administrateur** (UIPI) | Non observé en phase 0 avec le Bloc-notes. À retester avec un jeu ; détection et option « relancer en administrateur » seulement si nécessaire. |

## Ce qui reste de l'outil web

L'outil web (`web/index.html`) est conservé. Il sert d'aperçu sans installation et de solution de repli avec l'export AutoHotkey v2. L'export JSON correspond au format des profils de l'application.

## Limites de l'environnement de développement

Le code est écrit dans un environnement Linux. On peut y vérifier que le code Rust se compile pour Windows (`cargo check --target x86_64-pc-windows-msvc`), mais pas lancer l'application. Les compilations et tests automatiques se font sur la machine Windows de GitHub Actions. Les tests réels au clavier se font sur un PC Windows.
