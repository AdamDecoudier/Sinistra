# Phase 4 : publication v1.0

**But :** rendre Sinistra téléchargeable par n'importe qui, sans passer par l'onglet Actions de GitHub, et prévenir les utilisateurs des nouvelles versions. Le tout à 0 €.

## Ce qui est livré

| Élément | Détail |
|---|---|
| Version 1.0.0 | Numéro de version de l'application ([`tauri.conf.json`](../app/src-tauri/tauri.conf.json) et [`Cargo.toml`](../app/src-tauri/Cargo.toml)). |
| Workflow « Publier une version » | [`release.yml`](../.github/workflows/release.yml), lancé à la main. Il vérifie le numéro de version, lance les tests, construit l'installeur sur la machine Windows de GitHub, calcule son empreinte SHA-256 et crée un **brouillon** de version (Release) avec l'installeur, le fichier `.sha256` et des notes d'installation. |
| Vérification des mises à jour | Au lancement de l'application, une seule requête à l'API publique de GitHub lit le numéro de la dernière version publiée. Si elle est plus récente, un message et un bouton « Télécharger » apparaissent. Case « Vérifier les mises à jour » pour la désactiver. Aucune donnée envoyée. Hors ligne, rien ne s'affiche. |
| Guide d'installation | [installation.md](installation.md) : téléchargement, SmartScreen, premiers pas, mises à jour, confidentialité, désinstallation, vérification SHA-256. |

### Pourquoi pas de mise à jour automatique silencieuse

Le module de mise à jour de Tauri télécharge et installe tout seul, mais il exige une clé de signature des mises à jour, gardée en secret dans GitHub. Si cette clé est perdue, plus aucune mise à jour n'est possible pour les versions déjà installées. Pour un projet bénévole, le choix retenu est plus simple et sans secret : Sinistra **signale** la nouvelle version, l'utilisateur la télécharge et lance l'installeur, qui garde les profils. Le module de Tauri pourra être ajouté plus tard si besoin.

Le bouton « Télécharger » ouvre toujours la même adresse, fixée dans le code : `https://github.com/AdamDecoudier/Sinistra/releases/latest`.

## Publier une version

À faire depuis le site GitHub, sans ligne de commande :

1. Vérifiez que tout est fusionné dans `main` et que les tests sur PC sont bons (grilles de [phase-2.md](phase-2.md) et [phase-3.md](phase-3.md)).
2. Onglet **Actions**, workflow **« Publier une version »**, bouton **Run workflow**, branche `main`, puis **Run workflow**.
3. Après 15 à 20 minutes, ouvrez la page **Releases** du dépôt : un brouillon « Sinistra 1.0.0 » est prêt.
4. Téléchargez l'installeur du brouillon et faites un dernier essai rapide.
5. Cliquez sur le crayon (**Edit**), relisez les notes, puis **Publish release**. La version devient publique, l'étiquette `v1.0.0` est créée, et les applications déjà installées verront la nouvelle version.

Si le brouillon ne convient pas, supprimez-le (**Delete**) : rien n'a été publié.

### Version suivante

1. Augmentez le numéro dans **les deux** fichiers : `app/src-tauri/tauri.conf.json` (`"version"`) et `app/src-tauri/Cargo.toml` (`version`), par exemple `1.0.1` pour une correction, `1.1.0` pour une nouveauté. Le `Cargo.lock` de l'application change aussi (`cargo build` dans `app/src-tauri`, ou laissez Claude le faire).
2. Pull request, fusion, puis « Publier une version » comme ci-dessus.

Le workflow s'arrête avec une erreur claire si les deux numéros diffèrent, si la version existe déjà (même en brouillon) ou si la branche n'est pas `main`.

## Signature gratuite (facultatif) : SignPath Foundation

[SignPath Foundation](https://signpath.org) signe gratuitement les logiciels libres. Une signature fait disparaître peu à peu l'avertissement SmartScreen, à mesure que l'installeur signé est téléchargé. Leurs conditions demandent notamment une licence libre (MIT : oui), un projet public et une compilation par un service d'intégration continue (GitHub Actions : oui) ; les conditions exactes sont sur leur site.

C'est une démarche à faire par le responsable du projet (formulaire sur leur site). Si la demande est acceptée, SignPath fournit une étape à ajouter au workflow « Publier une version », avant la création du brouillon. Rien n'est à payer.

## Vérifications automatiques

- `actionlint` (avec `shellcheck`) sur tous les workflows ;
- l'interface a été testée avec une application simulée et des réponses simulées de GitHub : version plus récente (message affiché, y compris `1.10.0` face à `1.0.0`, comparé chiffre par chiffre et non comme du texte), version identique ou plus ancienne (rien), erreur ou hors ligne (rien), case décochée (aucune requête), et dans un navigateur (aucune requête, barre de l'application cachée) ;
- le workflow « Application Windows » construit l'installeur à chaque pull request, comme en phase 3.

Le workflow « Publier une version » ne peut pas être essayé avant la fusion : GitHub ne lance un workflow manuel qu'une fois présent dans `main`.

## Tests à faire

| # | Test | Comment | Attendu | Résultat |
|---|---|---|---|---|
| 1 | Brouillon | Lancer « Publier une version » | Un brouillon « Sinistra 1.0.0 » avec l'installeur, le `.sha256` et les notes | |
| 2 | Empreinte | `Get-FileHash` sur l'installeur téléchargé (voir [installation.md](installation.md)) | Identique au `.sha256` et aux notes | |
| 3 | Installation par-dessus la 0.1 | Lancer l'installeur 1.0.0 avec la 0.1.0 installée | Les profils sont conservés | |
| 4 | Pas de mise à jour | Après publication, ouvrir Sinistra 1.0.0 | Aucun message de mise à jour | |
| 5 | Mise à jour signalée | À la publication de la version suivante (1.0.1), ouvrir la 1.0.0. La 0.1.0 ne vérifie pas les mises à jour. | Message « Nouvelle version disponible : 1.0.1 », le bouton ouvre la page des versions | |
| 6 | Désactivation | Décocher « Vérifier les mises à jour », relancer Sinistra | Pas de message, même si une version plus récente existe | |
| 7 | Hors ligne | Couper Internet, relancer Sinistra | Aucun message d'erreur, tout fonctionne | |
