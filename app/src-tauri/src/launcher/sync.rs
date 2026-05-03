use crate::launcher::errors::{LauncherError, LauncherResult};
use crate::launcher::game;
use crate::launcher::game::mods_path;
use crate::launcher::github::fetch_release_manifest;
use crate::launcher::types::{ProgressEvent, VerifyModsResponse};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};
use walkdir::WalkDir;
use zip::ZipArchive;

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

fn sha256_file(path: &Path) -> LauncherResult<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0_u8; 8192];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn archive_paths(path: &str) -> LauncherResult<Vec<PathBuf>> {
    let path = Path::new(path);
    if path.is_dir() {
        let mut paths: Vec<PathBuf> = fs::read_dir(path)?
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.eq_ignore_ascii_case("zip"))
                    .unwrap_or(false)
            })
            .collect();
        paths.sort();
        if paths.is_empty() {
            return Err(LauncherError::Message(
                "Downloaded modpack folder does not contain .zip files".to_string(),
            ));
        }
        return Ok(paths);
    }

    Ok(vec![path.to_path_buf()])
}

fn extract_entry_path(root: &Path, entry_name: &str) -> LauncherResult<PathBuf> {
    let normalized = entry_name.replace('\\', "/");
    let mut outpath = root.to_path_buf();
    for part in normalized.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." || part.contains(':') {
            return Err(LauncherError::Message(format!(
                "Unsafe path in archive: {entry_name}"
            )));
        }
        outpath.push(part);
    }
    Ok(outpath)
}

fn is_archive_dir_entry(entry_name: &str) -> bool {
    entry_name.ends_with('/') || entry_name.ends_with('\\')
}

pub fn create_backup(game_path: &str) -> LauncherResult<String> {
    let mods = mods_path(game_path);
    fs::create_dir_all(&mods)?;
    let backup_root = dirs::data_local_dir()
        .ok_or_else(|| LauncherError::Message("No local data dir".to_string()))?
        .join("seven_anime_launcher")
        .join("backups");
    fs::create_dir_all(&backup_root)?;

    let ts = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    let backup_dir = backup_root.join(format!("mods_{ts}"));
    fs::create_dir_all(&backup_dir)?;

    for entry in WalkDir::new(&mods)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
    {
        let rel = entry
            .path()
            .strip_prefix(&mods)
            .map_err(|_| LauncherError::Message("Backup path strip error".to_string()))?;
        let target = backup_dir.join(rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(entry.path(), &target)?;
    }

    Ok(format!("Backup создан: {}", backup_dir.to_string_lossy()))
}

pub fn sync_mods(
    game_path: &str,
    archive_path: &str,
    repo: &str,
    channel: &str,
) -> LauncherResult<String> {
    sync_mods_with_progress(game_path, archive_path, repo, channel, None)
}

pub fn sync_mods_with_progress(
    game_path: &str,
    archive_path: &str,
    repo: &str,
    channel: &str,
    app: Option<&AppHandle>,
) -> LauncherResult<String> {
    let mods_dir = mods_path(game_path);
    fs::create_dir_all(&mods_dir)?;

    let release = fetch_release_manifest(repo, channel)?;

    let extract_temp = dirs::cache_dir()
        .ok_or_else(|| LauncherError::Message("No cache dir".to_string()))?
        .join("seven_anime_launcher")
        .join("extract_tmp");

    if extract_temp.exists() {
        fs::remove_dir_all(&extract_temp)?;
    }
    fs::create_dir_all(&extract_temp)?;

    let archives = archive_paths(archive_path)?;
    let total_entries = archives.iter().try_fold(0_u64, |acc, archive_path| {
        let file = fs::File::open(archive_path)?;
        let archive = ZipArchive::new(file)?;
        Ok::<u64, LauncherError>(acc + archive.len() as u64)
    })?;
    let mut extracted_entries = 0_u64;

    for archive_path in archives {
        let file = fs::File::open(&archive_path)?;
        let mut archive = ZipArchive::new(file)?;
        for i in 0..archive.len() {
            let mut zipped = archive.by_index(i)?;
            let entry_name = zipped.name().to_string();
            let outpath = extract_entry_path(&extract_temp, &entry_name)?;
            if is_archive_dir_entry(&entry_name) {
                fs::create_dir_all(&outpath).map_err(|e| {
                    LauncherError::Message(format!(
                        "Cannot create archive directory '{}': {e}",
                        outpath.to_string_lossy()
                    ))
                })?;
                extracted_entries += 1;
                let percent = if total_entries > 0 {
                    ((extracted_entries.saturating_mul(45)) / total_entries).min(45) as u8
                } else {
                    45
                };
                emit_progress(
                    app,
                    "extract",
                    percent,
                    extracted_entries,
                    total_entries,
                    "Распаковываем архивы",
                );
                continue;
            }
            if let Some(parent) = outpath.parent() {
                fs::create_dir_all(parent).map_err(|e| {
                    LauncherError::Message(format!(
                        "Cannot create parent directory for archive entry '{entry_name}' -> '{}': {e}",
                        parent.to_string_lossy()
                    ))
                })?;
            }
            let mut outfile = fs::File::create(&outpath).map_err(|e| {
                LauncherError::Message(format!(
                    "Cannot create extracted file for archive entry '{entry_name}' -> '{}': {e}",
                    outpath.to_string_lossy()
                ))
            })?;
            std::io::copy(&mut zipped, &mut outfile).map_err(|e| {
                LauncherError::Message(format!(
                    "Cannot extract archive entry '{entry_name}' -> '{}': {e}",
                    outpath.to_string_lossy()
                ))
            })?;
            extracted_entries += 1;
            let percent = if total_entries > 0 {
                ((extracted_entries.saturating_mul(45)) / total_entries).min(45) as u8
            } else {
                45
            };
            emit_progress(
                app,
                "extract",
                percent,
                extracted_entries,
                total_entries,
                "Распаковываем архивы",
            );
        }
    }

    let mut expected = HashSet::new();
    let total_files = release.manifest.files.len() as u64;
    let mut synced_files = 0_u64;

    for file_def in &release.manifest.files {
        let src = extract_temp.join(&file_def.path);
        if !src.exists() {
            return Err(LauncherError::Message(format!(
                "Файл из manifest отсутствует в архиве: {}",
                file_def.path
            )));
        }

        let current_hash = sha256_file(&src)?;
        if current_hash.to_lowercase() != file_def.hash.to_lowercase() {
            return Err(LauncherError::Message(format!(
                "Hash mismatch: {}",
                file_def.path
            )));
        }

        let dest = mods_dir.join(&file_def.target_path);
        expected.insert(dest.clone());
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }

        let should_copy = if dest.exists() {
            sha256_file(&dest)? != current_hash
        } else {
            true
        };

        if should_copy {
            fs::copy(&src, &dest)?;
        }
        synced_files += 1;
        let percent = 45
            + if total_files > 0 {
                ((synced_files.saturating_mul(50)) / total_files).min(50) as u8
            } else {
                50
            };
        emit_progress(
            app,
            "install",
            percent.min(95),
            synced_files,
            total_files,
            "Устанавливаем файлы модпака",
        );
    }

    let existing_files: Vec<PathBuf> = WalkDir::new(&mods_dir)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .map(|e| e.into_path())
        .collect();

    for existing in existing_files {
        if !expected.contains(&existing) {
            fs::remove_file(existing)?;
        }
    }

    let _ = fs::remove_dir_all(&extract_temp);
    emit_progress(
        app,
        "install",
        100,
        total_files,
        total_files,
        "Установка завершена",
    );
    Ok(format!(
        "Синхронизация завершена. Версия: {}",
        release.manifest.version
    ))
}

pub fn verify_mods(
    game_path: &str,
    repo: &str,
    channel: &str,
) -> LauncherResult<VerifyModsResponse> {
    let path_check = game::validate_game_path(game_path);
    if !path_check.valid {
        return Ok(VerifyModsResponse {
            valid: false,
            missing_files: 0,
            changed_files: 0,
            extra_files: 0,
            checked_files: 0,
            reason: path_check.reason,
        });
    }

    let mods_dir = mods_path(game_path);
    if !mods_dir.exists() {
        return Ok(VerifyModsResponse {
            valid: false,
            missing_files: 0,
            changed_files: 0,
            extra_files: 0,
            checked_files: 0,
            reason: Some("Папка Mods не найдена".to_string()),
        });
    }

    let release = fetch_release_manifest(repo, channel)?;
    let mut expected = HashSet::new();
    let mut missing_files = 0;
    let mut changed_files = 0;
    let mut checked_files = 0;

    for file_def in &release.manifest.files {
        let dest = mods_dir.join(&file_def.target_path);
        expected.insert(dest.clone());
        checked_files += 1;

        if !dest.exists() {
            missing_files += 1;
            continue;
        }

        let metadata = fs::metadata(&dest)?;
        if metadata.len() != file_def.size {
            changed_files += 1;
            continue;
        }

        let current_hash = sha256_file(&dest)?;
        if current_hash.to_lowercase() != file_def.hash.to_lowercase() {
            changed_files += 1;
        }
    }

    let extra_files = WalkDir::new(&mods_dir)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .map(|e| e.into_path())
        .filter(|path| !expected.contains(path))
        .count();

    let valid = missing_files == 0 && changed_files == 0 && extra_files == 0;
    let reason = if valid {
        None
    } else {
        Some(format!(
      "Нужна синхронизация: отсутствует {missing_files}, изменено {changed_files}, лишних {extra_files}"
    ))
    };

    Ok(VerifyModsResponse {
        valid,
        missing_files,
        changed_files,
        extra_files,
        checked_files,
        reason,
    })
}
