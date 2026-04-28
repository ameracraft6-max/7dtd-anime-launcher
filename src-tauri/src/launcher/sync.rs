use crate::launcher::errors::{LauncherError, LauncherResult};
use crate::launcher::game::mods_path;
use crate::launcher::github::fetch_release_manifest;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use zip::ZipArchive;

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

  for entry in WalkDir::new(&mods).into_iter().flatten().filter(|e| e.file_type().is_file()) {
    let rel = entry.path().strip_prefix(&mods).map_err(|_| LauncherError::Message("Backup path strip error".to_string()))?;
    let target = backup_dir.join(rel);
    if let Some(parent) = target.parent() {
      fs::create_dir_all(parent)?;
    }
    fs::copy(entry.path(), &target)?;
  }

  Ok(format!("Backup создан: {}", backup_dir.to_string_lossy()))
}

pub fn sync_mods(game_path: &str, archive_path: &str, repo: &str, channel: &str) -> LauncherResult<String> {
  let mods_dir = mods_path(game_path);
  fs::create_dir_all(&mods_dir)?;

  let release = fetch_release_manifest(repo, channel)?;
  let file = fs::File::open(archive_path)?;
  let mut archive = ZipArchive::new(file)?;

  let extract_temp = dirs::cache_dir()
    .ok_or_else(|| LauncherError::Message("No cache dir".to_string()))?
    .join("seven_anime_launcher")
    .join("extract_tmp");

  if extract_temp.exists() {
    fs::remove_dir_all(&extract_temp)?;
  }
  fs::create_dir_all(&extract_temp)?;

  for i in 0..archive.len() {
    let mut zipped = archive.by_index(i)?;
    let outpath = extract_temp.join(zipped.name());
    if zipped.name().ends_with('/') {
      fs::create_dir_all(&outpath)?;
      continue;
    }
    if let Some(parent) = outpath.parent() {
      fs::create_dir_all(parent)?;
    }
    let mut outfile = fs::File::create(&outpath)?;
    std::io::copy(&mut zipped, &mut outfile)?;
  }

  let mut expected = HashSet::new();

  for file_def in &release.manifest.files {
    let src = extract_temp.join(&file_def.path);
    if !src.exists() {
      return Err(LauncherError::Message(format!("Файл из manifest отсутствует в архиве: {}", file_def.path)));
    }

    let current_hash = sha256_file(&src)?;
    if current_hash.to_lowercase() != file_def.hash.to_lowercase() {
      return Err(LauncherError::Message(format!("Hash mismatch: {}", file_def.path)));
    }

    let dest = mods_dir.join(&file_def.targetPath);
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
  Ok(format!("Синхронизация завершена. Версия: {}", release.manifest.version))
}
