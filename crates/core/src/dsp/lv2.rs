//! Nodes LV2 optionnels (compresseur / limiter / RNNoise / noise gate).
//!
//! Les URIs et noms de ports par défaut ciblent zam-plugins et
//! noise-suppression-for-voice. Ils sont configurables via [`Lv2Uris`] et
//! restent un point d'intégration à valider au runtime (le node est omis,
//! jamais chargé en dur, si le plugin est absent).

use serde_json::json;

use super::ChainNode;
use crate::types::CompressorSettings;

/// URIs LV2 des plugins optionnels (surchargables).
#[derive(Debug, Clone)]
pub struct Lv2Uris {
    pub compressor: String,
    pub limiter: String,
    pub rnnoise: String,
    pub noise_gate: String,
}

impl Default for Lv2Uris {
    fn default() -> Self {
        Self {
            // Variantes MONO (la chaîne playback est mono auto-dupliquée).
            compressor: "urn:zamaudio:ZamComp".into(),
            limiter: "http://lsp-plug.in/plugins/lv2/limiter_mono".into(),
            rnnoise: "https://github.com/werman/noise-suppression-for-voice#mono".into(),
            noise_gate: "urn:zamaudio:ZamGate".into(),
        }
    }
}

/// Node LV2 mono (1 in / 1 out). PipeWire `filter.graph` référence les ports ET
/// les contrôles LV2 par leur **symbol** (ex. `lv2_audio_in_1`, `thr`), jamais par
/// leur Name lisible — d'où l'usage systématique des symbols ici.
fn lv2_node(
    name: &str,
    uri: &str,
    in_port: &str,
    out_port: &str,
    control: serde_json::Value,
    sidechain_port: Option<&str>,
) -> ChainNode {
    let mut value = json!({
        "type": "lv2",
        "name": name,
        "plugin": uri,
        "label": uri
    });
    if !control.is_null() {
        value["control"] = control;
    }
    ChainNode {
        name: name.into(),
        value,
        in_port: in_port.into(),
        out_port: out_port.into(),
        sidechain_port: sidechain_port.map(str::to_owned),
    }
}

/// Node compresseur LV2 (ZamComp mono). Symbols : thr/rat/att/rel.
///
/// `enabled=false` force `rat=1.0` (ratio 1:1, aucune compression quel que
/// soit le seuil) : ZamComp n'a pas de port bypass propre, le ratio unitaire
/// en tient lieu — control à chaud, sans démonter le node.
pub fn compressor(uris: &Lv2Uris, s: &CompressorSettings, enabled: bool) -> ChainNode {
    let ratio = if enabled { s.ratio } else { 1.0 };
    let control = json!({
        "thr": s.threshold,
        "rat": ratio,
        "att": s.attack,
        "rel": s.release
    });
    lv2_node(
        "comp",
        &uris.compressor,
        "lv2_audio_in_1",
        "lv2_audio_out_1",
        control,
        Some("lv2_sidechain_in"),
    )
}

/// Node limiter LV2 (lsp limiter_mono, réglages par défaut = brickwall).
/// Pas de port audio sidechain → aucun lien annexe requis. Port standard LSP
/// `enabled` (0/1) : vrai bypass, pas d'approximation par les paramètres.
pub fn limiter(uris: &Lv2Uris, enabled: bool) -> ChainNode {
    let control = json!({ "enabled": if enabled { 1.0 } else { 0.0 } });
    lv2_node("limiter", &uris.limiter, "in", "out", control, None)
}

/// Node RNNoise (réduction de bruit micro). Contrôle laissé par défaut.
pub fn rnnoise(uris: &Lv2Uris) -> ChainNode {
    lv2_node("rnnoise", &uris.rnnoise, "audio_in_1", "audio_out_1", json!(null), None)
}

/// Node noise gate micro (ZamGate mono, port audio sidechain à alimenter).
pub fn noise_gate(uris: &Lv2Uris, threshold_db: f64) -> ChainNode {
    lv2_node(
        "gate",
        &uris.noise_gate,
        "lv2_audio_in_1",
        "lv2_audio_out_1",
        json!({ "thr": threshold_db }),
        Some("lv2_sidechain_in"),
    )
}
