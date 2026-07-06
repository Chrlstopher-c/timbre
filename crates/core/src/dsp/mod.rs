//! Génération de la configuration `module-filter-chain` de PipeWire.
//!
//! Produit la string d'arguments SPA/JSON passée à
//! `pw-cli load-module libpipewire-module-filter-chain`. EQ + HRTF en nodes
//! builtin (validable maintenant) ; compresseur/limiter/RNNoise en nodes LV2
//! optionnels, omis sans panic si indisponibles.

mod builtin;
mod eq;
mod hrtf;
mod lv2;
mod playback;

use serde_json::{json, Value};

use crate::types::{CompressorSettings, EqBand};

pub use lv2::Lv2Uris;

/// Nom du node sink virtuel exposé par la filter-chain.
pub const SINK_NODE_NAME: &str = "timbre_sink";
/// Nom du node source virtuel pour la chaîne micro.
pub const MIC_NODE_NAME: &str = "timbre_mic_source";

/// Un maillon de la chaîne : valeur JSON du node + ses ports d'entrée/sortie.
#[derive(Debug, Clone)]
pub struct ChainNode {
    pub name: String,
    pub value: Value,
    pub in_port: String,
    pub out_port: String,
    /// Port audio sidechain à alimenter (zam ZamComp/ZamGate). S'il reste
    /// non connecté en milieu de chaîne, `module-filter-chain` refuse le graphe.
    pub sidechain_port: Option<String>,
}

/// Options de construction de la chaîne playback.
///
/// EQ/compresseur/limiter sont désormais **toujours** présents dans la
/// topologie dès qu'ils ont une raison d'exister (bandes non vides ; nodes
/// comp/limiter systématiques) : activer/désactiver une feature ne doit pas
/// démonter le sink (coupe le son, met en pause les lecteurs comme Spotify).
/// Les booléens `*_enabled` pilotent uniquement la valeur *initiale* des
/// controls (gain neutre / ratio 1:1 / limiter désactivé) — le toggle
/// runtime passe ensuite par une mise à jour de control à chaud, pas un rebuild.
#[derive(Debug, Clone, Default)]
pub struct BuildOptions {
    pub eq_bands: Vec<EqBand>,
    pub eq_enabled: bool,
    /// Chemin HRIR `.wav` ; `Some` active le graphe stéréo HRTF.
    pub hrtf_file: Option<String>,
    pub compressor: CompressorSettings,
    pub compressor_enabled: bool,
    pub limiter_enabled: bool,
    /// `node.name` du device matériel cible ; `None` = suit le sink par défaut.
    pub output_target: Option<String>,
    pub lv2: Lv2Uris,
}

/// Options de construction de la chaîne micro.
#[derive(Debug, Clone, Default)]
pub struct MicOptions {
    pub eq_bands: Vec<EqBand>,
    pub rnnoise: bool,
    pub noise_gate_threshold: Option<f64>,
    pub lv2: Lv2Uris,
}

/// Config de filter-chain prête à charger.
#[derive(Debug, Clone)]
pub struct FilterChainConfig {
    /// Arguments SPA/JSON pour `pw-cli load-module`.
    pub args: String,
    /// Nom du node principal (sink ou source).
    pub node_name: String,
}

/// Construit la chaîne playback (sink virtuel « Timbre Sink »).
pub fn build_playback_chain(opts: &BuildOptions) -> FilterChainConfig {
    playback::build(opts)
}

/// Construit la chaîne micro (source virtuelle « Timbre Mic »).
pub fn build_mic_chain(opts: &MicOptions) -> FilterChainConfig {
    playback::build_mic(opts)
}

/// Nom du node d'une bande EQ playback (chaîne mono auto-dupliquée).
pub fn eq_band_node(index: usize) -> String {
    format!("eq_band_{index}")
}

/// Nom de control pour une mise à jour à chaud (`node:Port`).
pub fn control_name(node: &str, port: &str) -> String {
    format!("{node}:{port}")
}

/// Sérialise un graphe (nodes + links + inputs/outputs optionnels) en `filter.graph`.
fn graph_value(
    nodes: &[Value],
    links: &[Value],
    ports: Option<(Vec<String>, Vec<String>)>,
) -> Value {
    let mut graph = json!({ "nodes": nodes, "links": links });
    if let Some((inputs, outputs)) = ports {
        graph["inputs"] = json!(inputs);
        graph["outputs"] = json!(outputs);
    }
    graph
}

/// Enveloppe un `filter.graph` dans les arguments complets du module (sink).
///
/// `target` = `node.name` du device matériel vers lequel router la sortie traitée.
/// Avec une cible explicite, la sortie y est liée directement (sinon elle suit le
/// sink par défaut, ce qui peut router vers un autre sink virtuel).
fn sink_args(description: &str, graph: Value, target: Option<&str>) -> FilterChainConfig {
    let mut playback = json!({
        "node.name": format!("{SINK_NODE_NAME}.output"),
        "audio.channels": 2,
        "audio.position": ["FL", "FR"]
    });
    match target {
        // Cible explicite : on coupe l'autoconnect (sinon wireplumber peut router
        // vers un autre sink virtuel comme EasyEffects) et on lie nous-mêmes.
        Some(node) => {
            playback["target.object"] = json!(node);
            playback["node.passive"] = json!(false);
            playback["node.autoconnect"] = json!(false);
        }
        None => playback["node.passive"] = json!(true),
    }
    let args = json!({
        "node.description": description,
        "media.name": description,
        "filter.graph": graph,
        "audio.channels": 2,
        "audio.position": ["FL", "FR"],
        "capture.props": {
            "node.name": SINK_NODE_NAME,
            "media.class": "Audio/Sink",
            "audio.channels": 2,
            "audio.position": ["FL", "FR"]
        },
        "playback.props": playback
    });
    FilterChainConfig {
        args: args.to_string(),
        node_name: SINK_NODE_NAME.into(),
    }
}

/// Enveloppe un `filter.graph` mono dans les arguments d'une source (micro).
fn source_args(description: &str, graph: Value) -> FilterChainConfig {
    let args = json!({
        "node.description": description,
        "media.name": description,
        "filter.graph": graph,
        "audio.channels": 1,
        "audio.position": ["MONO"],
        "capture.props": {
            "node.name": format!("{MIC_NODE_NAME}.input"),
            "node.passive": true,
            "audio.channels": 1,
            "audio.position": ["MONO"]
        },
        "playback.props": {
            "node.name": MIC_NODE_NAME,
            "media.class": "Audio/Source",
            "audio.channels": 1,
            "audio.position": ["MONO"]
        }
    });
    FilterChainConfig {
        args: args.to_string(),
        node_name: MIC_NODE_NAME.into(),
    }
}

/// Construit les liens reliant séquentiellement une chaîne de nodes.
///
/// En plus des liens audio principaux, chaque node portant un `sidechain_port`
/// voit ce port alimenté par la même source que son entrée principale (la sortie
/// du node précédent). Sans ça, le sidechain audio reste un input interne non
/// connecté en milieu de chaîne et `module-filter-chain` rejette tout le graphe.
fn link_chain(chain: &[ChainNode]) -> Vec<Value> {
    let mut links: Vec<Value> = chain
        .windows(2)
        .map(|w| {
            json!({
                "output": format!("{}:{}", w[0].name, w[0].out_port),
                "input": format!("{}:{}", w[1].name, w[1].in_port),
            })
        })
        .collect();
    for (i, node) in chain.iter().enumerate() {
        let prev = match i.checked_sub(1) {
            Some(p) => &chain[p],
            None => continue, // 1er node sans prédécesseur : pas de source à router
        };
        if let Some(sc) = &node.sidechain_port {
            links.push(json!({
                "output": format!("{}:{}", prev.name, prev.out_port),
                "input": format!("{}:{}", node.name, sc),
            }));
        }
    }
    links
}
