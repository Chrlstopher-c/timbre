//! Types partagés Rust ↔ TS (camelCase sur le wire). Source de vérité : CONTRACT.md.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Événement de progression streamé par le daemon pendant une opération longue.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ProgressEvent {
    Started {
        op: String,
    },
    Step {
        op: String,
        step: String,
        percent: u8,
    },
    Done {
        op: String,
    },
    Error {
        op: String,
        message: String,
    },
}

/// Type de biquad d'une bande d'égalisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BandType {
    Peak,
    Lowshelf,
    Highshelf,
}

/// Bande d'égalisation paramétrique (un biquad).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EqBand {
    pub freq: f64,
    pub gain: f64,
    pub q: f64,
    #[serde(rename = "type")]
    pub band_type: BandType,
}

/// Réglages du compresseur (LV2, dégradable si absent).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CompressorSettings {
    pub threshold: f64,
    pub ratio: f64,
    pub attack: f64,
    pub release: f64,
}

/// Réglages de la chaîne de lecture (playback).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackSettings {
    pub eq_bands: Vec<EqBand>,
    pub hrtf_enabled: bool,
    pub hrtf_file: Option<String>,
    pub compressor: CompressorSettings,
    pub limiter_enabled: bool,
    pub master_gain: f64,
}

/// Réglages de la chaîne micro (capture).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MicSettings {
    pub rnnoise: bool,
    pub noise_gate_threshold: f64,
    pub eq_bands: Vec<EqBand>,
}

/// Clés de toggle des features (identiques des deux côtés).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FeatureKey {
    Eq,
    Autoeq,
    Hrtf,
    Compressor,
    Limiter,
    MicRnnoise,
    MicNoiseGate,
}

impl FeatureKey {
    /// Toutes les features, pour initialiser une map de toggles.
    pub const ALL: [FeatureKey; 7] = [
        FeatureKey::Eq,
        FeatureKey::Autoeq,
        FeatureKey::Hrtf,
        FeatureKey::Compressor,
        FeatureKey::Limiter,
        FeatureKey::MicRnnoise,
        FeatureKey::MicNoiseGate,
    ];
}

/// Profil complet sérialisable (fichier JSON).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub name: String,
    pub headphone: Option<String>,
    pub playback: PlaybackSettings,
    pub mic: MicSettings,
    pub toggles: HashMap<FeatureKey, bool>,
}

/// Périphérique audio exposé au front.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub description: String,
    pub is_default: bool,
}

/// Entrée de casque dans l'index AutoEQ.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoEqHeadphone {
    pub name: String,
    pub source: String,
    pub path: String,
}

/// Requête front → daemon (une ligne JSON).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    pub id: String,
    pub op: String,
    #[serde(default)]
    pub params: serde_json::Value,
}

/// Message daemon → front. `kind=progress` enveloppe un [`ProgressEvent`],
/// `kind=result` porte la réponse finale d'une requête.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DaemonMessage {
    Progress {
        id: String,
        #[serde(flatten)]
        event: ProgressEvent,
    },
    Result {
        id: String,
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        data: Option<serde_json::Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<String>,
    },
}

impl DaemonMessage {
    /// Construit une réponse finale de succès.
    pub fn ok(id: impl Into<String>, data: serde_json::Value) -> Self {
        DaemonMessage::Result {
            id: id.into(),
            ok: true,
            data: Some(data),
            error: None,
        }
    }

    /// Construit une réponse finale d'échec.
    pub fn err(id: impl Into<String>, error: impl Into<String>) -> Self {
        DaemonMessage::Result {
            id: id.into(),
            ok: false,
            data: None,
            error: Some(error.into()),
        }
    }
}

/// Map de toggles par défaut : toutes les features désactivées (passthrough propre,
/// aucun node LV2 chargé tant que l'utilisateur n'active rien).
pub fn default_toggles() -> HashMap<FeatureKey, bool> {
    FeatureKey::ALL.iter().map(|k| (*k, false)).collect()
}
