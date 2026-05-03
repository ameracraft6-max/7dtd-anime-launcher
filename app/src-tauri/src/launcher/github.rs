use crate::launcher::errors::{LauncherError, LauncherResult};
use crate::launcher::types::{ModManifest, ProgressEvent, ReleaseInfo};
use reqwest::blocking::Client;
use reqwest::header::{ACCEPT, ACCEPT_ENCODING, USER_AGENT};
use serde_json::Value;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

const PROGRESS_EVENT: &str = "modpack-progress";

fn emit_progress(
    app: Option<&AppHandle>,
    phase: &str,
    percent: u8,
    current: u64,
    total: u64,
    message: impl Into<String>,
) {
    if let Some(app) = app {
        let _ = app.emit(
            PROGRESS_EVENT,
            ProgressEvent {
                phase: phase.to_string(),
                percent,
                current,
                total,
                message: message.into(),
            },
        );
    }
}

fn api_url(repo: &str, channel: &str) -> String {
    if channel == "latest" {
        format!("https://api.github.com/repos/{repo}/releases/latest")
    } else {
        format!("https://api.github.com/repos/{repo}/releases/tags/{channel}")
    }
}

pub fn fetch_release_manifest(repo: &str, channel: &str) -> LauncherResult<ReleaseInfo> {
    let client = Client::new();
    let response = client
        .get(api_url(repo, channel))
        .header(USER_AGENT, "seven-anime-launcher")
        .header(ACCEPT, "application/vnd.github+json")
        .header(ACCEPT_ENCODING, "identity")
        .send()?;

    if response.status() == reqwest::StatusCode::NOT_FOUND {
        let release_hint = if channel == "latest" {
            "latest release не найден. Создайте обычный GitHub Release и прикрепите modpack.zip + manifest.json."
        } else {
            "release с таким тегом не найден. Проверьте канал/тег и наличие modpack.zip + manifest.json."
        };
        return Err(LauncherError::Message(format!(
            "GitHub Release не найден для {repo} ({channel}): {release_hint}"
        )));
    }

    let release_text = response.error_for_status()?.text()?;
    let release: Value = serde_json::from_str(&release_text)?;

    let tag = release["tag_name"]
        .as_str()
        .unwrap_or("unknown")
        .to_string();
    let assets = release["assets"]
        .as_array()
        .ok_or_else(|| LauncherError::Message("Release assets not found".to_string()))?;

    let manifest_asset = assets
        .iter()
        .find(|a| {
            a["name"]
                .as_str()
                .unwrap_or_default()
                .ends_with("manifest.json")
        })
        .ok_or_else(|| LauncherError::Message("manifest.json asset not found".to_string()))?;

    let mut archive_assets: Vec<&Value> = assets
        .iter()
        .filter(|a| {
            let name = a["name"].as_str().unwrap_or_default();
            name.starts_with("modpack-") && name.ends_with(".zip")
        })
        .collect();
    archive_assets.sort_by_key(|a| a["name"].as_str().unwrap_or_default().to_string());
    if archive_assets.is_empty() {
        return Err(LauncherError::Message(
            "Modpack modpack-*.zip asset not found".to_string(),
        ));
    }

    let manifest_url = manifest_asset["browser_download_url"]
        .as_str()
        .ok_or_else(|| LauncherError::Message("Invalid manifest URL".to_string()))?;
    let archive_urls: Vec<String> = archive_assets
        .iter()
        .map(|a| {
            a["browser_download_url"]
                .as_str()
                .ok_or_else(|| LauncherError::Message("Invalid archive URL".to_string()))
                .map(|url| url.to_string())
        })
        .collect::<LauncherResult<Vec<String>>>()?;
    let archive_names: Vec<String> = archive_assets
        .iter()
        .map(|a| {
            a["name"]
                .as_str()
                .unwrap_or("modpack.zip")
                .to_string()
        })
        .collect();
    let archive_sizes: Vec<u64> = archive_assets
        .iter()
        .map(|a| a["size"].as_u64().unwrap_or(0))
        .collect();

    let manifest_text = client
        .get(manifest_url)
        .header(USER_AGENT, "seven-anime-launcher")
        .header(ACCEPT, "application/json, application/octet-stream")
        .header(ACCEPT_ENCODING, "identity")
        .send()?
        .error_for_status()?
        .text()?;
    let manifest: ModManifest = serde_json::from_str(manifest_text.trim_start_matches('\u{feff}'))?;

    Ok(ReleaseInfo {
        tag,
        archive_url: archive_urls[0].clone(),
        archive_urls,
        archive_names,
        archive_sizes,
        manifest,
    })
}

pub fn download_modpack(repo: &str, channel: &str) -> LauncherResult<String> {
    download_modpack_with_progress(repo, channel, None)
}

pub fn download_modpack_with_progress(
    repo: &str,
    channel: &str,
    app: Option<&AppHandle>,
) -> LauncherResult<String> {
    let release = fetch_release_manifest(repo, channel)?;

    let cache_dir = dirs::cache_dir()
        .ok_or_else(|| LauncherError::Message("No cache directory".to_string()))?
        .join("seven_anime_launcher")
        .join("downloads");
    fs::create_dir_all(&cache_dir)?;

    let release_dir: PathBuf = cache_dir.join(&release.tag);
    fs::create_dir_all(&release_dir)?;

    let client = reqwest::blocking::Client::new();
    let total_bytes: u64 = release.archive_sizes.iter().sum();
    let mut downloaded_total = 0_u64;

    for (index, archive_url) in release.archive_urls.iter().enumerate() {
        let safe_name = release
            .archive_names
            .get(index)
            .map(String::as_str)
            .or_else(|| archive_url.rsplit('/').next())
            .filter(|s| !s.is_empty())
            .unwrap_or("modpack.zip");
        let safe_name = Path::new(safe_name)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("modpack.zip");
        let archive_path = release_dir.join(format!("{:03}-{safe_name}", index + 1));
        let expected_size = release.archive_sizes.get(index).copied().unwrap_or(0);

        if archive_path.exists() {
            let actual_size = fs::metadata(&archive_path)?.len();
            if expected_size == 0 || actual_size == expected_size {
                downloaded_total += actual_size;
                let percent = if total_bytes > 0 {
                    ((downloaded_total.saturating_mul(100)) / total_bytes).min(100) as u8
                } else {
                    100
                };
                emit_progress(
                    app,
                    "download",
                    percent,
                    downloaded_total,
                    total_bytes,
                    format!("Используем кеш: {safe_name}"),
                );
                continue;
            }
            fs::remove_file(&archive_path)?;
        }

        emit_progress(
            app,
            "download",
            if total_bytes > 0 {
                ((downloaded_total.saturating_mul(100)) / total_bytes).min(100) as u8
            } else {
                0
            },
            downloaded_total,
            total_bytes,
            format!("Скачиваем {safe_name}"),
        );

        let mut response = client
            .get(archive_url)
            .header(USER_AGENT, "seven-anime-launcher")
            .header(ACCEPT_ENCODING, "identity")
            .send()?
            .error_for_status()?;

        let mut out = fs::File::create(&archive_path)?;
        let mut buf = [0_u8; 1024 * 128];
        loop {
            let read = response.read(&mut buf)?;
            if read == 0 {
                break;
            }
            out.write_all(&buf[..read])?;
            downloaded_total += read as u64;
            let percent = if total_bytes > 0 {
                ((downloaded_total.saturating_mul(100)) / total_bytes).min(100) as u8
            } else {
                0
            };
            emit_progress(
                app,
                "download",
                percent,
                downloaded_total,
                total_bytes,
                format!("Скачиваем {safe_name}"),
            );
        }
    }

    emit_progress(
        app,
        "download",
        100,
        total_bytes,
        total_bytes,
        "Загрузка завершена",
    );

    Ok(release_dir.to_string_lossy().to_string())
}
