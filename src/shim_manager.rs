use std::path::PathBuf;
use std::fs;

pub struct ShimManager {
    midoor_dir: PathBuf,
    shim_dir: PathBuf,
}

impl ShimManager {
    pub fn new(midoor_dir: PathBuf) -> Self {
        let shim_dir = midoor_dir.join("shim");
        Self { midoor_dir, shim_dir }
    }

    pub fn apply(&self, proxy_url: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        fs::create_dir_all(&self.shim_dir)?;

        let curl_shim = self.curl_wrapper(proxy_url);
        fs::write(self.shim_dir.join("curl"), &curl_shim)?;

        let wget_shim = self.wget_wrapper(proxy_url);
        fs::write(self.shim_dir.join("wget"), &wget_shim)?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(self.shim_dir.join("curl"), fs::Permissions::from_mode(0o755))?;
            fs::set_permissions(self.shim_dir.join("wget"), fs::Permissions::from_mode(0o755))?;
        }

        let current_path = std::env::var("PATH").unwrap_or_default();
        let new_path = if cfg!(windows) {
            format!("{};{}", self.shim_dir.display(), current_path)
        } else {
            format!("{}:{}", self.shim_dir.display(), current_path)
        };
        std::env::set_var("PATH", &new_path);

        Ok(())
    }

    pub fn disable(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if self.shim_dir.exists() {
            fs::remove_dir_all(&self.shim_dir)?;
        }

        let current_path = std::env::var("PATH").unwrap_or_default();
        let shim_path_str = self.shim_dir.to_string_lossy().to_string();
        let new_path: Vec<&str> = current_path
            .split(if cfg!(windows) { ';' } else { ':' })
            .filter(|p| p.trim() != shim_path_str)
            .collect();
        let separator = if cfg!(windows) { ";" } else { ":" };
        std::env::set_var("PATH", new_path.join(separator));
        Ok(())
    }

    fn curl_wrapper(&self, proxy_url: &str) -> String {
        let curl_path = crate::path_resolver::ToolPaths::curl_path().to_string_lossy().to_string();
        format!(r#"#!/bin/bash
ARGS=()
for arg in "$@"; do
    if [[ "$arg" =~ ^https://github\.com/.+/releases/download/ ]]; then
        ARGS+=("{proxy}${{arg}}")
    else
        ARGS+=("$arg")
    fi
done
exec {curl} "${{ARGS[@]}}"
"#, proxy = proxy_url, curl = curl_path)
    }

    fn wget_wrapper(&self, proxy_url: &str) -> String {
        let wget_path = crate::path_resolver::ToolPaths::wget_path().to_string_lossy().to_string();
        format!(r#"#!/bin/bash
ARGS=()
for arg in "$@"; do
    if [[ "$arg" =~ ^https://github\.com/.+/releases/download/ ]]; then
        ARGS+=("{proxy}${{arg}}")
    else
        ARGS+=("$arg")
    fi
done
exec {wget} "${{ARGS[@]}}"
"#, proxy = proxy_url, wget = wget_path)
    }
}
