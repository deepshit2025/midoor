use std::collections::HashMap;
use std::io;
use winreg::enums::*;
use winreg::RegKey;
use windows_sys::Win32::UI::WindowsAndMessaging::{SendMessageTimeoutW, WM_SETTINGCHANGE, SMTO_ABORTIFHUNG, HWND_BROADCAST};

use super::{PlatformEnv, Result};

pub struct WindowsPlatformEnv;

impl WindowsPlatformEnv {
    pub fn new() -> Self {
        Self
    }

    fn hkcu_env() -> io::Result<RegKey> {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags("Environment", KEY_READ | KEY_WRITE)
    }

    fn broadcast() {
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0,
                0,
                SMTO_ABORTIFHUNG,
                5000,
                std::ptr::null_mut(),
            );
        }
    }
}

impl PlatformEnv for WindowsPlatformEnv {
    fn set_env(&self, key: &str, value: &str) -> Result<()> {
        let env = Self::hkcu_env()?;
        env.set_value(key, &value)?;
        Self::broadcast();
        Ok(())
    }

    fn set_envs(&self, vars: &[(String, String)]) -> Result<()> {
        let env = Self::hkcu_env()?;
        for (key, value) in vars {
            env.set_value(key, value)?;
            std::env::set_var(key, value);
        }
        Self::broadcast();
        Ok(())
    }

    fn unset_env(&self, key: &str) -> Result<()> {
        let env = Self::hkcu_env()?;
        if env.get_raw_value(key).is_ok() {
            env.delete_value(key)?;
        }
        std::env::remove_var(key);
        Self::broadcast();
        Ok(())
    }

    fn unset_envs(&self, keys: &[String]) -> Result<()> {
        let env = Self::hkcu_env()?;
        for key in keys {
            if env.get_raw_value(key).is_ok() {
                env.delete_value(key)?;
            }
            std::env::remove_var(key);
        }
        Self::broadcast();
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
        let env = Self::hkcu_env()?;
        for (key, value) in snapshot {
            match value {
                Some(v) => {
                    env.set_value(key, v)?;
                    std::env::set_var(key, v);
                }
                None => {
                    if env.get_raw_value(key).is_ok() {
                        env.delete_value(key)?;
                    }
                    std::env::remove_var(key);
                }
            }
        }
        Self::broadcast();
        Ok(())
    }
}
