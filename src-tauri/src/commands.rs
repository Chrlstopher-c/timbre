//! Commands Tauri exposées à la webview (cf. CONTRACT.md). Chaque command
//! relaie vers le daemon via [`ipc_client`].

use serde_json::{json, Value};
use tauri::AppHandle;

use crate::ipc_client::send_request;

/// Teste la connexion au daemon sans envoyer de requête métier.
#[tauri::command]
pub async fn daemon_connect() -> Result<Value, String> {
    let connected = tokio::net::UnixStream::connect(timbre_core::socket_path())
        .await
        .is_ok();
    Ok(json!({ "connected": connected }))
}

#[tauri::command]
pub async fn daemon_status(app: AppHandle) -> Result<Value, String> {
    send_request(&app, "status", Value::Null).await
}

#[tauri::command]
pub async fn get_profile(app: AppHandle) -> Result<Value, String> {
    send_request(&app, "get_profile", Value::Null).await
}

#[tauri::command]
pub async fn list_devices(app: AppHandle) -> Result<Value, String> {
    send_request(&app, "list_devices", Value::Null).await
}

#[tauri::command]
pub async fn set_toggle(app: AppHandle, feature: String, enabled: bool) -> Result<Value, String> {
    send_request(
        &app,
        "set_toggle",
        json!({ "feature": feature, "enabled": enabled }),
    )
    .await
}

#[tauri::command]
pub async fn set_device(app: AppHandle, name: Option<String>) -> Result<Value, String> {
    send_request(&app, "set_device", json!({ "name": name })).await
}

#[tauri::command]
pub async fn set_master_gain(app: AppHandle, gain: f64) -> Result<Value, String> {
    send_request(&app, "set_master_gain", json!({ "gain": gain })).await
}

#[tauri::command]
pub async fn set_eq_band(
    app: AppHandle,
    target: String,
    index: u32,
    band: Value,
) -> Result<Value, String> {
    let params = json!({ "target": target, "index": index, "band": band });
    send_request(&app, "set_eq_band", params).await
}

#[tauri::command]
pub async fn set_eq_bands(app: AppHandle, target: String, bands: Value) -> Result<Value, String> {
    send_request(&app, "set_eq_bands", json!({ "target": target, "bands": bands })).await
}

#[tauri::command]
pub async fn set_compressor(app: AppHandle, settings: Value) -> Result<Value, String> {
    send_request(&app, "set_compressor", json!({ "settings": settings })).await
}

#[tauri::command]
pub async fn set_hrtf_file(app: AppHandle, file: Option<String>) -> Result<Value, String> {
    send_request(&app, "set_hrtf_file", json!({ "file": file })).await
}

#[tauri::command]
pub async fn search_autoeq(app: AppHandle, query: String) -> Result<Value, String> {
    send_request(&app, "search_autoeq", json!({ "query": query })).await
}

#[tauri::command]
pub async fn apply_autoeq(app: AppHandle, headphone: String) -> Result<Value, String> {
    send_request(&app, "apply_autoeq", json!({ "headphone": headphone })).await
}

#[tauri::command]
pub async fn list_profiles(app: AppHandle) -> Result<Value, String> {
    send_request(&app, "list_profiles", Value::Null).await
}

#[tauri::command]
pub async fn load_profile(app: AppHandle, name: String) -> Result<Value, String> {
    send_request(&app, "load_profile", json!({ "name": name })).await
}

#[tauri::command]
pub async fn save_profile(app: AppHandle, profile: Value) -> Result<Value, String> {
    send_request(&app, "save_profile", json!({ "profile": profile })).await
}
