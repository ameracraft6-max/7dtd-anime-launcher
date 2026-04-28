use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModFileEntry {
  pub path: String,
  pub hash: String,
  pub size: u64,
  pub targetPath: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModManifest {
  pub version: String,
  pub date: String,
  pub files: Vec<ModFileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseInfo {
  pub tag: String,
  pub archiveUrl: String,
  pub manifest: ModManifest,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatePathResponse {
  pub valid: bool,
  pub mods_path: String,
  pub executable_path: String,
  pub reason: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Settings {
  pub game_path: Option<String>,
  pub channel: Option<String>,
  pub backup_before_sync: Option<bool>,
}
