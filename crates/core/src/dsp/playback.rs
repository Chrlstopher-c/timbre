//! Assemblage des chaînes playback (sink) et micro (source).

use serde_json::Value;

use super::{
    builtin, eq, graph_value, hrtf, link_chain, lv2, sink_args, source_args, BuildOptions,
    ChainNode, FilterChainConfig, MicOptions,
};
use crate::types::EqBand;

/// Construit la chaîne playback : graphe HRTF stéréo si HRIR fourni, sinon
/// chaîne EQ mono auto-dupliquée (+ compresseur/limiter LV2 si fournis).
pub fn build(opts: &BuildOptions) -> FilterChainConfig {
    let target = opts.output_target.as_deref();
    if let Some(file) = &opts.hrtf_file {
        let parts = hrtf::build(&opts.eq_bands, file);
        let graph = graph_value(
            &parts.nodes,
            &parts.links,
            Some((parts.inputs, parts.outputs)),
        );
        return sink_args("Timbre Sink", graph, target);
    }
    let chain = mono_playback_chain(opts);
    let nodes: Vec<Value> = chain.iter().map(|n| n.value.clone()).collect();
    let links = link_chain(&chain);
    // Inputs/outputs explicites : sans ça, les plugins LV2 à ports annexes
    // (sidechain, metering) cassent la détection auto des ports externes.
    let ports = chain_ports(&chain);
    sink_args("Timbre Sink", graph_value(&nodes, &links, ports), target)
}

/// Ports externes mono du graphe : entrée du 1er node, sortie du dernier.
fn chain_ports(chain: &[ChainNode]) -> Option<(Vec<String>, Vec<String>)> {
    let first = chain.first()?;
    let last = chain.last()?;
    let input = format!("{}:{}", first.name, first.in_port);
    let output = format!("{}:{}", last.name, last.out_port);
    Some((vec![input], vec![output]))
}

/// Chaîne mono playback : EQ (bandes existantes, gain neutralisé si `!eq_enabled`)
/// puis compresseur/limiter LV2 — toujours présents, neutralisés via leurs
/// controls si désactivés (cf. [`BuildOptions`]).
fn mono_playback_chain(opts: &BuildOptions) -> Vec<ChainNode> {
    let bands: Vec<EqBand> = if opts.eq_enabled {
        opts.eq_bands.clone()
    } else {
        opts.eq_bands
            .iter()
            .map(|b| EqBand { gain: 0.0, ..b.clone() })
            .collect()
    };
    let mut chain = eq::eq_chain(&bands, "eq_band");
    chain.push(lv2::compressor(&opts.lv2, &opts.compressor, opts.compressor_enabled));
    chain.push(lv2::limiter(&opts.lv2, opts.limiter_enabled));
    // Un node à sidechain en tête n'aurait pas de source pour l'alimenter :
    // on préfixe un `copy` pour qu'entrée principale et sidechain aient un parent.
    if chain[0].sidechain_port.is_some() {
        chain.insert(0, builtin::copy_node("sc_src"));
    }
    chain
}

/// Construit la chaîne micro mono : RNNoise → noise gate → EQ.
pub fn build_mic(opts: &MicOptions) -> FilterChainConfig {
    let mut chain: Vec<ChainNode> = Vec::new();
    if opts.rnnoise {
        chain.push(lv2::rnnoise(&opts.lv2));
    }
    if let Some(th) = opts.noise_gate_threshold {
        chain.push(lv2::noise_gate(&opts.lv2, th));
    }
    chain.extend(eq::eq_chain(&opts.eq_bands, "mic_eq"));
    if chain.is_empty() {
        chain.push(builtin::copy_node("mic_passthrough"));
    }
    let nodes: Vec<Value> = chain.iter().map(|n| n.value.clone()).collect();
    let links = link_chain(&chain);
    source_args("Timbre Mic", graph_value(&nodes, &links, None))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{BandType, EqBand};

    fn band() -> EqBand {
        EqBand {
            freq: 1000.0,
            gain: 3.0,
            q: 1.0,
            band_type: BandType::Peak,
        }
    }

    #[test]
    fn mono_chain_has_sink_node() {
        let opts = BuildOptions {
            eq_bands: vec![band()],
            ..Default::default()
        };
        let cfg = build(&opts);
        assert!(cfg.args.contains("timbre_sink"));
        assert!(cfg.args.contains("bq_peaking"));
    }

    #[test]
    fn default_chain_stays_neutral_but_always_present() {
        // Comp/limiter toujours dans la topologie (toggle = control à chaud,
        // jamais un rebuild) : neutralisés (ratio 1:1, enabled=0) par défaut.
        let cfg = build(&BuildOptions::default());
        assert!(cfg.args.contains("ZamComp"));
        assert!(cfg.args.contains("limiter_mono"));
        assert!(cfg.args.contains("\"rat\":1.0") || cfg.args.contains("\"rat\": 1.0"));
    }

    #[test]
    fn stacks_eq_comp_limiter_with_sidechain_symbols() {
        let opts = BuildOptions {
            eq_bands: vec![band()],
            eq_enabled: true,
            compressor: crate::types::CompressorSettings {
                threshold: -18.0,
                ratio: 4.0,
                attack: 10.0,
                release: 80.0,
            },
            compressor_enabled: true,
            limiter_enabled: true,
            ..Default::default()
        };
        let cfg = build(&opts);
        // Les deux LV2 cohabitent dans un seul filter-chain.
        assert!(cfg.args.contains("ZamComp"));
        assert!(cfg.args.contains("limiter_mono"));
        // Ports et sidechain référencés par symbol (jamais par Name lisible).
        assert!(cfg.args.contains("lv2_audio_in_1"));
        assert!(cfg.args.contains("lv2_sidechain_in"));
        assert!(!cfg.args.contains("Audio Input 1"));
    }

    #[test]
    fn compressor_first_gets_sidechain_source() {
        // Sans bande EQ, le compresseur (toujours présent) est en tête de
        // chaîne : un node `copy` alimente entrée + sidechain.
        let cfg = build(&BuildOptions::default());
        assert!(cfg.args.contains("sc_src"));
    }

    #[test]
    fn hrtf_builds_convolver_matrix() {
        let opts = BuildOptions {
            hrtf_file: Some("/tmp/hrir.wav".into()),
            ..Default::default()
        };
        let cfg = build(&opts);
        assert!(cfg.args.contains("convolver"));
        assert!(cfg.args.contains("conv_rr"));
    }
}
