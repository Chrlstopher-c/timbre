//! Exécution des [`Action`] d'état vers PipeWire (rebuild, controls, volume).

use timbre_core::dsp::{self, BuildOptions, MIC_NODE_NAME, SINK_NODE_NAME};
use timbre_core::pipewire::{self, LoadedModule};
use timbre_core::state::{db_to_linear, Action};
use timbre_core::Result;
use tracing::{info, warn};

use crate::shared::Shared;

/// Applique une action issue d'une mutation d'état.
pub async fn apply_action(shared: &Shared, action: Action) -> Result<()> {
    match action {
        Action::Rebuild => rebuild_playback(shared).await,
        Action::RebuildMic => rebuild_mic(shared).await,
        Action::Controls(updates) => {
            // Attend un éventuel rebuild en cours : sans ça, un control à chaud
            // peut tomber dans la fenêtre où l'ancien node vient d'être unload
            // et le nouveau pas encore réenregistré côté PipeWire (échec
            // silencieux, valeur jamais appliquée avant le prochain rebuild).
            let _loaded = shared.loaded.lock().await;
            for u in updates {
                let port = dsp::control_name(&u.node, &u.port);
                if let Err(e) = pipewire::set_control(SINK_NODE_NAME, &port, u.value).await {
                    warn!(error = %e, %port, "set_control dégradé");
                }
            }
            Ok(())
        }
        Action::Volume(linear) => {
            if let Err(e) = pipewire::set_node_volume(SINK_NODE_NAME, linear).await {
                warn!(error = %e, "set volume dégradé");
            }
            Ok(())
        }
    }
}

/// Charge la chaîne demandée ; si le sink n'apparaît pas, dégrade vers EQ seul
/// puis passthrough. Retourne le module qui a effectivement produit le sink.
async fn load_with_fallback(opts: &BuildOptions) -> Result<LoadedModule> {
    let safe_eq = BuildOptions {
        eq_bands: opts.eq_bands.clone(),
        ..Default::default()
    };
    let attempts = [opts.clone(), safe_eq, BuildOptions::default()];
    let mut last: Option<LoadedModule> = None;
    for (i, attempt) in attempts.iter().enumerate() {
        let cfg = dsp::build_playback_chain(attempt);
        if let Some(mut prev) = last.take() {
            let _ = prev.unload().await;
        }
        let module = pipewire::load_filter_chain(&cfg.node_name, &cfg.args).await?;
        if pipewire::node_exists(SINK_NODE_NAME).await {
            if i > 0 {
                warn!(attempt = i, "chaîne demandée non chargée, fallback appliqué");
            }
            return Ok(module);
        }
        last = Some(module);
    }
    last.ok_or_else(|| {
        timbre_core::error::CoreError::PipeWire("aucune chaîne playback chargeable".into())
    })
}

/// Régénère et recharge la chaîne playback depuis l'état courant.
///
/// Garantie : on ne perd jamais le sink. Si la chaîne demandée échoue à
/// s'instancier (ex. combo LV2 non supporté), on retombe sur une chaîne sûre
/// (EQ builtin seul) puis sur un passthrough, pour préserver l'audio.
pub async fn rebuild_playback(shared: &Shared) -> Result<()> {
    let opts = shared.state.lock().await.build_options();
    {
        let mut loaded = shared.loaded.lock().await;
        if let Some(m) = loaded.playback.as_mut() {
            let _ = m.unload().await;
        }
        let module = load_with_fallback(&opts).await?;
        loaded.playback = Some(module);
    }
    // Device ciblé : on lie explicitement la sortie traitée au matériel choisi.
    let device = shared.state.lock().await.device.clone();
    if let Some(dev) = device {
        let output = format!("{SINK_NODE_NAME}.output");
        if let Err(e) = pipewire::link_output_to_device(&output, &dev).await {
            warn!(error = %e, "lien vers le device dégradé");
        }
    }
    let gain = shared.state.lock().await.profile.playback.master_gain;
    if let Err(e) = pipewire::set_node_volume(SINK_NODE_NAME, db_to_linear(gain)).await {
        warn!(error = %e, "application master gain dégradée");
    }
    Ok(())
}

/// Régénère la source micro virtuelle depuis l'état courant.
///
/// La source n'est exposée que si une feature micro (RNNoise ou noise gate) est
/// active : inutile de polluer la liste des sources avec un passthrough. Quand
/// tout est coupé, on décharge la source existante.
pub async fn rebuild_mic(shared: &Shared) -> Result<()> {
    let opts = shared.state.lock().await.mic_options();
    let active = opts.rnnoise || opts.noise_gate_threshold.is_some();
    let mut loaded = shared.loaded.lock().await;
    if let Some(m) = loaded.mic.as_mut() {
        let _ = m.unload().await;
    }
    loaded.mic = None;
    if !active {
        info!("aucune feature micro active : source micro non exposée");
        return Ok(());
    }
    let cfg = dsp::build_mic_chain(&opts);
    let module = pipewire::load_filter_chain(&cfg.node_name, &cfg.args).await?;
    if pipewire::node_exists(MIC_NODE_NAME).await {
        loaded.mic = Some(module);
    } else {
        warn!("source micro non instanciée (plugin LV2 indisponible ?)");
        let mut orphan = module;
        let _ = orphan.unload().await;
    }
    Ok(())
}
