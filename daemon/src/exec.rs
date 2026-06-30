//! Exécution des [`Action`] d'état vers PipeWire (rebuild, controls, volume).

use timbre_core::dsp::{self, SINK_NODE_NAME};
use timbre_core::pipewire;
use timbre_core::state::{db_to_linear, Action};
use timbre_core::Result;
use tracing::warn;

use crate::shared::Shared;

/// Applique une action issue d'une mutation d'état.
pub async fn apply_action(shared: &Shared, action: Action) -> Result<()> {
    match action {
        Action::Rebuild => rebuild_playback(shared).await,
        Action::Controls(updates) => {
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

/// Régénère et recharge la chaîne playback depuis l'état courant.
pub async fn rebuild_playback(shared: &Shared) -> Result<()> {
    let opts = shared.state.lock().await.build_options();
    let cfg = dsp::build_playback_chain(&opts);
    {
        let mut loaded = shared.loaded.lock().await;
        if let Some(m) = loaded.playback.as_mut() {
            let _ = m.unload().await;
        }
        let module = pipewire::load_filter_chain(&cfg.node_name, &cfg.args).await?;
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
