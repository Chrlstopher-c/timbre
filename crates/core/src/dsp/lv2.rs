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

/// Node LV2 mono (1 in / 1 out). Les noms de ports audio diffèrent par plugin
/// (zam : « Audio Input 1 » ; rnnoise : « Audio In 1 » ; lsp : « Input »).
fn lv2_node(
    name: &str,
    uri: &str,
    in_port: &str,
    out_port: &str,
    control: serde_json::Value,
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
    }
}

/// Node compresseur LV2 (ZamComp mono).
pub fn compressor(uris: &Lv2Uris, s: &CompressorSettings) -> ChainNode {
    let control = json!({
        "Threshold": s.threshold,
        "Ratio": s.ratio,
        "Attack": s.attack,
        "Release": s.release
    });
    lv2_node("comp", &uris.compressor, "Audio Input 1", "Audio Output 1", control)
}

/// Node limiter LV2 (lsp limiter_mono, réglages par défaut = brickwall).
pub fn limiter(uris: &Lv2Uris) -> ChainNode {
    lv2_node("limiter", &uris.limiter, "Input", "Output", json!(null))
}

/// Node RNNoise (réduction de bruit micro). Contrôle laissé par défaut.
pub fn rnnoise(uris: &Lv2Uris) -> ChainNode {
    lv2_node("rnnoise", &uris.rnnoise, "Audio In 1", "Audio Out 1", json!(null))
}

/// Node noise gate micro (ZamGate mono).
pub fn noise_gate(uris: &Lv2Uris, threshold_db: f64) -> ChainNode {
    lv2_node(
        "gate",
        &uris.noise_gate,
        "Audio Input 1",
        "Audio Output 1",
        json!({ "Threshold": threshold_db }),
    )
}
