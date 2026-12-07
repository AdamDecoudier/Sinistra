//! Enregistrement des profils : un fichier JSON par profil dans le dossier de l'application.
//! Aucun appel à Tauri ici : ce module se teste partout.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use sinistra_core::Profile;

/// Un profil enregistré.
#[derive(Debug, Clone, PartialEq)]
pub struct Stored {
    /// Identifiant = nom du fichier sans `.json`. L'ordre des identifiants est l'ordre de
    /// priorité des profils (ordre de création).
    pub id: String,
    pub profile: Profile,
}

/// Résumé d'un profil pour l'interface.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Summary {
    pub id: String,
    pub nom: String,
    pub programmes: Vec<String>,
    pub touches: usize,
    pub modifiable: bool,
}

impl From<&Stored> for Summary {
    fn from(s: &Stored) -> Self {
        Summary {
            id: s.id.clone(),
            nom: s.profile.nom.clone(),
            programmes: s.profile.programmes.clone(),
            touches: s.profile.remappage.len(),
            modifiable: s.profile.reglages.is_some(),
        }
    }
}

/// Un identifiant n'accepte que lettres ASCII, chiffres et tirets : aucun chemin possible.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// Nouvel identifiant, croissant dans le temps : `p-<millisecondes>`, avec un suffixe si besoin.
pub fn new_id(dir: &Path) -> String {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let base = format!("p-{ms:015}");
    let mut id = base.clone();
    let mut n = 1;
    while dir.join(format!("{id}.json")).exists() {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

fn path(dir: &Path, id: &str) -> Result<PathBuf, String> {
    if valid_id(id) {
        Ok(dir.join(format!("{id}.json")))
    } else {
        Err(format!("identifiant de profil invalide : « {id} »"))
    }
}

/// Lit tous les profils du dossier, triés par identifiant. Les fichiers illisibles sont
/// ignorés et signalés dans la seconde liste.
pub fn list(dir: &Path) -> (Vec<Stored>, Vec<String>) {
    let mut ok = Vec::new();
    let mut errors = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return (ok, errors);
    };
    for e in entries.flatten() {
        let p = e.path();
        let Some(id) = p.file_stem().and_then(|s| s.to_str()).map(str::to_string) else {
            continue;
        };
        if p.extension().and_then(|x| x.to_str()) != Some("json") || !valid_id(&id) {
            continue;
        }
        match fs::read_to_string(&p)
            .map_err(|e| e.to_string())
            .and_then(|t| Profile::parse(&t).map_err(|e| e.0))
        {
            Ok(profile) => ok.push(Stored { id, profile }),
            Err(e) => errors.push(format!("{} : {e}", p.display())),
        }
    }
    ok.sort_by(|a, b| a.id.cmp(&b.id));
    errors.sort();
    (ok, errors)
}

/// Enregistre un profil (écriture dans un fichier temporaire puis renommage : un fichier
/// n'est jamais à moitié écrit).
pub fn save(dir: &Path, id: &str, profile: &Profile) -> Result<(), String> {
    profile.validate().map_err(|e| e.0)?;
    let target = path(dir, id)?;
    fs::create_dir_all(dir).map_err(|e| format!("impossible de créer {} : {e}", dir.display()))?;
    let tmp = dir.join(format!("{id}.json.tmp"));
    fs::write(&tmp, profile.to_json())
        .map_err(|e| format!("impossible d'écrire {} : {e}", tmp.display()))?;
    fs::rename(&tmp, &target)
        .map_err(|e| format!("impossible d'enregistrer {} : {e}", target.display()))
}

pub fn delete(dir: &Path, id: &str) -> Result<(), String> {
    let target = path(dir, id)?;
    fs::remove_file(&target)
        .map_err(|e| format!("impossible de supprimer {} : {e}", target.display()))
}

pub fn load(dir: &Path, id: &str) -> Result<Profile, String> {
    let target = path(dir, id)?;
    let text = fs::read_to_string(&target)
        .map_err(|e| format!("impossible de lire {} : {e}", target.display()))?;
    Profile::parse(&text).map_err(|e| e.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sinistra_core::Settings;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sinistra-store-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    fn profile(nom: &str) -> Profile {
        Profile::from_settings(nom, "azerty", &Settings::default()).unwrap()
    }

    #[test]
    fn identifiants() {
        assert!(valid_id("p-000001765000000000"));
        assert!(!valid_id(""));
        assert!(!valid_id("../secret"));
        assert!(!valid_id("a/b"));
        assert!(!valid_id("a.json"));
        assert!(!valid_id(&"x".repeat(65)));
    }

    #[test]
    fn enregistrer_lister_supprimer() {
        let d = tmp("cycle");
        assert_eq!(list(&d), (vec![], vec![])); // dossier absent : liste vide
        let a = new_id(&d);
        save(&d, &a, &profile("A")).unwrap();
        let b = new_id(&d);
        assert_ne!(a, b);
        assert!(b > a, "les identifiants suivent l'ordre de création");
        save(&d, &b, &profile("B")).unwrap();
        fs::write(d.join("cassé.json"), "{").unwrap(); // nom invalide : ignoré sans erreur
        fs::write(d.join("p-casse.json"), "{").unwrap(); // nom valide, contenu invalide : signalé
        fs::write(d.join("notes.txt"), "x").unwrap();

        let (ps, errs) = list(&d);
        assert_eq!(
            ps.iter()
                .map(|s| s.profile.nom.as_str())
                .collect::<Vec<_>>(),
            ["A", "B"]
        );
        assert_eq!(errs.len(), 1);
        assert_eq!(load(&d, &a).unwrap().nom, "A");
        let s = Summary::from(&ps[0]);
        assert_eq!((s.touches, s.modifiable), (24, true));

        delete(&d, &a).unwrap();
        assert_eq!(list(&d).0.len(), 1);
        assert!(delete(&d, &a).is_err());
        assert!(load(&d, "../x").is_err());
        assert!(!d.join(format!("{b}.json.tmp")).exists());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn refuse_un_profil_invalide() {
        let d = tmp("invalide");
        let mut p = profile("X");
        p.version = 9;
        assert!(save(&d, "p-1", &p).is_err());
        assert!(!d.join("p-1.json").exists());
    }
}
