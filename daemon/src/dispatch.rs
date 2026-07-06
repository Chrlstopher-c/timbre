//! Routage des requêtes vers le core, avec émission d'événements de progression.

use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use timbre_core::error::CoreError;
use timbre_core::state::EqTarget;
use timbre_core::types::{CompressorSettings, EqBand, FeatureKey, ProgressEvent, Request};
use timbre_core::{autoeq, autoeq_index, pipewire, profile, Result};
use tokio::sync::mpsc::UnboundedSender;
use tracing::warn;

use crate::exec;
use crate::shared::Shared;

type Tx = UnboundedSender<ProgressEvent>;

/// Dispatche une requête ; retourne la donnée finale ou un message d'erreur.
pub async fn handle(req: &Request, shared: &Shared, tx: &Tx) -> std::result::Result<Value, String> {
    route(req, shared, tx).await.map_err(|e| e.to_string())
}

async fn route(req: &Request, shared: &Shared, tx: &Tx) -> Result<Value> {
    match req.op.as_str() {
        "status" => status(shared).await,
        "get_profile" => get_profile(shared).await,
        "list_devices" => to_value(pipewire::list_devices().await?),
        "list_profiles" => to_value(profile::list_profiles()?),
        "set_toggle" => set_toggle(req, shared).await,
        "set_device" => set_device(req, shared).await,
        "set_master_gain" => set_master_gain(req, shared).await,
        "set_eq_band" => set_eq_band(req, shared).await,
        "set_eq_bands" => set_eq_bands(req, shared).await,
        "set_compressor" => set_compressor(req, shared).await,
        "set_hrtf_file" => set_hrtf_file(req, shared).await,
        "search_autoeq" => search_autoeq(req).await,
        "apply_autoeq" => apply_autoeq(req, shared, tx).await,
        "load_profile" => load_profile(req, shared, tx).await,
        "save_profile" => save_profile(req, shared).await,
        other => Err(CoreError::NotFound(format!("op inconnue: {other}"))),
    }
}

fn param<T: DeserializeOwned>(req: &Request) -> Result<T> {
    Ok(serde_json::from_value(req.params.clone())?)
}

fn to_value<T: serde::Serialize>(value: T) -> Result<Value> {
    Ok(serde_json::to_value(value)?)
}

fn emit(tx: &Tx, ev: ProgressEvent) {
    let _ = tx.send(ev);
}

fn step(op: &str, label: &str, percent: u8) -> ProgressEvent {
    ProgressEvent::Step {
        op: op.into(),
        step: label.into(),
        percent,
    }
}

async fn status(shared: &Shared) -> Result<Value> {
    let s = shared.state.lock().await;
    Ok(json!({ "connected": true, "activeProfile": s.profile.name, "device": s.device }))
}

/// Profil courant complet : le daemon est la source de vérité au bootstrap (l'UI
/// ne doit pas inventer ses bandes EQ via un profil par défaut local).
async fn get_profile(shared: &Shared) -> Result<Value> {
    let s = shared.state.lock().await;
    to_value(s.profile.clone())
}

#[derive(Deserialize)]
struct ToggleParams {
    feature: FeatureKey,
    enabled: bool,
}

async fn set_toggle(req: &Request, shared: &Shared) -> Result<Value> {
    let p: ToggleParams = param(req)?;
    let action = shared.state.lock().await.set_toggle(p.feature, p.enabled);
    exec::apply_action(shared, action).await?;
    Ok(Value::Null)
}

#[derive(Deserialize)]
struct DeviceParams {
    /// `node.name` du device ; absent/null = suivre le sink par défaut.
    #[serde(default)]
    name: Option<String>,
}

async fn set_device(req: &Request, shared: &Shared) -> Result<Value> {
    let p: DeviceParams = param(req)?;
    let action = shared.state.lock().await.set_device(p.name);
    exec::apply_action(shared, action).await?;
    persist_app_state(shared).await;
    Ok(Value::Null)
}

/// Sauvegarde le device + profil actif pour les restaurer au prochain
/// démarrage du daemon (best-effort, jamais fatal pour l'op en cours).
async fn persist_app_state(shared: &Shared) {
    let s = shared.state.lock().await;
    let state = profile::AppPersisted {
        last_profile: Some(s.profile.name.clone()),
        device: s.device.clone(),
    };
    drop(s);
    if let Err(e) = profile::save_app_state(&state) {
        warn!(error = %e, "persistance app_state dégradée");
    }
}

#[derive(Deserialize)]
struct GainParams {
    gain: f64,
}

async fn set_master_gain(req: &Request, shared: &Shared) -> Result<Value> {
    let p: GainParams = param(req)?;
    let action = shared.state.lock().await.set_master_gain(p.gain);
    exec::apply_action(shared, action).await?;
    Ok(Value::Null)
}

#[derive(Deserialize)]
struct EqBandParams {
    target: String,
    index: usize,
    band: EqBand,
}

async fn set_eq_band(req: &Request, shared: &Shared) -> Result<Value> {
    let p: EqBandParams = param(req)?;
    let target = if p.target == "mic" {
        EqTarget::Mic
    } else {
        EqTarget::Playback
    };
    let action = shared
        .state
        .lock()
        .await
        .set_eq_band(target, p.index, p.band);
    exec::apply_action(shared, action).await?;
    Ok(Value::Null)
}

#[derive(Deserialize)]
struct EqBandsParams {
    target: String,
    bands: Vec<EqBand>,
}

async fn set_eq_bands(req: &Request, shared: &Shared) -> Result<Value> {
    let p: EqBandsParams = param(req)?;
    let target = if p.target == "mic" {
        EqTarget::Mic
    } else {
        EqTarget::Playback
    };
    let action = shared.state.lock().await.set_eq_bands(target, p.bands);
    exec::apply_action(shared, action).await?;
    Ok(Value::Null)
}

#[derive(Deserialize)]
struct CompressorParams {
    settings: CompressorSettings,
}

async fn set_compressor(req: &Request, shared: &Shared) -> Result<Value> {
    let p: CompressorParams = param(req)?;
    let action = shared.state.lock().await.set_compressor(p.settings);
    exec::apply_action(shared, action).await?;
    Ok(Value::Null)
}

#[derive(Deserialize)]
struct HrtfFileParams {
    /// Chemin du HRIR `.wav` ; absent/null = désactive la spatialisation.
    #[serde(default)]
    file: Option<String>,
}

async fn set_hrtf_file(req: &Request, shared: &Shared) -> Result<Value> {
    let p: HrtfFileParams = param(req)?;
    let resolved = p.file.map(|f| resolve_hrir_path(&f));
    let action = shared.state.lock().await.set_hrtf_file(resolved);
    exec::apply_action(shared, action).await?;
    Ok(Value::Null)
}

/// Résout un HRIR : chemin absolu inchangé, sinon relatif au dossier `hrtf/` du
/// daemon. On laisse le chemin tel quel si la résolution échoue (le convolver
/// signalera l'absence au chargement).
fn resolve_hrir_path(file: &str) -> String {
    let path = std::path::Path::new(file);
    if path.is_absolute() {
        return file.to_string();
    }
    std::env::current_dir()
        .map(|cwd| cwd.join("hrtf").join(file))
        .ok()
        .filter(|p| p.exists())
        .and_then(|p| p.to_str().map(str::to_owned))
        .unwrap_or_else(|| file.to_string())
}

#[derive(Deserialize)]
struct QueryParams {
    query: String,
}

async fn search_autoeq(req: &Request) -> Result<Value> {
    let p: QueryParams = param(req)?;
    let index = autoeq_index::load_index(false).await?;
    to_value(autoeq_index::search(&index, &p.query))
}

#[derive(Deserialize)]
struct HeadphoneParams {
    headphone: String,
}

async fn apply_autoeq(req: &Request, shared: &Shared, tx: &Tx) -> Result<Value> {
    let p: HeadphoneParams = param(req)?;
    emit(
        tx,
        ProgressEvent::Started {
            op: "apply_autoeq".into(),
        },
    );
    emit(tx, step("apply_autoeq", "Résolution du casque", 10));
    let path = resolve_headphone_path(&p.headphone).await?;
    emit(
        tx,
        step("apply_autoeq", "Téléchargement de la correction", 35),
    );
    let content = autoeq_index::fetch_parametric_eq(&path).await?;
    emit(tx, step("apply_autoeq", "Analyse des bandes", 60));
    let parsed = autoeq::parse_parametric_eq(&content)?;
    {
        let mut s = shared.state.lock().await;
        s.profile.playback.eq_bands = parsed.bands;
        s.profile.playback.master_gain = parsed.preamp_db;
        s.profile.headphone = Some(p.headphone.clone());
    }
    emit(tx, step("apply_autoeq", "Application de la chaîne", 85));
    exec::rebuild_playback(shared).await?;
    emit(
        tx,
        ProgressEvent::Done {
            op: "apply_autoeq".into(),
        },
    );
    Ok(Value::Null)
}

/// Résout le chemin du ParametricEQ.txt depuis un nom ou un chemin de casque.
async fn resolve_headphone_path(headphone: &str) -> Result<String> {
    if headphone.contains('/') && headphone.ends_with("ParametricEQ.txt") {
        return Ok(headphone.to_string());
    }
    let index = autoeq_index::load_index(false).await?;
    index
        .iter()
        .find(|h| h.name == headphone)
        .map(|h| h.path.clone())
        .or_else(|| {
            autoeq_index::search(&index, headphone)
                .first()
                .map(|h| h.path.clone())
        })
        .ok_or_else(|| CoreError::NotFound(format!("casque introuvable: {headphone}")))
}

#[derive(Deserialize)]
struct NameParams {
    name: String,
}

async fn load_profile(req: &Request, shared: &Shared, tx: &Tx) -> Result<Value> {
    let p: NameParams = param(req)?;
    emit(
        tx,
        ProgressEvent::Started {
            op: "load_profile".into(),
        },
    );
    emit(tx, step("load_profile", "Lecture du profil", 30));
    let loaded = profile::load_profile(&p.name)?;
    let action = shared.state.lock().await.set_profile(loaded.clone());
    emit(tx, step("load_profile", "Application", 70));
    exec::apply_action(shared, action).await?;
    // Un profil porte aussi l'état micro ; on régénère la source en conséquence.
    exec::rebuild_mic(shared).await?;
    persist_app_state(shared).await;
    emit(
        tx,
        ProgressEvent::Done {
            op: "load_profile".into(),
        },
    );
    to_value(loaded)
}

#[derive(Deserialize)]
struct SaveParams {
    profile: timbre_core::types::Profile,
}

async fn save_profile(req: &Request, shared: &Shared) -> Result<Value> {
    let p: SaveParams = param(req)?;
    profile::save_profile(&p.profile)?;
    // Le profil sauvegardé devient l'actif côté daemon (même contenu que ce qui
    // tourne déjà, seul le nom peut changer sur un "save as") : la persistance
    // au prochain démarrage doit pointer sur ce nom, pas l'ancien.
    shared.state.lock().await.profile = p.profile;
    persist_app_state(shared).await;
    Ok(Value::Null)
}
