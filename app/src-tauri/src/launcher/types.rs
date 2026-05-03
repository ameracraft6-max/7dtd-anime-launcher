use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModFileEntry {
    pub path: String,
    pub hash: String,
    pub size: u64,
    pub target_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModManifest {
    pub version: String,
    pub date: String,
    pub files: Vec<ModFileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseInfo {
    pub tag: String,
    pub archive_url: String,
    pub archive_urls: Vec<String>,
    pub archive_names: Vec<String>,
    pub archive_sizes: Vec<u64>,
    pub manifest: ModManifest,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEvent {
    pub phase: String,
    pub percent: u8,
    pub current: u64,
    pub total: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatePathResponse {
    pub valid: bool,
    pub mods_path: String,
    pub executable_path: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyModsResponse {
    pub valid: bool,
    pub missing_files: usize,
    pub changed_files: usize,
    pub extra_files: usize,
    pub checked_files: usize,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerStatus {
    pub online: bool,
    pub ping_ms: Option<u128>,
    pub players_online: Option<u8>,
    pub players_max: Option<u8>,
    pub last_checked: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Settings {
    pub game_path: Option<String>,
    pub repo: Option<String>,
    pub channel: Option<String>,
    pub backup_before_sync: Option<bool>,
    pub server_ip: Option<String>,
    pub server_port: Option<u16>,
}
