use std::collections::HashMap;
use std::error::Error;

pub type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

pub trait PlatformEnv: Send + Sync {
    fn set_env(&self, key: &str, value: &str) -> Result<()>;
    fn set_envs(&self, vars: &[(String, String)]) -> Result<()>;
    fn unset_env(&self, key: &str) -> Result<()>;
    fn unset_envs(&self, keys: &[String]) -> Result<()>;
    fn get_env(&self, key: &str) -> Option<String>;
    fn snapshot(&self) -> HashMap<String, Option<String>>;
    fn restore(&self, snapshot: &HashMap<String, Option<String>>) -> Result<()>;
}

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::WindowsPlatformEnv;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::MacOSPlatformEnv;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::LinuxPlatformEnv;

pub fn create_platform_env() -> Box<dyn PlatformEnv> {
    #[cfg(target_os = "windows")]
    { Box::new(WindowsPlatformEnv::new()) }
    #[cfg(target_os = "macos")]
    { Box::new(MacOSPlatformEnv::new()) }
    #[cfg(target_os = "linux")]
    { Box::new(LinuxPlatformEnv::new()) }
}
