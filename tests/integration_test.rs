#[cfg(test)]
mod tests {
    use midoor::mirrors;
    use midoor::controller::MidoorConfig;

    #[test]
    fn test_all_mirrors_have_unique_ids() {
        let mirrors = mirrors::all_mirrors();
        let mut ids = std::collections::HashSet::new();
        for m in &mirrors {
            assert!(ids.insert(&m.source.id), "duplicate mirror id: {}", m.source.id);
        }
    }

    #[test]
    fn test_find_mirror_works() {
        let aliyun = mirrors::find_mirror("aliyun");
        assert!(aliyun.is_some());
        assert_eq!(aliyun.unwrap().source.name, "阿里云");

        let nonexistent = mirrors::find_mirror("nonexistent");
        assert!(nonexistent.is_none());
    }

    #[test]
    fn test_all_tools_listed() {
        let expected_tools: &[&str] = &[
            "npm", "nvm", "bun", "pip", "uv",
            "git", "github-release", "go", "cargo", "composer",
            "flutter", "playwright", "electron", "electron-builder",
            "homebrew", "docker",
        ];
        assert_eq!(mirrors::ALL_TOOLS.len(), expected_tools.len());
        for tool in expected_tools {
            assert!(mirrors::ALL_TOOLS.contains(tool), "missing tool: {}", tool);
        }
    }

    #[test]
    fn test_tool_display_name_known() {
        assert!(mirrors::tool_display_name("npm").contains("npm"));
        assert_eq!(mirrors::tool_display_name("unknown-tool"), "unknown");
    }

    #[test]
    fn test_mirror_source_struct() {
        let m = mirrors::find_mirror("tsinghua").unwrap();
        assert_eq!(m.source.id, "tsinghua");
        assert_eq!(m.source.name, "清华大学");
        assert!(!m.source.description.is_empty());
    }

    #[test]
    fn test_ustc_has_cargo() {
        let ustc = mirrors::find_mirror("ustc").unwrap();
        let has_cargo = ustc.tools.iter().any(|t| t.tool_name == "cargo");
        assert!(has_cargo, "USTC should have cargo config");
    }

    #[test]
    fn test_aliyun_has_electron() {
        let aliyun = mirrors::find_mirror("aliyun").unwrap();
        let has_electron = aliyun.tools.iter().any(|t| t.tool_name == "electron");
        assert!(has_electron, "Aliyun should have electron mirror");
    }

    #[test]
    fn test_midoor_config_default() {
        let config = MidoorConfig {
            default_mirror: "aliyun".into(),
            enabled_tools: None,
        };
        assert_eq!(config.default_mirror, "aliyun");
        assert!(config.enabled_tools.is_none());
    }

    #[test]
    fn test_tool_env_method_has_var() {
        let aliyun = mirrors::find_mirror("aliyun").unwrap();
        for tool in &aliyun.tools {
            if tool.method == "env" {
                assert!(tool.env_var.is_some(), "tool {} with env method must have env_var", tool.tool_name);
                assert!(!tool.env_value.is_empty(), "tool {} must have non-empty env_value", tool.tool_name);
            }
        }
    }
}
