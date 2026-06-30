//! Wrappers process autour de `pw-cli` / `pw-dump` / `pactl`.
//!
//! Toute commande est tolérante (log + `Result::Err`, jamais de panic) et ne
//! force jamais le default sink. Un filter-chain est hébergé par un process
//! `pw-cli -m load-module` maintenu vivant ; l'unload tue ce process, ce qui
//! détruit proprement le module.

use std::process::Stdio;
use std::time::Duration;

use serde_json::Value;
use tokio::process::{Child, Command};
use tracing::{info, warn};

use crate::dsp::SINK_NODE_NAME;
use crate::error::{CoreError, Result};
use crate::types::AudioDevice;

const FILTER_CHAIN: &str = "libpipewire-module-filter-chain";

/// Handle d'un filter-chain chargé : process hôte + métadonnées.
#[derive(Debug)]
pub struct LoadedModule {
    pub node_name: String,
    pub module_id: Option<u32>,
    child: Child,
}

impl LoadedModule {
    /// Tue le process hôte, détruisant le module côté PipeWire.
    pub async fn unload(&mut self) -> Result<()> {
        info!(node = %self.node_name, "unload filter-chain");
        self.child.kill().await.map_err(|e| {
            warn!(error = %e, "échec kill process filter-chain");
            CoreError::PipeWire(format!("unload: {e}"))
        })
    }
}

/// Exécute une commande et retourne stdout (erreur si code de sortie ≠ 0).
async fn run(cmd: &str, args: &[&str]) -> Result<String> {
    info!(%cmd, ?args, "exec");
    let out = Command::new(cmd).args(args).output().await.map_err(|e| {
        warn!(%cmd, error = %e, "process introuvable");
        CoreError::PipeWire(format!("{cmd}: {e}"))
    })?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        warn!(%cmd, %err, "code de sortie non nul");
        return Err(CoreError::PipeWire(format!("{cmd} a échoué: {err}")));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// Vrai si PipeWire répond (best-effort via `pw-cli info 0`).
pub async fn is_pipewire_running() -> bool {
    run("pw-cli", &["info", "0"]).await.is_ok()
}

/// Vrai si un node de ce `node.name` est enregistré côté PipeWire.
pub async fn node_exists(node_name: &str) -> bool {
    resolve_node_id(node_name).await.is_ok()
}

/// Nom du sink par défaut courant (`pactl get-default-sink`).
pub async fn default_sink() -> Option<String> {
    run("pactl", &["get-default-sink"])
        .await
        .ok()
        .map(|s| s.trim().to_string())
}

/// Liste les sinks audio via `pw-dump`, marque le default sans le modifier.
pub async fn list_devices() -> Result<Vec<AudioDevice>> {
    let raw = run("pw-dump", &[]).await?;
    let dump: Value = serde_json::from_str(&raw)?;
    let default = default_sink().await.unwrap_or_default();
    let objects = dump
        .as_array()
        .ok_or_else(|| CoreError::Parse("pw-dump non tableau".into()))?;
    let devices = objects
        .iter()
        .filter_map(|o| parse_sink(o, &default))
        .collect();
    Ok(devices)
}

/// Extrait un [`AudioDevice`] d'un objet pw-dump s'il s'agit d'un sink.
fn parse_sink(obj: &Value, default: &str) -> Option<AudioDevice> {
    let props = obj.get("info")?.get("props")?;
    if props.get("media.class")?.as_str()? != "Audio/Sink" {
        return None;
    }
    let id = obj.get("id")?.as_u64()?;
    let name = props.get("node.name")?.as_str()?.to_string();
    // Le sink Timbre lui-même n'est pas une cible de sortie (éviterait une boucle).
    if name == SINK_NODE_NAME {
        return None;
    }
    // `node.nick` est le nom convivial (ex. « ALC892 Analog »), comme l'affiche le
    // bureau ; on retombe sur la description brute puis le node.name.
    let description = props
        .get("node.nick")
        .and_then(|v| v.as_str())
        .or_else(|| props.get("node.description").and_then(|v| v.as_str()))
        .unwrap_or(&name)
        .to_string();
    let is_default = name == default;
    Some(AudioDevice {
        id: id.to_string(),
        name,
        description,
        is_default,
    })
}

/// Charge un filter-chain ; le process hôte `pw-cli -m` est maintenu vivant.
///
/// stdout/stderr → `null` : en mode monitor, `pw-cli` écrit en continu ; fermer
/// le read-end du pipe le tuerait (SIGPIPE) et détruirait le module. On laisse
/// ensuite un court délai pour que le node s'enregistre côté PipeWire.
pub async fn load_filter_chain(node_name: &str, args: &str) -> Result<LoadedModule> {
    info!(node = %node_name, "load filter-chain");
    // Le parser SPA-JSON de pw-cli traite `#` comme un commentaire, même dans une
    // chaîne entre guillemets (ex. l'URI LV2 werman `...voice#mono`). On l'échappe
    // en `#` : invisible au tokenizer de commentaires, décodé en `#` ensuite.
    let args = args.replace('#', "\\u0023");
    let child = Command::new("pw-cli")
        .args(["-m", "load-module", FILTER_CHAIN, &args])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| CoreError::PipeWire(format!("spawn pw-cli: {e}")))?;
    tokio::time::sleep(Duration::from_millis(500)).await;
    Ok(LoadedModule {
        node_name: node_name.into(),
        module_id: None,
        child,
    })
}

/// Lie explicitement la sortie stéréo d'un node aux ports playback d'un device.
///
/// Déterministe : ne dépend pas de l'autoconnect de wireplumber (qui peut router
/// vers un autre sink virtuel). Tolérant — un lien déjà existant n'est pas fatal.
pub async fn link_output_to_device(output_node: &str, device_node: &str) -> Result<()> {
    for ch in ["FL", "FR"] {
        let from = format!("{output_node}:output_{ch}");
        let to = format!("{device_node}:playback_{ch}");
        if let Err(e) = run("pw-link", &[&from, &to]).await {
            warn!(error = %e, %from, %to, "lien playback dégradé (peut déjà exister)");
        }
    }
    Ok(())
}

/// Met à jour un control port à chaud (`node:Port` → valeur).
pub async fn set_control(node_name: &str, port: &str, value: f64) -> Result<()> {
    let id = resolve_node_id(node_name).await?;
    let props = format!("{{ \"params\": [ \"{port}\", {value} ] }}");
    run("pw-cli", &["set-param", &id, "Props", &props])
        .await
        .map(|_| ())
}

/// Règle le volume du node (gain linéaire), sans toucher au default sink.
pub async fn set_node_volume(node_name: &str, linear: f64) -> Result<()> {
    let id = resolve_node_id(node_name).await?;
    let props = format!("{{ \"channelVolumes\": [ {linear}, {linear} ] }}");
    run("pw-cli", &["set-param", &id, "Props", &props])
        .await
        .map(|_| ())
}

/// Résout l'id PipeWire d'un node par son `node.name`.
async fn resolve_node_id(node_name: &str) -> Result<String> {
    let raw = run("pw-dump", &[]).await?;
    let dump: Value = serde_json::from_str(&raw)?;
    let objects = dump
        .as_array()
        .ok_or_else(|| CoreError::Parse("pw-dump non tableau".into()))?;
    for obj in objects {
        let matches = obj
            .get("info")
            .and_then(|i| i.get("props"))
            .and_then(|p| p.get("node.name"))
            .and_then(|n| n.as_str())
            == Some(node_name);
        if matches {
            if let Some(id) = obj.get("id").and_then(|v| v.as_u64()) {
                return Ok(id.to_string());
            }
        }
    }
    Err(CoreError::NotFound(format!("node {node_name}")))
}
