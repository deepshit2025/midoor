use std::collections::HashMap;
use std::path::PathBuf;
use std::fs;

use serde::{Deserialize, Serialize};

use crate::git_manager::GitManager;
use crate::docker_manager::DockerManager;
use crate::env_manager::EnvManager;
use crate::config_managers::ConfigManagers;
use crate::shim_manager::ShimManager;
use crate::mirrors::{self, MirrorConfig, ToolMirrorConfig};

#[derive(Debug, Serialize, Deserialize)]
pub struct MidoorConfig {
    pub default_mirror: String,
    pub enabled_tools: Option<Vec<String>>,
}

impl MidoorConfig {
    pub fn load(midoor_dir: &PathBuf) -> Self {
        let config_path = midoor_dir.join("config.toml");
        if config_path.exists() {
            if let Ok(content) = fs::read_to_string(&config_path) {
                if let Ok(config) = toml::from_str::<MidoorConfig>(&content) {
                    return config;
                }
            }
        }
        MidoorConfig {
            default_mirror: "aliyun".into(),
            enabled_tools: None,
        }
    }

    pub fn save(&self, midoor_dir: &PathBuf) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        fs::create_dir_all(midoor_dir)?;
        let content = toml::to_string_pretty(self)?;
        fs::write(midoor_dir.join("config.toml"), content)?;
        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolSnapshot {
    pub tool_name: String,
    pub method: String,
    pub before: HashMap<String, Option<String>>,
    pub after: HashMap<String, Option<String>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub mirror_id: String,
    pub tools: Vec<ToolSnapshot>,
    pub skipped_tools: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MirrorSummary {
    pub id: String,
    pub name: String,
    pub description: String,
    pub tool_count: usize,
}

#[derive(Debug)]
pub struct StatusReport {
    pub enabled: bool,
    pub mirror_id: Option<String>,
    pub tools: Vec<ToolStatus>,
}

#[derive(Debug)]
pub struct ToolStatus {
    pub tool_name: String,
    pub display_name: String,
    pub status: ToolStatusKind,
    pub env_values: HashMap<String, Option<String>>,
}

#[derive(Debug)]
pub enum ToolStatusKind {
    Active,
    Skipped(String),
    Inactive,
}

pub struct Controller {
    midoor_dir: PathBuf,
    env_manager: EnvManager,
    config_managers: ConfigManagers,
    config: MidoorConfig,
}

impl Controller {
    pub fn new() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let midoor_dir = dirs::home_dir()
            .ok_or("cannot find home directory")?
            .join(".midoor");
        fs::create_dir_all(&midoor_dir)?;

        let platform = crate::platform::create_platform_env();
        let env_manager = EnvManager::new(platform, midoor_dir.clone());
        let config_managers = ConfigManagers::new(midoor_dir.clone());
        let config = MidoorConfig::load(&midoor_dir);

        Ok(Self {
            midoor_dir,
            env_manager,
            config_managers,
            config,
        })
    }

    pub fn enable(&mut self, mirror_id: Option<&str>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let id = mirror_id.map(|s| s.to_string()).unwrap_or_else(|| self.config.default_mirror.clone());

        let mirror = mirrors::find_mirror(&id)
            .ok_or_else(|| format!("unknown mirror source: {}", id))?;

        let snapshot_path = self.midoor_dir.join("snapshot.json");
        let previous_snapshot: Option<Snapshot> = if snapshot_path.exists() {
            fs::read_to_string(&snapshot_path).ok()
                .and_then(|c| serde_json::from_str(&c).ok())
        } else {
            None
        };

        let _current_env = self.env_manager.snapshot_envs();
        let mut tools_snapshots = Vec::new();
        let mut skipped = Vec::new();
        let mut changed = false;

        for tool in &mirror.tools {
            let before = self.capture_tool_state(&tool);
            let result = self.apply_tool(&mirror, &tool);

            match result {
                Ok(after) => {
                    if before != after {
                        changed = true;
                    }
                    if before != after || after.values().any(|v| v.is_some()) {
                        tools_snapshots.push(ToolSnapshot {
                            tool_name: tool.tool_name.clone(),
                            method: tool.method.clone(),
                            before,
                            after,
                        });
                    }
                }
                Err(e) => {
                    skipped.push(tool.tool_name.clone());
                    log::warn!("Skipped {}: {}", tool.tool_name, e);
                }
            }
        }

        if !changed && skipped.is_empty() {
            if previous_snapshot.as_ref().map(|s| &s.mirror_id) == Some(&id) {
                println!("已启用 {}，无需变更", mirror.source.name);
                return Ok(());
            }
        }

        if let Some(ref prev) = previous_snapshot {
            for skipped_tool in &prev.skipped_tools {
                if !skipped.contains(skipped_tool) {
                    skipped.push(skipped_tool.clone());
                }
            }
        }

        let snapshot = Snapshot {
            mirror_id: id.clone(),
            tools: tools_snapshots,
            skipped_tools: skipped.clone(),
        };

        let json = serde_json::to_string_pretty(&snapshot)?;
        fs::write(&snapshot_path, json)?;

        self.config.default_mirror = id;
        self.config.save(&self.midoor_dir)?;

        println!("✅ 已启用 {} 镜像", mirror.source.name);
        let applied_count = snapshot.tools.len();
        let skipped_count = snapshot.skipped_tools.len();
        if applied_count > 0 {
            println!("   已配置 {} 个工具", applied_count);
        }
        if skipped_count > 0 {
            for s in &snapshot.skipped_tools {
                println!("   ⚠ {} 未安装，已跳过", mirrors::tool_display_name(s));
            }
        }

        Ok(())
    }

    pub fn disable(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let snapshot_path = self.midoor_dir.join("snapshot.json");

        if !snapshot_path.exists() {
            println!("MIDOOR 尚未启用");
            return Ok(());
        }

        let content = fs::read_to_string(&snapshot_path)?;
        let snapshot: Snapshot = serde_json::from_str(&content)?;

        for tool_snap in &snapshot.tools {
            self.rollback_tool(tool_snap)?;
        }

        fs::remove_file(&snapshot_path)?;

        println!("✅ 已关闭所有镜像，系统已恢复原状");
        Ok(())
    }

    pub fn switch(&mut self, mirror_id: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let snapshot_path = self.midoor_dir.join("snapshot.json");

        let (old_mirror_id, existing_snapshot) = if snapshot_path.exists() {
            let content = fs::read_to_string(&snapshot_path)?;
            let snap: Snapshot = serde_json::from_str(&content)?;
            (snap.mirror_id.clone(), Some(snap))
        } else {
            (self.config.default_mirror.clone(), None)
        };

        let new_mirror = mirrors::find_mirror(mirror_id)
            .ok_or_else(|| format!("unknown mirror source: {}", mirror_id))?;
        let old_mirror = mirrors::find_mirror(&old_mirror_id);

        let mut new_tools: HashMap<&str, &ToolMirrorConfig> = HashMap::new();
        for tool in &new_mirror.tools {
            new_tools.insert(tool.tool_name.as_str(), tool);
        }

        let old_tools: HashMap<&str, &ToolMirrorConfig> = old_mirror.as_ref()
            .map(|m| m.tools.iter().map(|t| (t.tool_name.as_str(), t)).collect())
            .unwrap_or_default();

        let mut updated = Vec::new();
        let mut kept = Vec::new();
        let mut tools_snapshots = Vec::new();
        let mut skipped = Vec::new();

        let used_tools: std::collections::HashSet<&str> = new_tools.keys()
            .chain(old_tools.keys())
            .copied()
            .collect();

        for tool_name in used_tools {
            let before = self.capture_tool_config(tool_name);

            if let Some(new_tool) = new_tools.get(tool_name) {
                match self.apply_tool(&new_mirror, new_tool) {
                    Ok(after) => {
                        updated.push(tool_name);
                        if before != after || after.values().any(|v| v.is_some()) {
                            tools_snapshots.push(ToolSnapshot {
                                tool_name: tool_name.to_string(),
                                method: new_tool.method.clone(),
                                before,
                                after,
                            });
                        }
                    }
                    Err(_) => {
                        skipped.push(tool_name.to_string());
                    }
                }
            } else if let Some(old_tool) = old_tools.get(tool_name) {
                kept.push(tool_name);
                let after = self.capture_tool_config(tool_name);
                if before != after || after.values().any(|v| v.is_some()) {
                    tools_snapshots.push(ToolSnapshot {
                        tool_name: tool_name.to_string(),
                        method: old_tool.method.clone(),
                        before,
                        after,
                    });
                }
            }
        }

        if let Some(ref existing) = existing_snapshot {
            for s in &existing.skipped_tools {
                if !skipped.contains(s) {
                    skipped.push(s.clone());
                }
            }
        }

        let snapshot = Snapshot {
            mirror_id: mirror_id.to_string(),
            tools: tools_snapshots,
            skipped_tools: skipped,
        };

        let json = serde_json::to_string_pretty(&snapshot)?;
        fs::write(&snapshot_path, json)?;

        self.config.default_mirror = mirror_id.to_string();
        self.config.save(&self.midoor_dir)?;

        println!("✅ 已切换至 {}（{} 个工具更新，{} 个保持原配置）",
            new_mirror.source.name, updated.len(), kept.len());

        Ok(())
    }

    pub fn list_mirrors(&self) -> Vec<MirrorSummary> {
        mirrors::all_mirrors().iter().map(|m| MirrorSummary {
            id: m.source.id.clone(),
            name: m.source.name.clone(),
            description: m.source.description.clone(),
            tool_count: m.tools.len(),
        }).collect()
    }

    pub fn status(&self, tool_filter: Option<&str>) -> StatusReport {
        let snapshot_path = self.midoor_dir.join("snapshot.json");
        let (enabled, mirror_id, tool_snapshots, skipped_tools) = if snapshot_path.exists() {
            if let Ok(content) = fs::read_to_string(&snapshot_path) {
                if let Ok(snap) = serde_json::from_str::<Snapshot>(&content) {
                    (true, Some(snap.mirror_id), Some(snap.tools), Some(snap.skipped_tools))
                } else {
                    (false, None, None, None)
                }
            } else {
                (false, None, None, None)
            }
        } else {
            (false, None, None, None)
        };

        let mut tools_status = Vec::new();
        if let (Some(ref tools), Some(ref skipped)) = (&tool_snapshots, &skipped_tools) {

            for tool_snap in tools {
                let mut env_values = HashMap::new();
                for (key, val) in &tool_snap.after {
                    env_values.insert(key.clone(), val.clone());
                }
                tools_status.push(ToolStatus {
                    tool_name: tool_snap.tool_name.clone(),
                    display_name: mirrors::tool_display_name(&tool_snap.tool_name).to_string(),
                    status: ToolStatusKind::Active,
                    env_values,
                });
            }

            for skipped_name in skipped {
                tools_status.push(ToolStatus {
                    tool_name: skipped_name.clone(),
                    display_name: mirrors::tool_display_name(skipped_name).to_string(),
                    status: ToolStatusKind::Skipped("工具未安装，已跳过".into()),
                    env_values: HashMap::new(),
                });
            }
        }

        if let Some(filter) = tool_filter {
            tools_status.retain(|t| t.tool_name == filter || t.display_name.contains(filter));
        }

        StatusReport {
            enabled,
            mirror_id,
            tools: tools_status,
        }
    }

    // Helper methods
    fn capture_tool_config(&self, tool_name: &str) -> HashMap<String, Option<String>> {
        let mut state = HashMap::new();
        if let Some(mirror) = mirrors::find_mirror(&self.config.default_mirror) {
            if let Some(tool) = mirror.tools.iter().find(|t| t.tool_name == tool_name) {
                if let Some(ref var) = tool.env_var {
                    state.insert(var.clone(), std::env::var(var).ok());
                }
                for (key, _) in &tool.extra_env {
                    state.insert(key.clone(), std::env::var(key).ok());
                }
            }
        }
        state
    }

    fn capture_tool_state(&self, tool: &ToolMirrorConfig) -> HashMap<String, Option<String>> {
        let mut state = HashMap::new();
        if let Some(ref var) = tool.env_var {
            state.insert(var.clone(), std::env::var(var).ok());
        }
        for (key, _) in &tool.extra_env {
            state.insert(key.clone(), std::env::var(key).ok());
        }
        state
    }

    fn apply_tool(&self, _mirror: &MirrorConfig, tool: &ToolMirrorConfig)
        -> Result<HashMap<String, Option<String>>, Box<dyn std::error::Error + Send + Sync>>
    {
        let mut after = HashMap::new();

        match tool.method.as_str() {
            "env" => {
                self.env_manager.apply_tool_env(tool)?;
                if let Some(ref var) = tool.env_var {
                    after.insert(var.clone(), Some(tool.env_value.clone()));
                }
                for (key, val) in &tool.extra_env {
                    after.insert(key.clone(), Some(val.clone()));
                }
            }
            "git" => {
                if ToolMirrorConfig::check_tool_available("git") {
                    let gm = GitManager::new(self.midoor_dir.clone(), &tool.env_value);
                    gm.apply()?;
                    after.insert("url.insteadOf".into(), Some(tool.env_value.clone()));
                } else {
                    return Err(format!("{} not installed", tool.tool_name).into());
                }
            }
            "config_file" => {
                if ToolMirrorConfig::check_tool_available(&tool.tool_name) {
                    self.config_managers.apply(tool)?;
                    after.insert("config_file".into(), Some(tool.env_value.clone()));
                } else {
                    return Err(format!("{} not installed", tool.tool_name).into());
                }
            }
            "docker" => {
                if DockerManager::check_available() {
                    let mut dm = DockerManager::new(self.midoor_dir.clone());
                    dm.set_mirror(&tool.env_value);
                    dm.apply()?;
                    after.insert("registry-mirror".into(), Some(tool.env_value.clone()));
                } else {
                    return Err("Docker not installed".into());
                }
            }
            "shim" => {
                let sm = ShimManager::new(self.midoor_dir.clone());
                sm.apply(&tool.env_value)?;
                after.insert("PATH_shim".into(), Some("enabled".into()));
            }
            _ => {
                return Err(format!("unknown method: {}", tool.method).into());
            }
        }

        Ok(after)
    }

    fn rollback_tool(&self, tool_snap: &ToolSnapshot) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        match tool_snap.method.as_str() {
            "env" => {
                let env_backup: HashMap<String, Option<String>> = tool_snap.before.clone();
                let platform = crate::platform::create_platform_env();
                platform.restore(&env_backup)?;
            }
            "git" => {
                let url = tool_snap.after.get("url.insteadOf")
                    .and_then(|v| v.as_deref())
                    .unwrap_or("https://hub.fastgit.xyz/");
                let gm = GitManager::new(self.midoor_dir.clone(), url);
                gm.rollback()?;
            }
            "config_file" => {
                if let Some(mirror) = mirrors::find_mirror(&self.config.default_mirror) {
                    if let Some(tool) = mirror.tools.iter().find(|t| t.tool_name == tool_snap.tool_name) {
                        self.config_managers.rollback(tool)?;
                    }
                }
            }
            "docker" => {
                let dm = DockerManager::new(self.midoor_dir.clone());
                dm.rollback()?;
            }
            "shim" => {
                let sm = ShimManager::new(self.midoor_dir.clone());
                sm.disable()?;
            }
            _ => {}
        }
        Ok(())
    }
}
