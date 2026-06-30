//! Index des casques AutoEQ (repo jaakkopasanen/AutoEq) : fetch, cache disque,
//! recherche fuzzy, et récupération du contenu d'un ParametricEQ.txt.

use std::path::PathBuf;

use serde::Deserialize;
use tracing::{info, warn};

use crate::error::{CoreError, Result};
use crate::types::AutoEqHeadphone;

const TREE_URL: &str =
    "https://api.github.com/repos/jaakkopasanen/AutoEq/git/trees/master?recursive=1";
const RAW_BASE: &str = "https://raw.githubusercontent.com/jaakkopasanen/AutoEq/master/";
const USER_AGENT: &str = "timbre/0.1";
const SUFFIX: &str = " ParametricEQ.txt";

#[derive(Debug, Deserialize)]
struct GitTree {
    tree: Vec<GitTreeEntry>,
    #[serde(default)]
    truncated: bool,
}

#[derive(Debug, Deserialize)]
struct GitTreeEntry {
    path: String,
}

/// Répertoire de cache `~/.cache/timbre/`.
fn cache_dir() -> Result<PathBuf> {
    let base = dirs::cache_dir().ok_or_else(|| CoreError::NotFound("cache dir".into()))?;
    Ok(base.join("timbre"))
}

fn cache_file() -> Result<PathBuf> {
    Ok(cache_dir()?.join("autoeq_index.json"))
}

/// Charge l'index depuis le cache disque s'il existe.
fn load_cached() -> Result<Vec<AutoEqHeadphone>> {
    let path = cache_file()?;
    let raw = std::fs::read_to_string(&path)?;
    let list = serde_json::from_str(&raw)?;
    Ok(list)
}

/// Persiste l'index sur disque (best-effort, log warn en cas d'échec).
fn save_cache(list: &[AutoEqHeadphone]) {
    if let Err(e) = write_cache(list) {
        warn!(error = %e, "échec écriture cache AutoEQ");
    }
}

fn write_cache(list: &[AutoEqHeadphone]) -> Result<()> {
    let dir = cache_dir()?;
    std::fs::create_dir_all(&dir)?;
    let raw = serde_json::to_string(list)?;
    std::fs::write(cache_file()?, raw)?;
    Ok(())
}

/// Construit une entrée casque depuis un chemin de ParametricEQ.txt du repo.
fn entry_from_path(path: &str) -> Option<AutoEqHeadphone> {
    let file = path.rsplit('/').next()?;
    let name = file.strip_suffix(SUFFIX)?.to_string();
    let source = path.split('/').nth(1).unwrap_or("unknown").to_string();
    Some(AutoEqHeadphone {
        name,
        source,
        path: path.to_string(),
    })
}

/// Télécharge l'arbre git et en extrait la liste des casques.
async fn fetch_index() -> Result<Vec<AutoEqHeadphone>> {
    info!("fetch index AutoEQ");
    let client = reqwest::Client::builder().user_agent(USER_AGENT).build()?;
    let tree: GitTree = client
        .get(TREE_URL)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    if tree.truncated {
        warn!("arbre AutoEQ tronqué par l'API GitHub, index partiel");
    }
    let list: Vec<AutoEqHeadphone> = tree
        .tree
        .into_iter()
        .filter(|e| e.path.ends_with(SUFFIX))
        .filter_map(|e| entry_from_path(&e.path))
        .collect();
    if list.is_empty() {
        return Err(CoreError::Parse("index AutoEQ vide".into()));
    }
    Ok(list)
}

/// Retourne l'index AutoEQ : réseau si possible, sinon cache disque.
/// `force_refresh` ignore le cache et force le fetch réseau.
pub async fn load_index(force_refresh: bool) -> Result<Vec<AutoEqHeadphone>> {
    if !force_refresh {
        if let Ok(cached) = load_cached() {
            info!(count = cached.len(), "index AutoEQ chargé depuis le cache");
            return Ok(cached);
        }
    }
    match fetch_index().await {
        Ok(list) => {
            save_cache(&list);
            Ok(list)
        }
        Err(e) => {
            warn!(error = %e, "fetch AutoEQ échoué, repli sur cache");
            load_cached().map_err(|_| CoreError::Offline(format!("AutoEQ indisponible: {e}")))
        }
    }
}

/// Recherche fuzzy par nom dans l'index (case-insensitive, scoring par tokens).
pub fn search(index: &[AutoEqHeadphone], query: &str) -> Vec<AutoEqHeadphone> {
    let tokens: Vec<String> = query
        .to_lowercase()
        .split_whitespace()
        .map(String::from)
        .collect();
    if tokens.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(i32, &AutoEqHeadphone)> = index
        .iter()
        .filter_map(|hp| score(hp, &tokens).map(|s| (s, hp)))
        .collect();
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.name.len().cmp(&b.1.name.len()))
    });
    scored
        .into_iter()
        .take(50)
        .map(|(_, hp)| hp.clone())
        .collect()
}

/// Score un casque : tous les tokens doivent matcher, bonus si match exact.
fn score(hp: &AutoEqHeadphone, tokens: &[String]) -> Option<i32> {
    let name = hp.name.to_lowercase();
    if !tokens.iter().all(|t| name.contains(t.as_str())) {
        return None;
    }
    let mut s = 100;
    if name == tokens.join(" ") {
        s += 50;
    }
    s -= (name.len() as i32 - tokens.iter().map(|t| t.len() as i32).sum::<i32>()).max(0);
    Some(s)
}

/// Récupère le contenu brut d'un ParametricEQ.txt à partir de son chemin repo.
pub async fn fetch_parametric_eq(path: &str) -> Result<String> {
    let url = format!("{RAW_BASE}{}", path.replace(' ', "%20"));
    info!(%url, "fetch ParametricEQ");
    let client = reqwest::Client::builder().user_agent(USER_AGENT).build()?;
    let body = client
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<AutoEqHeadphone> {
        vec![
            entry_from_path(
                "results/oratory1990/over-ear/Sennheiser HD 600/Sennheiser HD 600 ParametricEQ.txt",
            )
            .unwrap(),
            entry_from_path(
                "results/crinacle/in-ear/Moondrop Blessing 2/Moondrop Blessing 2 ParametricEQ.txt",
            )
            .unwrap(),
        ]
    }

    #[test]
    fn parses_path() {
        let e = &sample()[0];
        assert_eq!(e.name, "Sennheiser HD 600");
        assert_eq!(e.source, "oratory1990");
    }

    #[test]
    fn search_matches_tokens() {
        let res = search(&sample(), "hd 600");
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].name, "Sennheiser HD 600");
    }

    #[test]
    fn search_empty_query() {
        assert!(search(&sample(), "   ").is_empty());
    }
}
