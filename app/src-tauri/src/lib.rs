mod launcher;

use launcher::commands::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            detect_game_path,
            validate_game_path,
            fetch_release_manifest,
            download_modpack,
            sync_mods,
            verify_mods,
            launch_game,
            create_backup,
            load_settings,
            save_settings,
            get_server_status
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
