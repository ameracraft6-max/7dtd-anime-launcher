use crate::launcher::errors::LauncherResult;
use crate::launcher::game;
use crate::launcher::github;
use crate::launcher::logging;
use crate::launcher::server;
use crate::launcher::settings;
use crate::launcher::sync;
use crate::launcher::types::{
    ReleaseInfo, ServerStatus, Settings, ValidatePathResponse, VerifyModsResponse,
};
use tauri::AppHandle;

#[tauri::command]
pub fn detect_game_path() -> Result<Option<String>, String> {
    Ok(game::detect_game_path())
}

#[tauri::command]
pub fn validate_game_path(game_path: String) -> Result<ValidatePathResponse, String> {
    Ok(game::validate_game_path(&game_path))
}

#[tauri::command]
pub fn fetch_release_manifest(repo: String, channel: String) -> Result<ReleaseInfo, String> {
    github::fetch_release_manifest(&repo, &channel).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn download_modpack(app: AppHandle, repo: String, channel: String) -> Result<String, String> {
    let result = github::download_modpack_with_progress(&repo, &channel, Some(&app))
        .map_err(|e| e.to_string())?;
    let _ = logging::log_line(&format!("download_modpack complete: {result}"));
    Ok(result)
}

#[tauri::command]
pub fn sync_mods(
    app: AppHandle,
    game_path: String,
    archive_path: String,
    repo: String,
    channel: String,
) -> Result<String, String> {
    let result = sync::sync_mods_with_progress(&game_path, &archive_path, &repo, &channel, Some(&app))
        .map_err(|e| e.to_string())?;
    let _ = logging::log_line(&result);
    Ok(result)
}

#[tauri::command]
pub fn verify_mods(
    game_path: String,
    repo: String,
    channel: String,
) -> Result<VerifyModsResponse, String> {
    let result = sync::verify_mods(&game_path, &repo, &channel).map_err(|e| e.to_string())?;
    let _ = logging::log_line(&format!(
        "verify_mods: valid={}, checked={}, missing={}, changed={}, extra={}",
        result.valid,
        result.checked_files,
        result.missing_files,
        result.changed_files,
        result.extra_files
    ));
    Ok(result)
}

#[tauri::command]
pub fn launch_game(game_path: String) -> Result<String, String> {
    let result = game::launch_game(&game_path).map_err(|e| e.to_string())?;
    let _ = logging::log_line("launch_game");
    Ok(result)
}

#[tauri::command]
pub fn create_backup(game_path: String) -> Result<String, String> {
    let result = sync::create_backup(&game_path).map_err(|e| e.to_string())?;
    let _ = logging::log_line(&result);
    Ok(result)
}

#[tauri::command]
pub fn load_settings() -> Result<Settings, String> {
    settings::load().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_settings(settings: Settings) -> Result<(), String> {
    settings::save(&settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_server_status(ip: String, port: u16) -> Result<ServerStatus, String> {
    Ok(server::query_status(&ip, port))
}

#[allow(dead_code)]
fn _as_result<T>(res: LauncherResult<T>) -> Result<T, String> {
    res.map_err(|e| e.to_string())
}
