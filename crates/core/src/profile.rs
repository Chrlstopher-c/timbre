//! Chargement / sauvegarde des profils JSON.
//!
//! Profils utilisateur sous `~/.config/timbre/profiles/`, profils built-in lus
//! depuis le dossier `profiles/` du dépôt. L'utilisateur a priorité.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use crate::error::{CoreError, Result};
use crate::types::{default_toggles, CompressorSettings, MicSettings, PlaybackSettings, Profile};

const BUILTIN_DIR: &str = "/mnt/projects/timbre/profiles";

/// Dossier de config Timbre (`~/.config/timbre`).
fn config_dir() -> Result<PathBuf> {
    let base = dirs::config_dir().ok_or_else(|| CoreError::NotFound("config dir".into()))?;
    Ok(base.join("timbre"))
}

/// Dossier des profils utilisateur (`~/.config/timbre/profiles`).
pub fn user_dir() -> Result<PathBuf> {
    Ok(config_dir()?.join("profiles"))
}

/// État applicatif persisté entre lancements (hors profil) : dernier profil
/// actif et device de sortie sélectionné — sans ça, chaque redémarrage du
/// daemon repart du profil "Default" et d'aucun device (`AppState::default`),
/// donnant l'impression que rien ne persiste.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppPersisted {
    pub last_profile: Option<String>,
    pub device: Option<String>,
}

fn app_state_path() -> Result<PathBuf> {
    Ok(config_dir()?.join("app_state.json"))
}

/// Charge l'état persisté ; absent/corrompu -> valeurs neutres (best-effort,
/// ce n'est pas une donnée critique).
pub fn load_app_state() -> AppPersisted {
    app_state_path()
        .ok()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

/// Sauvegarde l'état applicatif (dernier profil + device).
pub fn save_app_state(state: &AppPersisted) -> Result<()> {
    let path = app_state_path()?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(state)?)?;
    Ok(())
}

fn builtin_dir() -> PathBuf {
    PathBuf::from(BUILTIN_DIR)
}

/// Liste les noms de profils (utilisateur ∪ built-in), triés, dédupliqués.
pub fn list_profiles() -> Result<Vec<String>> {
    let mut names = Vec::new();
    for dir in [user_dir().ok(), Some(builtin_dir())].into_iter().flatten() {
        collect_names(&dir, &mut names);
    }
    names.sort();
    names.dedup();
    Ok(names)
}

/// Ajoute les noms de fichiers `*.json` d'un dossier (best-effort).
fn collect_names(dir: &PathBuf, out: &mut Vec<String>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("json") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                out.push(stem.to_string());
            }
        }
    }
}

/// Charge un profil par nom : dossier utilisateur d'abord, puis built-in.
pub fn load_profile(name: &str) -> Result<Profile> {
    let candidates = [
        user_dir().ok().map(|d| d.join(format!("{name}.json"))),
        Some(builtin_dir().join(format!("{name}.json"))),
    ];
    for path in candidates.into_iter().flatten() {
        if path.exists() {
            info!(?path, "load profil");
            let raw = std::fs::read_to_string(&path)?;
            return Ok(serde_json::from_str(&raw)?);
        }
    }
    Err(CoreError::NotFound(format!("profil {name}")))
}

/// Sauvegarde un profil dans le dossier utilisateur.
pub fn save_profile(profile: &Profile) -> Result<()> {
    let dir = user_dir()?;
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{}.json", profile.name));
    info!(?path, "save profil");
    let raw = serde_json::to_string_pretty(profile).map_err(|e| {
        warn!(error = %e, "sérialisation profil");
        e
    })?;
    std::fs::write(&path, raw)?;
    Ok(())
}

/// Profil neutre par défaut (chaîne plate, toutes features off).
pub fn default_profile(name: &str) -> Profile {
    Profile {
        name: name.to_string(),
        headphone: None,
        playback: PlaybackSettings {
            eq_bands: Vec::new(),
            hrtf_enabled: false,
            hrtf_file: None,
            compressor: CompressorSettings {
                threshold: -18.0,
                ratio: 2.0,
                attack: 10.0,
                release: 100.0,
            },
            limiter_enabled: false,
            master_gain: 0.0,
        },
        mic: MicSettings {
            rnnoise: false,
            noise_gate_threshold: -40.0,
            eq_bands: Vec::new(),
        },
        toggles: default_toggles(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_serde() {
        let profile = default_profile("test");
        let raw = serde_json::to_string(&profile).expect("ser");
        let back: Profile = serde_json::from_str(&raw).expect("de");
        assert_eq!(back.name, "test");
        assert_eq!(back.toggles.len(), 7);
    }

    #[test]
    fn toggles_serialize_camel_case() {
        let profile = default_profile("x");
        let raw = serde_json::to_string(&profile).expect("ser");
        assert!(raw.contains("micRnnoise"));
        assert!(raw.contains("micNoiseGate"));
    }
}
