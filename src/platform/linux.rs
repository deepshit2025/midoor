use std::collections::HashMap;

use super::{PlatformEnv, Result};

pub struct LinuxPlatformEnv;

impl LinuxPlatformEnv {
    pub fn new() -> Self {
        Self
    }
}

impl PlatformEnv for LinuxPlatformEnv {
    fn set_env(&self, _key: &str, _value: &str) -> Result<()> {
        Ok(())
    }

    fn set_envs(&self, _vars: &[(String, String)]) -> Result<()> {
        Ok(())
    }

    fn unset_env(&self, _key: &str) -> Result<()> {
        Ok(())
    }

    fn unset_envs(&self, _keys: &[String]) -> Result<()> {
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

    fn restore(&self, _snapshot: &HashMap<String, Option<String>>) -> Result<()> {
        Ok(())
    }
}
