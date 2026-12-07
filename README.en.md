# Sinistra

[Français](README.md) · **English**

Keyboard remapping for left-handed people, **for Windows**. A free, open-source volunteer project.

Who it is for: people with the **mouse in the left hand** and the **right hand on the keyboard**. Games and software place their keys for the left hand (WASD / ZQSD and the keys around them). Sinistra moves those keys under the right hand: WASD becomes for example **OKL;** (OKLM on an AZERTY keyboard), and the nearby actions follow as a mirror image.

## Two ways to use it

| | Windows app (recommended) | Web tool |
|---|---|---|
| What it is | An app that applies the remapping itself, from the notification area | A page that computes the remapping and generates an AutoHotkey v2 script |
| Installation | Installer, no administrator rights needed | None: a single HTML page |
| Per-program profiles | Yes: one profile per game, applied automatically | No |
| Get it | [Download](https://github.com/AdamDecoudier/Sinistra/releases/latest) · [installation guide (French)](docs/installation.md) | [Online demo](https://claude.ai/artifact/51NZBsUJyzucb4sRXMXxai) or open [`web/index.html`](web/index.html) in a browser |

The app and the web tool are in French.

> **Project status:** the app is being tested before version 1.0. Until the first version is published, the test installer is available from the GitHub **Actions** tab (workflow "Application Windows", artifact `sinistra-installeur`), see [docs/phase-3.md](docs/phase-3.md) (French).

## The three modes

| Mode | What you choose | What Sinistra does |
|---|---|---|
| **Automatic proposal** ("Proposition automatique") | Nothing | WASD becomes **OKL;** (ZQSD becomes OKLM in AZERTY). The other actions are mirrored around it. |
| **My movement keys** ("Mes touches de déplacement") | The 4 keys for Up, Left, Down, Right | The actions are placed around your keys, mirrored or simply shifted. |
| **Full mirror** ("Miroir complet") | Swap Shift and Ctrl (option) | Each keyboard row is flipped around its centre (Q ↔ P, F ↔ J, 1 ↔ 0…), without swapping left and right for movement (WASD becomes OKL;). |

You can then click a key, then another, to move an action by hand. Every key can be remapped, including Esc and F1 to F12 ("Tout le clavier", Whole keyboard, button). With an AZERTY keyboard and a game that reads letters in QWERTY (W to move forward), tick "Jeu en QWERTY" (QWERTY game). Details (French): [docs/modes.md](docs/modes.md).

## Quick start

**Windows app**
1. Download and run the installer. If Windows shows "Windows protected your PC", click "More info", then "Run anyway". The installer is not code-signed: a certificate costs money every year and the project has no budget.
2. Choose the layout (AZERTY or QWERTY) and a mode.
3. Under **Mes profils** (My profiles), name the profile, add the game's program (switch to the game, come back, then pick it under "Programmes récents", Recent programs), then **Enregistrer le profil** (Save profile). It is active immediately.
4. **Ctrl+Alt+F12** turns the remapping off or on at any time.

**Web tool**
1. Open the demo or `web/index.html` in a browser.
2. Choose the layout and a mode, and rename the actions to match your game.
3. Under "Exporter" (Export), choose "AutoHotkey v2", click "Copier" (Copy), then follow [docs/export.md](docs/export.md) (French).

> With competitive games, the safest option is to rebind the keys in the game's own settings, using the keyboard shown by Sinistra as a reference: some anti-cheat systems reject keys sent by software.

## Privacy

The app does not record or send any keystrokes. Its only Internet connection is the update check at startup (can be turned off), which reads the latest version number from GitHub. Profiles stay on your computer. The web tool does not send anything either; opened in a browser, it only loads its fonts from Google Fonts.

## Documentation

The documentation is in French.

For users:
- [docs/installation.md](docs/installation.md): installing, using, updating and uninstalling the app.
- [docs/modes.md](docs/modes.md): the three modes, presets, options and manual adjustments.
- [docs/export.md](docs/export.md): the AutoHotkey v2 and JSON formats (JSON is also the app's profile format).

For development:
- [docs/plan-application.md](docs/plan-application.md): the plan for the Windows app (Tauri), technical choices and risks.
- [docs/algorithme.md](docs/algorithme.md): how keys are placed.
- [docs/architecture.md](docs/architecture.md): how the code of `web/index.html` is organised.
- [docs/phase-0.md](docs/phase-0.md) to [docs/phase-4.md](docs/phase-4.md): the prototype, the `sinistra-core` library, the `sinistra-engine` keyboard engine, the app, and publishing releases. Each page lists the tests to run on a PC.

Repository layout: `web/` (web tool, also the app's interface), `crates/` (library, keyboard engine, console tool), `app/` (Tauri app), `prototype/` (phase 0).

## License

MIT, see [LICENSE](LICENSE).
