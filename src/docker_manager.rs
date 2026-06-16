use std::path::PathBuf;
use std::fs;

pub struct DockerManager {
    midoor_dir: PathBuf,
    daemon_path: PathBuf,
    mirror_url: String,
}

impl DockerManager {
    pub fn new(midoor_dir: PathBuf) -> Self {
        let daemon_path = Self::detect_daemon_path();
        Self {
            midoor_dir,
            daemon_path,
            mirror_url: String::new(),
        }
    }

    pub fn set_mirror(&mut self, mirror_url: &str) {
        self.mirror_url = mirror_url.to_string();
    }

    fn detect_daemon_path() -> PathBuf {
        crate::path_resolver::ToolPaths::docker_daemon_json()
    }

    pub fn find_in_path() -> bool {
        let path = std::env::var_os("PATH").unwrap_or_default();
        std::env::split_paths(&path).any(|dir| {
            let base = dir.join("docker");
            if cfg!(windows) {
                base.with_extension("exe").exists()
                    || base.with_extension("bat").exists()
                    || base.with_extension("cmd").exists()
            } else {
                base.exists()
            }
        })
    }

    pub fn check_available() -> bool {
        if !Self::find_in_path() {
            return false;
        }
        std::process::Command::new("docker")
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    pub fn apply(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if self.mirror_url.is_empty() {
            return Ok(());
        }

        let existing = if self.daemon_path.exists() {
            let content = fs::read_to_string(&self.daemon_path)?;
            serde_json::from_str::<serde_json::Value>(&content).unwrap_or(serde_json::json!({}))
        } else {
            serde_json::json!({})
        };

        let backup = self.midoor_dir.join("backups").join("docker");
        fs::create_dir_all(&backup)?;
        if self.daemon_path.exists() {
            fs::copy(&self.daemon_path, backup.join("daemon.json.bak"))?;
        }

        let mut config = existing;
        let mirrors = config
            .get_mut("registry-mirrors")
            .and_then(|v| v.as_array_mut());

        match mirrors {
            Some(arr) => {
                if !arr.iter().any(|v| v.as_str() == Some(&self.mirror_url)) {
                    arr.push(serde_json::Value::String(self.mirror_url.clone()));
                }
            }
            None => {
                config["registry-mirrors"] = serde_json::json!([self.mirror_url]);
            }
        }

        if let Some(parent) = self.daemon_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(&config)?;
        fs::write(&self.daemon_path, content)?;
        Ok(())
    }

    pub fn rollback(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let backup = self.midoor_dir.join("backups").join("docker").join("daemon.json.bak");
        if backup.exists() {
            fs::copy(&backup, &self.daemon_path)?;
            if self.midoor_dir.join("backups").join("docker").exists() {
                let _ = fs::remove_dir_all(self.midoor_dir.join("backups").join("docker"));
            }
        } else if self.daemon_path.exists() {
            fs::remove_file(&self.daemon_path)?;
        }
        Ok(())
    }
}
