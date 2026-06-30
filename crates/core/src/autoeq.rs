//! Parsing d'un fichier `ParametricEQ.txt` AutoEQ → préampli + bandes biquad.
//!
//! Format AutoEQ :
//! ```text
//! Preamp: -6.8 dB
//! Filter 1: ON PK Fc 105 Hz Gain 1.5 dB Q 0.7
//! Filter 2: ON LSC Fc 105 Hz Gain 5.5 dB Q 0.7
//! ```

use crate::error::{CoreError, Result};
use crate::types::{BandType, EqBand};

/// Résultat du parsing d'un ParametricEQ.txt.
#[derive(Debug, Clone, PartialEq)]
pub struct ParametricEq {
    /// Préampli global en dB (à reporter sur le master gain).
    pub preamp_db: f64,
    pub bands: Vec<EqBand>,
}

/// Parse le contenu d'un fichier ParametricEQ.txt AutoEQ.
pub fn parse_parametric_eq(content: &str) -> Result<ParametricEq> {
    let mut preamp_db = 0.0;
    let mut bands = Vec::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("Preamp:") {
            preamp_db = parse_db(rest)?;
        } else if line.starts_with("Filter") {
            if let Some(band) = parse_filter_line(line)? {
                bands.push(band);
            }
        }
    }
    if bands.is_empty() {
        return Err(CoreError::Parse(
            "aucune bande valide dans le ParametricEQ".into(),
        ));
    }
    Ok(ParametricEq { preamp_db, bands })
}

/// Extrait la valeur dB d'un fragment du type ` -6.8 dB`.
fn parse_db(fragment: &str) -> Result<f64> {
    let token = fragment
        .split_whitespace()
        .next()
        .ok_or_else(|| miss("Preamp"))?;
    token
        .parse::<f64>()
        .map_err(|e| CoreError::Parse(format!("Preamp invalide: {e}")))
}

/// Parse une ligne `Filter N: ON PK Fc 105 Hz Gain 1.5 dB Q 0.7`.
/// Retourne `None` si le filtre est désactivé (OFF).
fn parse_filter_line(line: &str) -> Result<Option<EqBand>> {
    let body = line.split_once(':').map(|(_, b)| b.trim()).unwrap_or(line);
    let tokens: Vec<&str> = body.split_whitespace().collect();
    if tokens
        .first()
        .map(|s| s.eq_ignore_ascii_case("OFF"))
        .unwrap_or(false)
    {
        return Ok(None);
    }
    let band_type = parse_band_type(tokens.get(1).copied().ok_or_else(|| miss("type"))?)?;
    let freq = value_after(&tokens, "Fc")?;
    let gain = value_after(&tokens, "Gain")?;
    let q = value_after(&tokens, "Q").unwrap_or(0.707);
    Ok(Some(EqBand {
        freq,
        gain,
        q,
        band_type,
    }))
}

/// Convertit le code de type AutoEQ en [`BandType`].
fn parse_band_type(code: &str) -> Result<BandType> {
    match code.to_ascii_uppercase().as_str() {
        "PK" | "PEQ" => Ok(BandType::Peak),
        "LS" | "LSC" | "LSQ" => Ok(BandType::Lowshelf),
        "HS" | "HSC" | "HSQ" => Ok(BandType::Highshelf),
        other => Err(CoreError::Parse(format!("type de filtre inconnu: {other}"))),
    }
}

/// Lit la valeur numérique qui suit un mot-clé (`Fc`, `Gain`, `Q`).
fn value_after(tokens: &[&str], key: &str) -> Result<f64> {
    let idx = tokens
        .iter()
        .position(|t| t.eq_ignore_ascii_case(key))
        .ok_or_else(|| miss(key))?;
    let raw = tokens.get(idx + 1).ok_or_else(|| miss(key))?;
    raw.parse::<f64>()
        .map_err(|e| CoreError::Parse(format!("{key} invalide: {e}")))
}

fn miss(key: &str) -> CoreError {
    CoreError::Parse(format!("champ manquant: {key}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "Preamp: -6.8 dB\n\
Filter 1: ON PK Fc 105 Hz Gain 1.5 dB Q 0.70\n\
Filter 2: ON LSC Fc 105 Hz Gain 5.5 dB Q 0.70\n\
Filter 3: ON HSC Fc 10000 Hz Gain -2.0 dB Q 0.70\n\
Filter 4: OFF PK Fc 200 Hz Gain 0.0 dB Q 1.0\n";

    #[test]
    fn parses_preamp_and_bands() {
        let parsed = parse_parametric_eq(SAMPLE).expect("parse");
        assert_eq!(parsed.preamp_db, -6.8);
        assert_eq!(parsed.bands.len(), 3, "le filtre OFF doit être ignoré");
    }

    #[test]
    fn maps_band_types() {
        let parsed = parse_parametric_eq(SAMPLE).expect("parse");
        assert_eq!(parsed.bands[0].band_type, BandType::Peak);
        assert_eq!(parsed.bands[1].band_type, BandType::Lowshelf);
        assert_eq!(parsed.bands[2].band_type, BandType::Highshelf);
    }

    #[test]
    fn extracts_values() {
        let parsed = parse_parametric_eq(SAMPLE).expect("parse");
        let b = &parsed.bands[0];
        assert_eq!(b.freq, 105.0);
        assert_eq!(b.gain, 1.5);
        assert_eq!(b.q, 0.70);
    }

    #[test]
    fn empty_is_error() {
        assert!(parse_parametric_eq("Preamp: 0 dB\n").is_err());
    }
}
