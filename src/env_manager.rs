use std::collections::HashMap;
use std::path::PathBuf;

use crate::platform::{PlatformEnv, Result};

pub struct EnvManager {
    platform: Box<dyn PlatformEnv>,
    midoor_dir: PathBuf,
}

impl EnvManager {
    pub fn new(platform: Box<dyn PlatformEnv>, midoor_dir: PathBuf) -> Self {
        Self { platform, midoor_dir }
    }

    pub fn get_env(&self, key: &str) -> Option<String> {
        self.platform.get_env(key)
    }

    pub fn set_envs(&self, vars: &[(String, String)]) -> Result<()> {
        self.platform.set_envs(vars)
    }

    pub fn unset_envs(&self, keys: &[String]) -> Result<()> {
        self.platform.unset_envs(keys)
    }

    pub fn snapshot_envs(&self) -> HashMap<String, Option<String>> {
        self.platform.snapshot()
    }

    pub fn restore_envs(&self, snapshot: &HashMap<String, Option<String>>) -> Result<()> {
        self.platform.restore(snapshot)
    }

    pub fn tool_env_vars(tool: &super::mirrors::ToolMirrorConfig) -> Vec<(String, String)> {
        let mut vars = Vec::new();
        if let Some(ref env_var) = tool.env_var {
            vars.push((env_var.clone(), tool.env_value.clone()));
        }
        vars.extend(tool.extra_env.clone());
        vars
    }

    pub fn apply_tool_env(&self, tool: &super::mirrors::ToolMirrorConfig) -> Result<()> {
        let vars = Self::tool_env_vars(tool);
        if !vars.is_empty() {
            self.platform.set_envs(&vars)?;
        }
        Ok(())
    }

    pub fn rollback_tool_env(&self, tool: &super::mirrors::ToolMirrorConfig) -> Result<()> {
        let mut keys = Vec::new();
        if let Some(ref env_var) = tool.env_var {
            keys.push(env_var.clone());
        }
        for (key, _) in &tool.extra_env {
            keys.push(key.clone());
        }
        if !keys.is_empty() {
            self.platform.unset_envs(&keys)?;
        }
        Ok(())
    }
}
