//! Construction d'un segment de chaîne EQ (suite de biquads) depuis des bandes.

use super::{builtin, ChainNode};
use crate::types::EqBand;

/// Construit la chaîne de biquads pour des bandes, préfixée par `prefix`.
/// Retourne une chaîne vide si aucune bande (l'appelant gère le passthrough).
pub fn eq_chain(bands: &[EqBand], prefix: &str) -> Vec<ChainNode> {
    bands
        .iter()
        .enumerate()
        .map(|(i, band)| builtin::bq_node(&format!("{prefix}_{i}"), band))
        .collect()
}
