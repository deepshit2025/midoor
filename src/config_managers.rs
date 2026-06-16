use std::path::{Path, PathBuf};
use std::fs;

use crate::mirrors::ToolMirrorConfig;

pub struct ConfigManagers {
    midoor_dir: PathBuf,
}

impl ConfigManagers {
    pub fn new(midoor_dir: PathBuf) -> Self {
        Self { midoor_dir }
    }

    pub fn apply(&self, tool: &ToolMirrorConfig) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let (Some(ref _config_file), Some(ref content)) = (&tool.config_file, &tool.config_content) {
            let target_path = Self::resolve_config_path(tool);

            if let Some(parent) = target_path.parent() {
                fs::create_dir_all(parent)?;
            }

            if target_path.exists() {
                let backup_dir = self.midoor_dir.join("backups").join(&tool.tool_name);
                fs::create_dir_all(&backup_dir)?;
                let timestamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
                let backup_path = backup_dir.join(format!("{}.bak", timestamp));
                fs::copy(&target_path, &backup_path)?;
            }

            fs::write(&target_path, content)?;
        }
        Ok(())
    }

    pub fn rollback(&self, tool: &ToolMirrorConfig) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(ref _config_file) = tool.config_file {
            let target_path = Self::resolve_config_path(tool);
            let backup_dir = self.midoor_dir.join("backups").join(&tool.tool_name);

            let latest_backup = self.find_latest_backup(&backup_dir);
            match latest_backup {
                Some(backup_path) => {
                    fs::copy(&backup_path, &target_path)?;
                }
                None => {
                    if target_path.exists() {
                        fs::remove_file(&target_path)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn resolve_config_path(tool: &ToolMirrorConfig) -> PathBuf {
        match tool.tool_name.as_str() {
            "cargo" => crate::path_resolver::ToolPaths::cargo_config_toml(),
            "composer" => crate::path_resolver::ToolPaths::composer_config_json(),
            _ => {
                let home = dirs::home_dir().unwrap_or_default();
                tool.config_file.as_ref().map(|p| home.join(p)).unwrap_or_default()
            }
        }
    }

    fn find_latest_backup(&self, dir: &Path) -> Option<PathBuf> {
        if !dir.is_dir() {
            return None;
        }
        let mut entries: Vec<_> = fs::read_dir(dir).ok()?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map_or(false, |ext| ext == "bak"))
            .collect();
        entries.sort_by_key(|e| e.path().metadata().ok()?.modified().ok());
        entries.last().map(|e| e.path())
    }
}

impl ToolMirrorConfig {
    pub fn find_in_path(tool_name: &str) -> bool {
        let path = std::env::var_os("PATH").unwrap_or_default();
        std::env::split_paths(&path).any(|dir| {
            let base = dir.join(tool_name);
            if cfg!(windows) {
                base.with_extension("exe").exists()
                    || base.with_extension("bat").exists()
                    || base.with_extension("cmd").exists()
                    || base.with_extension("ps1").exists()
            } else {
                base.exists()
            }
        })
    }

    pub fn check_tool_available(tool_name: &str) -> bool {
        if !Self::find_in_path(tool_name) {
            return false;
        }
        std::process::Command::new(tool_name)
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
}
