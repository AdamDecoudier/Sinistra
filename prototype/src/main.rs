//! Sinistra, phase 0 : prototype console du moteur de remappage clavier pour Windows.

#[cfg(windows)]
mod win;

pub const AIDE: &str = "\
Sinistra, prototype phase 0 : remappage clavier pour gauchers (Windows)

UTILISATION
  sinistra-proto.exe                    O K L M -> Z Q S D (positions AZERTY)
  sinistra-proto.exe --profil p.json    profil exporté en JSON par l'outil web
  sinistra-proto.exe --map KeyO=KeyW    remappage manuel (répétable)

OPTIONS
  --profil FICHIER   charge l'export JSON de l'outil web
  --map A=B          appuyer sur A envoie B. A et B : code (KeyO, ShiftRight...)
                     ou scancode (SC018, SC11D...)
  --journal          affiche chaque frappe traitée
  --aide             affiche cette aide

PENDANT L'EXÉCUTION
  Ctrl+Alt+F12       coupe ou réactive le remappage (raccourci d'urgence)
  Ctrl+C             quitte et affiche les mesures de délai
";

fn main() {
    #[cfg(windows)]
    std::process::exit(win::run());

    #[cfg(not(windows))]
    {
        eprintln!("Ce prototype ne fonctionne que sur Windows.\n\n{AIDE}");
        std::process::exit(1);
    }
}
