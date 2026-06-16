use std::path::PathBuf;

pub struct GitManager {
    mirror_url: String,
    original_url: String,
    snapshot_file: PathBuf,
}

impl GitManager {
    pub fn new(midoor_dir: PathBuf, mirror_url: &str) -> Self {
        Self {
            mirror_url: mirror_url.to_string(),
            original_url: "https://github.com/".to_string(),
            snapshot_file: midoor_dir.join("git-snapshot.json"),
        }
    }

    pub fn tool_name(&self) -> &str {
        "git"
    }

    pub fn find_in_path() -> bool {
        let path = std::env::var_os("PATH").unwrap_or_default();
        std::env::split_paths(&path).any(|dir| {
            let base = dir.join("git");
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

    pub fn check_available() -> bool {
        if !Self::find_in_path() {
            return false;
        }
        std::process::Command::new("git")
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    pub fn is_active(&self) -> bool {
        let output = std::process::Command::new("git")
            .args(["config", "--global", "--get-all", "url.https://hub.fastgit.xyz/.insteadOf"])
            .output();
        match output {
            Ok(out) => String::from_utf8_lossy(&out.stdout).contains("https://github.com/"),
            Err(_) => false,
        }
    }

    pub fn apply(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let output = std::process::Command::new("git")
            .args([
                "config", "--global",
                &format!("url.{}.insteadOf", self.mirror_url),
                &self.original_url,
            ])
            .output()?;
        if !output.status.success() {
            return Err(format!("git config failed: {}", String::from_utf8_lossy(&output.stderr)).into());
        }
        Ok(())
    }

    pub fn rollback(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let output = std::process::Command::new("git")
            .args([
                "config", "--global", "--unset",
                &format!("url.{}.insteadOf", self.mirror_url),
            ])
            .output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if !stderr.contains("does not exist") && !stderr.contains("not found") {
                return Err(format!("git config --unset failed: {}", stderr).into());
            }
        }
        Ok(())
    }
}
