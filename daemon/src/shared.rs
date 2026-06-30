//! État partagé entre les connexions du daemon.

use std::sync::Arc;

use timbre_core::pipewire::LoadedModule;
use timbre_core::state::AppState;
use tokio::sync::Mutex;

/// Modules filter-chain actuellement chargés.
#[derive(Debug, Default)]
pub struct Loaded {
    pub playback: Option<LoadedModule>,
    pub mic: Option<LoadedModule>,
}

/// Handle partagé (clonable) vers l'état applicatif et les modules chargés.
#[derive(Clone)]
pub struct Shared {
    pub state: Arc<Mutex<AppState>>,
    pub loaded: Arc<Mutex<Loaded>>,
}

impl Shared {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(AppState::default())),
            loaded: Arc::new(Mutex::new(Loaded::default())),
        }
    }

    /// Décharge tous les modules chargés (arrêt propre).
    pub async fn unload_all(&self) {
        let mut loaded = self.loaded.lock().await;
        if let Some(m) = loaded.playback.as_mut() {
            let _ = m.unload().await;
        }
        if let Some(m) = loaded.mic.as_mut() {
            let _ = m.unload().await;
        }
        loaded.playback = None;
        loaded.mic = None;
    }
}
