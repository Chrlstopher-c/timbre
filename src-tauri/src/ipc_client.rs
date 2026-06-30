//! Client tokio du socket daemon : envoie une requête, relaie les
//! `ProgressEvent` vers la webview, retourne la donnée finale.

use serde_json::Value;
use tauri::{AppHandle, Emitter};
use timbre_core::socket_path;
use timbre_core::types::{ProgressEvent, Request};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

const PROGRESS_EVENT: &str = "timbre://progress";

/// Envoie une requête au daemon et retourne la donnée de la réponse finale.
/// Chaque `ProgressEvent` reçu est ré-émis vers la webview.
pub async fn send_request(app: &AppHandle, op: &str, params: Value) -> Result<Value, String> {
    let id = uuid::Uuid::new_v4().to_string();
    let req = Request {
        id: id.clone(),
        op: op.to_string(),
        params,
    };
    let mut stream = UnixStream::connect(socket_path())
        .await
        .map_err(|e| format!("connexion daemon: {e}"))?;
    write_request(&mut stream, &req).await?;
    read_until_result(app, stream, &id).await
}

async fn write_request(stream: &mut UnixStream, req: &Request) -> Result<(), String> {
    let mut line = serde_json::to_string(req).map_err(|e| e.to_string())?;
    line.push('\n');
    stream
        .write_all(line.as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    stream.flush().await.map_err(|e| e.to_string())
}

async fn read_until_result(app: &AppHandle, stream: UnixStream, id: &str) -> Result<Value, String> {
    let (reader, _writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    while let Some(line) = lines.next_line().await.map_err(|e| e.to_string())? {
        let value: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };
        match value.get("kind").and_then(|k| k.as_str()) {
            Some("progress") => emit_progress(app, &value),
            Some("result") if value.get("id").and_then(|i| i.as_str()) == Some(id) => {
                return finalize(&value);
            }
            _ => {}
        }
    }
    Err("flux daemon interrompu".into())
}

fn emit_progress(app: &AppHandle, value: &Value) {
    if let Ok(event) = serde_json::from_value::<ProgressEvent>(value.clone()) {
        let _ = app.emit(PROGRESS_EVENT, event);
    }
}

fn finalize(value: &Value) -> Result<Value, String> {
    if value.get("ok").and_then(|o| o.as_bool()) == Some(true) {
        return Ok(value.get("data").cloned().unwrap_or(Value::Null));
    }
    Err(value
        .get("error")
        .and_then(|e| e.as_str())
        .unwrap_or("erreur daemon")
        .to_string())
}
