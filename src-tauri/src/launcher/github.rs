use crate::launcher::errors::{LauncherError, LauncherResult};
use crate::launcher::types::{ModManifest, ReleaseInfo};
use reqwest::blocking::Client;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

fn api_url(repo: &str, channel: &str) -> String {
  if channel == "latest" {
    format!("https://api.github.com/repos/{repo}/releases/latest")
  } else {
    format!("https://api.github.com/repos/{repo}/releases/tags/{channel}")
  }
}

pub fn fetch_release_manifest(repo: &str, channel: &str) -> LauncherResult<ReleaseInfo> {
  let client = Client::new();
  let release: Value = client
    .get(api_url(repo, channel))
    .header("User-Agent", "seven-anime-launcher")
    .send()?
    .error_for_status()?
    .json()?;

  let tag = release["tag_name"].as_str().unwrap_or("unknown").to_string();
  let assets = release["assets"].as_array().ok_or_else(|| LauncherError::Message("Release assets not found".to_string()))?;

  let manifest_asset = assets
    .iter()
    .find(|a| a["name"].as_str().unwrap_or_default().ends_with("manifest.json"))
    .ok_or_else(|| LauncherError::Message("manifest.json asset not found".to_string()))?;

  let archive_asset = assets
    .iter()
    .find(|a| a["name"].as_str().unwrap_or_default().ends_with(".zip"))
    .ok_or_else(|| LauncherError::Message("Modpack .zip asset not found".to_string()))?;

  let manifest_url = manifest_asset["browser_download_url"].as_str().ok_or_else(|| LauncherError::Message("Invalid manifest URL".to_string()))?;
  let archive_url = archive_asset["browser_download_url"].as_str().ok_or_else(|| LauncherError::Message("Invalid archive URL".to_string()))?;

  let manifest: ModManifest = client
    .get(manifest_url)
    .header("User-Agent", "seven-anime-launcher")
    .send()?
    .error_for_status()?
    .json()?;

  Ok(ReleaseInfo {
    tag,
    archiveUrl: archive_url.to_string(),
    manifest,
  })
}

pub fn download_modpack(repo: &str, channel: &str) -> LauncherResult<String> {
  let release = fetch_release_manifest(repo, channel)?;

  let cache_dir = dirs::cache_dir()
    .ok_or_else(|| LauncherError::Message("No cache directory".to_string()))?
    .join("seven_anime_launcher")
    .join("downloads");
  fs::create_dir_all(&cache_dir)?;

  let archive_name = format!("modpack-{}.zip", release.tag);
  let archive_path: PathBuf = cache_dir.join(archive_name);

  let mut response = reqwest::blocking::Client::new()
    .get(&release.archiveUrl)
    .header("User-Agent", "seven-anime-launcher")
    .send()?
    .error_for_status()?;

  let mut out = fs::File::create(&archive_path)?;
  response.copy_to(&mut out)?;

  Ok(archive_path.to_string_lossy().to_string())
}
