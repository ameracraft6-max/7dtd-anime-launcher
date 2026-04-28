use crate::launcher::errors::LauncherResult;
use crate::launcher::game;
use crate::launcher::github;
use crate::launcher::logging;
use crate::launcher::settings;
use crate::launcher::sync;
use crate::launcher::types::{ReleaseInfo, Settings, ValidatePathResponse};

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
pub fn download_modpack(repo: String, channel: String) -> Result<String, String> {
  let result = github::download_modpack(&repo, &channel).map_err(|e| e.to_string())?;
  let _ = logging::log_line(&format!("download_modpack complete: {result}"));
  Ok(result)
}

#[tauri::command]
pub fn sync_mods(game_path: String, archive_path: String, repo: String, channel: String) -> Result<String, String> {
  let result = sync::sync_mods(&game_path, &archive_path, &repo, &channel).map_err(|e| e.to_string())?;
  let _ = logging::log_line(&result);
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

#[allow(dead_code)]
fn _as_result<T>(res: LauncherResult<T>) -> Result<T, String> {
  res.map_err(|e| e.to_string())
}
