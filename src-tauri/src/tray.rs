//! Tray icon : toggle global, ouverture de la fenêtre, quit.

use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{App, AppHandle, Emitter, Manager, Runtime};

const TRAY_TOGGLE_EVENT: &str = "timbre://tray-toggle";

/// Construit le tray icon et son menu.
pub fn setup_tray<R: Runtime>(app: &App<R>) -> tauri::Result<()> {
    let toggle = MenuItem::with_id(app, "toggle", "Activer / Désactiver", true, None::<&str>)?;
    let show = MenuItem::with_id(app, "show", "Ouvrir Timbre", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Quitter", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle, &show, &separator, &quit])?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .on_menu_event(on_menu_event);
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// Route les clics du menu tray.
fn on_menu_event<R: Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    match event.id().as_ref() {
        "quit" => app.exit(0),
        "toggle" => {
            let _ = app.emit(TRAY_TOGGLE_EVENT, ());
        }
        "show" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
        _ => {}
    }
}
