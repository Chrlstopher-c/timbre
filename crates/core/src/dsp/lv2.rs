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
            compressor: "http://zamaudio.com/lv2/zamcomp".into(),
            limiter: "http://zamaudio.com/lv2/zamlimiter".into(),
            rnnoise: "https://github.com/werman/noise-suppression-for-voice#mono".into(),
            noise_gate: "http://zamaudio.com/lv2/zamgate".into(),
        }
    }
}

const IN_PORT: &str = "Audio Input 1";
const OUT_PORT: &str = "Audio Output 1";

/// Node LV2 mono générique (1 in / 1 out) avec ports audio nommés zam-style.
fn lv2_node(name: &str, uri: &str, control: serde_json::Value) -> ChainNode {
    let value = json!({
        "type": "lv2",
        "name": name,
        "plugin": uri,
        "label": uri,
        "control": control
    });
    ChainNode {
        name: name.into(),
        value,
        in_port: IN_PORT.into(),
        out_port: OUT_PORT.into(),
    }
}

/// Node compresseur LV2.
pub fn compressor(uris: &Lv2Uris, s: &CompressorSettings) -> ChainNode {
    let control = json!({
        "Threshold": s.threshold,
        "Ratio": s.ratio,
        "Attack": s.attack,
        "Release": s.release
    });
    lv2_node("comp", &uris.compressor, control)
}

/// Node limiter LV2.
pub fn limiter(uris: &Lv2Uris) -> ChainNode {
    lv2_node("limiter", &uris.limiter, json!({ "Limit": -1.0 }))
}

/// Node RNNoise (réduction de bruit micro).
pub fn rnnoise(uris: &Lv2Uris) -> ChainNode {
    lv2_node(
        "rnnoise",
        &uris.rnnoise,
        json!({ "VAD Threshold (%)": 50.0 }),
    )
}

/// Node noise gate micro.
pub fn noise_gate(uris: &Lv2Uris, threshold_db: f64) -> ChainNode {
    lv2_node(
        "gate",
        &uris.noise_gate,
        json!({ "Threshold": threshold_db }),
    )
}
