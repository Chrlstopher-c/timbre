//! Résolution du chemin de socket Unix partagé daemon ↔ client.

use std::path::PathBuf;

/// Chemin du socket : `$XDG_RUNTIME_DIR/timbre.sock`, sinon `/tmp/timbre.sock`.
pub fn socket_path() -> PathBuf {
    match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir).join("timbre.sock"),
        _ => PathBuf::from("/tmp/timbre.sock"),
    }
}
