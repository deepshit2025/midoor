use std::collections::HashMap;

use super::{PlatformEnv, Result};

pub struct MacOSPlatformEnv;

impl MacOSPlatformEnv {
    pub fn new() -> Self {
        Self
    }
}

impl PlatformEnv for MacOSPlatformEnv {
    fn set_env(&self, key: &str, value: &str) -> Result<()> {
        std::process::Command::new("launchctl")
            .args(["setenv", key, value])
            .output()?;
        Ok(())
    }

    fn set_envs(&self, vars: &[(String, String)]) -> Result<()> {
        for (key, value) in vars {
            self.set_env(key, value)?;
        }
        Ok(())
    }

    fn unset_env(&self, key: &str) -> Result<()> {
        std::process::Command::new("launchctl")
            .args(["unsetenv", key])
            .output()?;
        Ok(())
    }

    fn unset_envs(&self, keys: &[String]) -> Result<()> {
        for key in keys {
            self.unset_env(key)?;
        }
        Ok(())
    }

    fn get_env(&self, key: &str) -> Option<String> {
        std::env::var(key).ok()
    }

    fn snapshot(&self) -> HashMap<String, Option<String>> {
        let mut map = HashMap::new();
        for key in &["npm_config_registry", "NVM_NODEJS_ORG_MIRROR", "PIP_INDEX_URL",
                     "PIP_TRUSTED_HOST", "UV_DEFAULT_INDEX", "GOPROXY", "PUB_HOSTED_URL",
                     "FLUTTER_STORAGE_BASE_URL", "PLAYWRIGHT_DOWNLOAD_HOST", "ELECTRON_MIRROR",
                     "ELECTRON_BUILDER_BINARIES_MIRROR", "HOMEBREW_BOTTLE_DOMAIN",
                     "HOMEBREW_API_DOMAIN"] {
            map.insert(key.to_string(), std::env::var(key).ok());
        }
        map
    }

    fn restore(&self, snapshot: &HashMap<String, Option<String>>) -> Result<()> {
        for (key, value) in snapshot {
            match value {
                Some(v) => self.set_env(key, v)?,
                None => self.unset_env(key)?,
            }
        }
        Ok(())
    }
}
