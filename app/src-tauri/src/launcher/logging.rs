use crate::launcher::errors::LauncherResult;
use chrono::Local;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

pub fn logs_dir() -> LauncherResult<PathBuf> {
    let base =
        dirs::data_local_dir().ok_or_else(|| std::io::Error::other("No local app data dir"))?;
    let path = base.join("seven_anime_launcher").join("logs");
    fs::create_dir_all(&path)?;
    Ok(path)
}

pub fn log_line(message: &str) -> LauncherResult<()> {
    let path = logs_dir()?.join("launcher.log");
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(
        file,
        "{} | {}",
        Local::now().format("%Y-%m-%d %H:%M:%S"),
        message
    )?;
    Ok(())
}
