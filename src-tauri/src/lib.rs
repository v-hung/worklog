//! WorkLog Tauri backend entry point.

pub mod commands;
pub mod constants;
pub mod error;
pub mod excel;
pub mod models;
pub mod services;

use specta_typescript::Typescript;
use tauri_specta::Builder;

/// Shared application state placeholder.
/// The timelog session store will be wired into this state in Phase 2.
#[derive(Default)]
pub struct AppState {}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = Builder::<tauri::Wry>::new();

    #[cfg(debug_assertions)]
    builder
        .export(Typescript::default(), "../src/models/generated/bindings.ts")
        .expect("failed to export TypeScript bindings");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running worklog application");
}
