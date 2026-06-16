use std::path::PathBuf;

pub struct ToolPaths;

impl ToolPaths {
    pub fn docker_daemon_json() -> PathBuf {
        if let Ok(config_dir) = std::env::var("DOCKER_CONFIG") {
            let path = PathBuf::from(config_dir).join("daemon.json");
            if path.exists() {
                return path;
            }
        }

        let known: &[PathBuf] = &[
            PathBuf::from("/etc/docker/daemon.json"),
            dirs::home_dir().unwrap_or_default().join(".docker/daemon.json"),
            PathBuf::from("C:\\ProgramData\\Docker\\config\\daemon.json"),
        ];
        for p in known {
            if p.exists() {
                return p.clone();
            }
        }

        Self::default_docker_path()
    }

    pub fn cargo_config_toml() -> PathBuf {
        if let Ok(home) = std::env::var("CARGO_HOME") {
            return PathBuf::from(home).join("config.toml");
        }
        dirs::home_dir()
            .unwrap_or_default()
            .join(".cargo/config.toml")
    }

    pub fn composer_config_json() -> PathBuf {
        if let Ok(home) = std::env::var("COMPOSER_HOME") {
            return PathBuf::from(home).join("config.json");
        }
        dirs::home_dir()
            .unwrap_or_default()
            .join(".composer/config.json")
    }

    pub fn curl_path() -> PathBuf {
        Self::find_executable("curl").unwrap_or_else(|| PathBuf::from("/usr/bin/curl"))
    }

    pub fn wget_path() -> PathBuf {
        Self::find_executable("wget").unwrap_or_else(|| PathBuf::from("/usr/bin/wget"))
    }

    pub fn find_executable(name: &str) -> Option<PathBuf> {
        let path = std::env::var_os("PATH")?;
        for dir in std::env::split_paths(&path) {
            let base = dir.join(name);
            if cfg!(windows) {
                for ext in &["exe", "bat", "cmd", "ps1"] {
                    let candidate = base.with_extension(ext);
                    if candidate.exists() {
                        return Some(candidate);
                    }
                }
            } else {
                if base.exists() {
                    return Some(base);
                }
            }
        }
        None
    }

    fn default_docker_path() -> PathBuf {
        #[cfg(target_os = "linux")]
        { PathBuf::from("/etc/docker/daemon.json") }
        #[cfg(target_os = "macos")]
        {
            dirs::home_dir()
                .unwrap_or_default()
                .join(".docker/daemon.json")
        }
        #[cfg(target_os = "windows")]
        {
            PathBuf::from("C:\\ProgramData\\Docker\\config\\daemon.json")
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        { PathBuf::from("/etc/docker/daemon.json") }
    }
}
