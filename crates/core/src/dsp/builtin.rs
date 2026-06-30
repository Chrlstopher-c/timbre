//! Constructeurs de nodes builtin du `module-filter-chain` (biquads, copy,
//! convolver, mixer).

use serde_json::json;

use super::ChainNode;
use crate::types::{BandType, EqBand};

/// Label builtin du biquad correspondant au type de bande.
fn bq_label(t: BandType) -> &'static str {
    match t {
        BandType::Peak => "bq_peaking",
        BandType::Lowshelf => "bq_lowshelf",
        BandType::Highshelf => "bq_highshelf",
    }
}

/// Node biquad builtin (`bq_peaking`/`bq_lowshelf`/`bq_highshelf`).
pub fn bq_node(name: &str, band: &EqBand) -> ChainNode {
    let value = json!({
        "type": "builtin",
        "name": name,
        "label": bq_label(band.band_type),
        "control": { "Freq": band.freq, "Q": band.q, "Gain": band.gain }
    });
    ChainNode {
        name: name.into(),
        value,
        in_port: "In".into(),
        out_port: "Out".into(),
        sidechain_port: None,
    }
}

/// Node passthrough builtin (`copy`) — sink valide sans traitement.
pub fn copy_node(name: &str) -> ChainNode {
    let value = json!({ "type": "builtin", "name": name, "label": "copy" });
    ChainNode {
        name: name.into(),
        value,
        in_port: "In".into(),
        out_port: "Out".into(),
        sidechain_port: None,
    }
}

/// Node convolver builtin chargé avec un canal d'un HRIR `.wav`.
pub fn convolver_node(name: &str, file: &str, channel: u8) -> ChainNode {
    let value = json!({
        "type": "builtin",
        "name": name,
        "label": "convolver",
        "config": { "filename": file, "channel": channel }
    });
    ChainNode {
        name: name.into(),
        value,
        in_port: "In".into(),
        out_port: "Out".into(),
        sidechain_port: None,
    }
}

/// Node mixer builtin (somme de plusieurs entrées `In N` vers `Out`).
pub fn mixer_node(name: &str) -> ChainNode {
    let value = json!({ "type": "builtin", "name": name, "label": "mixer" });
    ChainNode {
        name: name.into(),
        value,
        in_port: "In 1".into(),
        out_port: "Out".into(),
        sidechain_port: None,
    }
}
