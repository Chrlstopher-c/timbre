//! `timbred` — daemon owner unique de l'état PipeWire de Timbre.

mod dispatch;
mod exec;
mod server;
mod shared;

use shared::Shared;
use timbre_core::profile;
use tracing::{error, info};
use tracing_subscriber::prelude::*;
use tracing_subscriber::{fmt, EnvFilter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init_tracing();
    info!("démarrage timbred");
    let shared = Shared::new();
    restore_persisted_state(&shared).await;

    // Crée le sink "Timbre Sink" dès le boot (passthrough si rien d'actif) pour qu'il
    // soit sélectionnable comme sortie système en permanence, pas seulement à l'apply.
    if let Err(e) = exec::rebuild_playback(&shared).await {
        error!(error = %e, "création du sink Timbre au démarrage échouée");
    } else {
        info!("sink 'Timbre Sink' prêt");
    }
    if let Err(e) = exec::rebuild_mic(&shared).await {
        error!(error = %e, "restauration source micro échouée");
    }

    let server = shared.clone();
    tokio::select! {
        r = server::run(server) => {
            if let Err(e) = r {
                error!(error = %e, "serveur arrêté sur erreur");
            }
        }
        _ = shutdown_signal() => info!("signal d'arrêt reçu"),
    }
    info!("déchargement des modules filter-chain");
    shared.unload_all().await;
    // Retire le socket pour ne pas laisser un fichier périmé (le prochain bind le
    // recrée, mais un socket résiduel pollue les diagnostics).
    let _ = std::fs::remove_file(timbre_core::socket_path());
    Ok(())
}

/// Restaure le dernier profil actif + device sélectionné (`app_state.json`),
/// pour ne pas repartir sur "Default"/aucun device à chaque redémarrage du
/// daemon (rebuild_playback/rebuild_mic dans `main` appliquent ensuite l'état).
async fn restore_persisted_state(shared: &Shared) {
    let persisted = profile::load_app_state();
    let mut state = shared.state.lock().await;
    if let Some(name) = &persisted.last_profile {
        match profile::load_profile(name) {
            Ok(loaded) => state.profile = loaded,
            Err(e) => error!(error = %e, %name, "profil persisté introuvable"),
        }
    }
    state.device = persisted.device;
}

/// Initialise tracing : stderr + fichier `logs/timbred.log` (reset au démarrage).
fn init_tracing() {
    let _ = std::fs::create_dir_all("logs");
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let base = tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer().with_writer(std::io::stderr));
    match std::fs::File::create("logs/timbred.log") {
        Ok(file) => {
            let make = move || -> Box<dyn std::io::Write> {
                match file.try_clone() {
                    Ok(f) => Box::new(f),
                    Err(_) => Box::new(std::io::stderr()),
                }
            };
            base.with(fmt::layer().with_ansi(false).with_writer(make))
                .init();
        }
        Err(_) => base.init(),
    }
}

/// Attend SIGINT ou SIGTERM pour un arrêt propre.
async fn shutdown_signal() {
    use tokio::signal::unix::{signal, SignalKind};
    match signal(SignalKind::terminate()).ok() {
        Some(mut term) => {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {},
                _ = term.recv() => {},
            }
        }
        None => {
            let _ = tokio::signal::ctrl_c().await;
        }
    }
}
