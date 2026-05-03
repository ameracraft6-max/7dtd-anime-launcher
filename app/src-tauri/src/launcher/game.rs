use crate::launcher::errors::{LauncherError, LauncherResult};
use crate::launcher::types::ValidatePathResponse;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn detect_game_path() -> Option<String> {
    let candidates = [
        r"C:\Program Files (x86)\Steam\steamapps\common\7 Days To Die",
        r"D:\SteamLibrary\steamapps\common\7 Days To Die",
        r"E:\SteamLibrary\steamapps\common\7 Days To Die",
    ];

    for c in candidates {
        if Path::new(c).exists() {
            return Some(c.to_string());
        }
    }

    let library_vdf = Path::new(r"C:\Program Files (x86)\Steam\steamapps\libraryfolders.vdf");
    if let Ok(content) = fs::read_to_string(library_vdf) {
        for line in content.lines() {
            if line.contains("\"path\"") {
                let parts: Vec<&str> = line.split('"').collect();
                if let Some(raw) = parts.get(parts.len().saturating_sub(2)) {
                    let root = raw.replace("\\\\", "\\");
                    let guess = Path::new(&root)
                        .join("steamapps")
                        .join("common")
                        .join("7 Days To Die");
                    if guess.exists() {
                        return Some(guess.to_string_lossy().to_string());
                    }
                }
            }
        }
    }
    None
}

pub fn validate_game_path(game_path: &str) -> ValidatePathResponse {
    let base = Path::new(game_path);
    let exe = base.join("7DaysToDie.exe");
    let mods = base.join("Mods");

    if !base.exists() {
        return ValidatePathResponse {
            valid: false,
            mods_path: mods.to_string_lossy().to_string(),
            executable_path: exe.to_string_lossy().to_string(),
            reason: Some("Папка игры не существует".to_string()),
        };
    }

    if !exe.exists() {
        return ValidatePathResponse {
            valid: false,
            mods_path: mods.to_string_lossy().to_string(),
            executable_path: exe.to_string_lossy().to_string(),
            reason: Some("Не найден 7DaysToDie.exe".to_string()),
        };
    }

    ValidatePathResponse {
        valid: true,
        mods_path: mods.to_string_lossy().to_string(),
        executable_path: exe.to_string_lossy().to_string(),
        reason: None,
    }
}

pub fn launch_game(game_path: &str) -> LauncherResult<String> {
    let steam_result = Command::new("cmd")
        .args(["/C", "start", "", "steam://run/251570"])
        .spawn();

    if steam_result.is_ok() {
        return Ok("Игра запускается через Steam".to_string());
    }

    let exe = Path::new(game_path).join("7DaysToDie.exe");
    if !exe.exists() {
        return Err(LauncherError::Message(
            "Steam URL не запустился, fallback невозможен: не найден 7DaysToDie.exe".to_string(),
        ));
    }

    Command::new(exe).spawn()?;
    Ok("Steam URL не запустился, игра запущена напрямую через 7DaysToDie.exe".to_string())
}

pub fn mods_path(game_path: &str) -> PathBuf {
    Path::new(game_path).join("Mods")
}
