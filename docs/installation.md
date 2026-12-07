# Installer Sinistra

Sinistra est gratuit, sans publicité et sans compte. Il fonctionne sur **Windows 10 et Windows 11** (64 bits).

## 1. Télécharger

1. Ouvrez la page des versions : https://github.com/AdamDecoudier/Sinistra/releases/latest
2. Dans **Assets**, cliquez sur `Sinistra_<version>_x64-setup.exe` (par exemple `Sinistra_1.0.0_x64-setup.exe`).

Le fichier `.sha256` à côté sert seulement à vérifier le téléchargement (voir plus bas) ; vous n'en avez pas besoin pour installer.

## 2. Installer

1. Lancez le fichier téléchargé.
2. Windows affiche probablement **« Windows a protégé votre ordinateur »**. C'est normal : l'installeur n'est pas signé, car une signature de code coûte de l'argent chaque année et Sinistra est un projet bénévole à 0 €.
   - cliquez sur **« Informations complémentaires »** ;
   - puis sur **« Exécuter quand même »**.
3. Suivez l'installeur. Il installe Sinistra **pour votre compte seulement**, sans demander les droits administrateur. Sinistra utilise WebView2, le composant d'affichage de Microsoft Edge, déjà présent sur Windows 11 et sur la plupart des Windows 10 ; s'il manque, l'installeur le télécharge (connexion Internet nécessaire).

Sinistra s'ouvre à la fin de l'installation. Une icône apparaît près de l'horloge (parfois dans la flèche « Afficher les icônes cachées »).

Pourquoi faire confiance au fichier :
- le code est public dans ce dépôt ;
- l'installeur est compilé par GitHub Actions directement à partir de ce code, pas sur un ordinateur personnel ;
- son empreinte SHA-256 est publiée avec chaque version.

### Si l'antivirus bloque Sinistra

Un programme qui intercepte le clavier ressemble, pour un antivirus, à un enregistreur de frappes. Sinistra n'enregistre aucune frappe et n'en envoie aucune sur Internet (voir « Confidentialité »). Si Microsoft Defender le signale à tort, vous pouvez le soumettre gratuitement à Microsoft comme faux positif : https://www.microsoft.com/wdsi/filesubmission

## 3. Premiers pas

1. Choisissez la disposition (AZERTY ou QWERTY) et un mode : la proposition automatique place ZQSD sur **OKLM**.
2. Dans **Mes profils**, donnez un nom au profil, puis cliquez **« Enregistrer le profil »**.
   - **Sans programme**, le profil s'applique partout, y compris quand vous écrivez un texte.
   - **Avec un programme** (par exemple `MonJeu.exe`), il ne s'applique que dans ce programme. Le plus simple : ouvrez le jeu, revenez dans Sinistra, puis cliquez sur le jeu (**« + MonJeu.exe »**) dans la liste **« Programmes récents »**.
3. Le profil est actif tout de suite. Vous pouvez fermer la fenêtre : Sinistra reste actif près de l'horloge.

Tant qu'aucun profil n'est enregistré, aucune touche n'est remappée.

| Besoin | Comment |
|---|---|
| Couper ou réactiver le remappage | **Ctrl+Alt+F12**, à tout moment. Ou clic droit sur l'icône. |
| Rouvrir la fenêtre | Clic gauche sur l'icône près de l'horloge, ou relancer Sinistra depuis le menu Démarrer. |
| Démarrer avec Windows | Case « Démarrer avec Windows » dans la fenêtre. Sinistra démarre alors caché, près de l'horloge. |
| Quitter | Clic droit sur l'icône, « Quitter Sinistra ». |

Dans la fenêtre de Sinistra, vous tapez toujours normalement.

## 4. Mises à jour

Au lancement, Sinistra demande à GitHub le numéro de la dernière version. S'il y en a une plus récente, un message « Nouvelle version disponible » apparaît avec un bouton **« Télécharger »**, qui ouvre la page des versions. Téléchargez et lancez le nouvel installeur : il remplace l'ancienne version et garde vos profils.

Décochez **« Vérifier les mises à jour »** pour que Sinistra ne se connecte jamais à Internet.

## 5. Confidentialité

- Aucune frappe n'est enregistrée ni envoyée.
- La seule connexion à Internet est la vérification des mises à jour, désactivable. Elle demande le numéro de la dernière version à GitHub et n'envoie aucune donnée personnelle, ni vos profils, ni vos frappes.
- Les profils restent sur votre ordinateur, dans `%APPDATA%\io.github.adamdecoudier.sinistra\profils`.

## 6. Désinstaller

Paramètres Windows, **Applications**, **Applications installées**, Sinistra, **Désinstaller**. Si vous ne voulez pas garder vos profils, supprimez ensuite le dossier `%APPDATA%\io.github.adamdecoudier.sinistra` (collez ce chemin dans la barre d'adresse de l'Explorateur).

## Vérifier le téléchargement (facultatif)

Dans PowerShell, dans le dossier du téléchargement :
```
Get-FileHash .\Sinistra_1.0.0_x64-setup.exe -Algorithm SHA256
```
Le résultat doit être identique à l'empreinte affichée sur la page de la version et dans le fichier `.sha256`.

## Jeux et anti-triche

Sinistra n'utilise pas de pilote système : il passe par les fonctions standard de Windows, comme AutoHotkey. Certains jeux compétitifs avec anti-triche ignorent ou refusent les touches envoyées par un logiciel. Dans ce cas, le plus sûr est de réassigner les touches dans les options du jeu, en vous servant du clavier affiché par Sinistra comme fiche.
