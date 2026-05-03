use crate::launcher::errors::LauncherResult;
use crate::launcher::types::Settings;
use std::fs;
use std::path::PathBuf;

fn settings_path() -> LauncherResult<PathBuf> {
    let base = dirs::config_dir().ok_or_else(|| std::io::Error::other("No config dir"))?;
    let dir = base.join("seven_anime_launcher");
    fs::create_dir_all(&dir)?;
    Ok(dir.join("settings.json"))
}

pub fn load() -> LauncherResult<Settings> {
    let path = settings_path()?;
    if !path.exists() {
        return Ok(Settings::default());
    }
    let text = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}

pub fn save(settings: &Settings) -> LauncherResult<()> {
    let text = serde_json::to_string_pretty(settings)?;
    fs::write(settings_path()?, text)?;
    Ok(())
}
