//! Graphe stéréo HRTF : EQ par canal + matrice de convolution binaurale 2×2.
//!
//! La matrice 4 convolvers (LL/LR/RL/RR) lit 4 canaux d'un HRIR `.wav` puis
//! somme via deux mixers. Le mapping canal→IR est une convention à confirmer
//! au runtime selon le set HRIR (SADIE II).

use serde_json::{json, Value};

use super::{builtin, eq, link_chain, ChainNode};
use crate::types::EqBand;

/// Parties assemblées d'un graphe explicite (inputs/outputs nommés).
pub struct GraphParts {
    pub nodes: Vec<Value>,
    pub links: Vec<Value>,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
}

/// Construit le graphe HRTF stéréo (EQ dupliqué L/R + convolution 2×2).
pub fn build(bands: &[EqBand], hrtf_file: &str) -> GraphParts {
    let left = channel_proc("in_l", bands, "eq_l");
    let right = channel_proc("in_r", bands, "eq_r");
    let convs = [
        builtin::convolver_node("conv_ll", hrtf_file, 0),
        builtin::convolver_node("conv_lr", hrtf_file, 1),
        builtin::convolver_node("conv_rl", hrtf_file, 2),
        builtin::convolver_node("conv_rr", hrtf_file, 3),
    ];
    let mix_l = builtin::mixer_node("mix_l");
    let mix_r = builtin::mixer_node("mix_r");

    let nodes = collect_nodes(&left, &right, &convs, &mix_l, &mix_r);
    let links = build_links(&left, &right);
    GraphParts {
        nodes,
        links,
        inputs: vec!["in_l:In".into(), "in_r:In".into()],
        outputs: vec!["mix_l:Out".into(), "mix_r:Out".into()],
    }
}

/// Chaîne d'un canal : splitter `copy` puis biquads EQ.
fn channel_proc(input: &str, bands: &[EqBand], prefix: &str) -> Vec<ChainNode> {
    let mut chain = vec![builtin::copy_node(input)];
    chain.extend(eq::eq_chain(bands, prefix));
    chain
}

fn collect_nodes(
    left: &[ChainNode],
    right: &[ChainNode],
    convs: &[ChainNode; 4],
    mix_l: &ChainNode,
    mix_r: &ChainNode,
) -> Vec<Value> {
    left.iter()
        .chain(right.iter())
        .chain(convs.iter())
        .chain([mix_l, mix_r])
        .map(|n| n.value.clone())
        .collect()
}

fn build_links(left: &[ChainNode], right: &[ChainNode]) -> Vec<Value> {
    let mut links = link_chain(left);
    links.extend(link_chain(right));
    let left_out = left.last().expect("canal gauche non vide");
    let right_out = right.last().expect("canal droit non vide");
    links.push(link(left_out, "conv_ll", "In"));
    links.push(link(left_out, "conv_lr", "In"));
    links.push(link(right_out, "conv_rl", "In"));
    links.push(link(right_out, "conv_rr", "In"));
    links.push(named_link("conv_ll", "Out", "mix_l", "In 1"));
    links.push(named_link("conv_rl", "Out", "mix_l", "In 2"));
    links.push(named_link("conv_lr", "Out", "mix_r", "In 1"));
    links.push(named_link("conv_rr", "Out", "mix_r", "In 2"));
    links
}

fn link(from: &ChainNode, to: &str, to_port: &str) -> Value {
    json!({ "output": format!("{}:{}", from.name, from.out_port),
            "input": format!("{to}:{to_port}") })
}

fn named_link(from: &str, from_port: &str, to: &str, to_port: &str) -> Value {
    json!({ "output": format!("{from}:{from_port}"), "input": format!("{to}:{to_port}") })
}
