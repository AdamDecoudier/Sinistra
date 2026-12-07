//! Lecture de la ligne de commande (sans appel système, testable partout).

pub const AIDE: &str = "\
Sinistra, outil de test du moteur (phase 2)

UTILISATION
  sinistra-cli.exe                                proposition auto (O K L M -> Z Q S D...) partout
  sinistra-cli.exe --profil profil.json           un profil (ses « programmes » sont respectés)
  sinistra-cli.exe --profil-pour notepad.exe p.json
                                                  ce profil seulement quand notepad.exe est au premier plan

OPTIONS (répétables, dans l'ordre de priorité)
  --profil FICHIER              charge un profil JSON (export de l'outil web ou profil v1)
  --profil-pour PROGRAMME FICHIER
                                charge un profil et ne l'active que pour ce programme (.exe)
  --journal                     affiche chaque frappe traitée
  --aide                        affiche cette aide

PENDANT L'EXÉCUTION
  Ctrl+Alt+F12                  coupe ou réactive le remappage (raccourci d'urgence)
  Ctrl+C                        quitte et affiche les mesures
";

/// Un profil demandé : fichier, et programme imposé éventuellement.
#[derive(Debug, PartialEq, Eq)]
pub struct ProfileArg {
    pub path: String,
    pub program: Option<String>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Config {
    pub profiles: Vec<ProfileArg>,
    pub journal: bool,
    pub help: bool,
}

pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Config, String> {
    let mut c = Config::default();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--profil" => {
                let path = it.next().ok_or("--profil attend un chemin de fichier")?;
                c.profiles.push(ProfileArg {
                    path,
                    program: None,
                });
            }
            "--profil-pour" => {
                let program = it
                    .next()
                    .ok_or("--profil-pour attend un programme puis un fichier")?;
                let path = it
                    .next()
                    .ok_or("--profil-pour attend un programme puis un fichier")?;
                c.profiles.push(ProfileArg {
                    path,
                    program: Some(program),
                });
            }
            "--journal" => c.journal = true,
            "--aide" | "-h" | "--help" => c.help = true,
            _ => return Err(format!("option inconnue : « {a} » (voir --aide)")),
        }
    }
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(v: &[&str]) -> Result<Config, String> {
        parse(v.iter().map(|s| s.to_string()))
    }

    #[test]
    fn options() {
        assert_eq!(p(&[]).unwrap(), Config::default());
        let c = p(&[
            "--profil",
            "a.json",
            "--profil-pour",
            "notepad.exe",
            "b.json",
            "--journal",
        ])
        .unwrap();
        assert_eq!(
            c.profiles,
            vec![
                ProfileArg {
                    path: "a.json".into(),
                    program: None
                },
                ProfileArg {
                    path: "b.json".into(),
                    program: Some("notepad.exe".into())
                },
            ]
        );
        assert!(c.journal && !c.help);
        assert!(p(&["--aide"]).unwrap().help);
    }

    #[test]
    fn erreurs() {
        assert!(p(&["--profil"]).is_err());
        assert!(p(&["--profil-pour", "notepad.exe"]).is_err());
        assert!(p(&["--inconnu"]).is_err());
    }
}
