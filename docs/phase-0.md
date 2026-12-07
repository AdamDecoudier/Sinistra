# Phase 0 : prototype du moteur clavier

**But :** vérifier sur un vrai PC Windows que la méthode prévue dans le [plan](plan-application.md) fonctionne, c'est-à-dire un hook clavier de bas niveau et `SendInput` en scancodes, et mesurer le délai qu'elle ajoute. Il n'y a pas encore d'interface : c'est un petit programme en console.

Le code est dans [`prototype/`](../prototype) :
- `src/lib.rs` : la logique, testable sans Windows (table des touches, lecture des options et des profils, moteur appui/relâchement) ;
- `src/win.rs` : la partie Windows (hook, envoi des touches, raccourci d'urgence, mesures) ;
- `src/main.rs` : le point d'entrée et l'aide.

## Ce que fait le prototype

- **Par défaut**, il remappe **O K L M → Z Q S D**, c'est-à-dire OKLM pour se déplacer, en AZERTY.
- Il peut charger un **profil exporté en JSON par l'outil web** (`--profil`), ou des remappages donnés à la main (`--map`).
- **Ctrl+Alt+F12** coupe ou réactive le remappage, et relâche aussitôt toute touche envoyée encore enfoncée.
- **Ctrl+C** quitte proprement et affiche les **mesures** : nombre de frappes traitées, temps moyen et maximum passé à traiter une frappe.
- `--journal` affiche chaque frappe traitée, pour vérifier ce qui se passe.
- Le relâchement d'une touche est toujours envoyé pour la même touche que son appui, même si on coupe le remappage entre les deux. Aucune touche ne doit rester « enfoncée ».

## Récupérer le programme

### Option 1 : sans rien installer (recommandé)

GitHub compile le programme automatiquement sur une machine Windows à chaque modification du dossier `prototype/`.

1. Sur GitHub, ouvrez l'onglet **Actions** du dépôt, puis le dernier passage réussi de **« Prototype (phase 0) »**.
2. En bas de la page, dans **Artifacts**, téléchargez **sinistra-proto**. Il faut être connecté à GitHub.
3. Décompressez le zip : vous obtenez `sinistra-proto.exe`.

Le programme n'est pas signé (budget 0 €). Windows SmartScreen peut afficher « Windows a protégé votre ordinateur ». Cliquez alors sur « Informations complémentaires », puis « Exécuter quand même ».

### Option 2 : compiler soi-même

1. Installez Rust (https://rustup.rs) et, quand il le demande, les outils de compilation C++ de Visual Studio (gratuits).
2. Dans le dossier `prototype` :
   ```
   cargo build --release
   ```
3. Le programme se trouve dans `prototype\target\release\sinistra-proto.exe`.

## Utilisation

Ouvrez un terminal (PowerShell ou Invite de commandes) dans le dossier du programme :

```
.\sinistra-proto.exe                       # O K L M -> Z Q S D
.\sinistra-proto.exe --journal             # idem, en affichant chaque frappe
.\sinistra-proto.exe --profil profil.json  # profil exporté par l'outil web (bouton JSON)
.\sinistra-proto.exe --map KeyO=KeyW --map SC11D=SC01D
.\sinistra-proto.exe --aide
```

Avec `--map A=B`, appuyer sur A envoie B. Les touches s'écrivent avec leur code (`KeyO`, `ShiftRight`, `ArrowUp`…) ou leur scancode (`SC018`, `SC11D`…), comme dans l'export AutoHotkey.

Le remappage s'applique **à tout Windows** tant que le programme tourne. Pour arrêter : **Ctrl+C** dans le terminal, ou fermer la fenêtre.

## Tests à faire

Pour chaque ligne, lancez `.\sinistra-proto.exe --journal`, faites le test, puis notez le résultat : ✅ marche, ⚠️ marche en partie, ❌ ne marche pas.

| # | Test | Comment | Attendu | Résultat |
|---|---|---|---|---|
| 1 | Bloc-notes | Taper « okml » | Le texte affiché est « zqds » | |
| 2 | Touche maintenue | Maintenir O deux secondes | Une ligne de « z » (répétition), puis plus rien au relâchement | |
| 3 | Touches non remappées | Taper « azerty » | Le texte est inchangé | |
| 4 | Raccourci d'urgence | Maintenir O, appuyer sur Ctrl+Alt+F12, relâcher O, taper « o » | Les « z » s'arrêtent, aucune touche ne reste bloquée, « o » donne « o » | |
| 5 | Réactivation | Ctrl+Alt+F12 à nouveau, taper « o » | « z » | |
| 6 | Testeur de clavier en ligne | Ouvrir un site de test clavier dans le navigateur, appuyer sur O | Il voit la touche Z, à l'appui comme au relâchement | |
| 7 | Touches étendues | `--map SC11D=SC01D` (Ctrl droite → Ctrl gauche), puis Ctrl droite + C dans le Bloc-notes | La copie fonctionne, le journal montre ControlRight → ControlLeft | |
| 8 | Profil de l'outil web | Exporter en JSON depuis l'outil web, l'enregistrer dans `profil.json`, lancer avec `--profil profil.json` | Toutes les touches du profil sont listées au démarrage et fonctionnent | |
| 9 | Jeu sans anti-triche | Un jeu gratuit quelconque, se déplacer avec OKLM | Le personnage avance, recule et se déplace sur les côtés | |
| 10 | Programme en administrateur | Bloc-notes lancé en administrateur, prototype lancé normalement, taper « o » | Probablement ❌ (protection UIPI de Windows). Recommencer en lançant aussi le prototype en administrateur : ✅ attendu | |
| 11 | Jeu avec anti-triche | Si vous en avez un | Simplement noter ce qui se passe | |
| 12 | Délai | Après les tests, Ctrl+C | Noter la moyenne et le maximum affichés | moyenne : … µs, max : … µs |

Pour les tests 9 et 11, notez aussi le nom du jeu dans le résultat.

## Critères de réussite

La phase 0 est validée si :
- les tests 1 à 8 sont ✅ ;
- le test 9 est ✅ ;
- le test 10 confirme que le mode administrateur règle le problème ;
- le délai moyen reste **sous 1 ms**. Une frappe de clavier USB arrive au mieux toutes les 1 ms (8 ms sur beaucoup de claviers), donc un délai plus petit n'est pas perceptible.

Les résultats seront reportés dans ce fichier, et ils décident des choix de la phase 2 (moteur complet).

## Limites connues du prototype

Ces points sont prévus pour la phase 2 :
- pas de réinstallation automatique du hook si Windows le retire ;
- pas de détection des programmes lancés en administrateur ;
- pas d'activation selon la fenêtre au premier plan : le remappage vaut partout ;
- les frappes envoyées par d'autres logiciels (AutoHotkey, macros) ne sont jamais remappées. C'est voulu, pour éviter les boucles.
