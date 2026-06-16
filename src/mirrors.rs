use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MirrorSource {
    pub id: String,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolMirrorConfig {
    pub tool_name: String,
    pub method: String,
    pub env_var: Option<String>,
    pub env_value: String,
    pub extra_env: Vec<(String, String)>,
    pub config_file: Option<String>,
    pub config_content: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MirrorConfig {
    pub source: MirrorSource,
    pub tools: Vec<ToolMirrorConfig>,
}

pub fn all_mirrors() -> Vec<MirrorConfig> {
    vec![
        // ====================================================================
        // 阿里云镜像
        // ====================================================================
        MirrorConfig {
            source: MirrorSource {
                id: "aliyun".into(),
                name: "阿里云".into(),
                description: "阿里巴巴开源镜像站（速度快，支持二进制镜像，推荐）".into(),
            },
            tools: vec![
                ToolMirrorConfig {
                    tool_name: "npm".into(),
                    method: "env".into(),
                    env_var: Some("npm_config_registry".into()),
                    env_value: "https://registry.npmmirror.com/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "nvm".into(),
                    method: "env".into(),
                    env_var: Some("NVM_NODEJS_ORG_MIRROR".into()),
                    env_value: "https://npmmirror.com/mirrors/node".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "bun".into(),
                    method: "env".into(),
                    env_var: Some("npm_config_registry".into()),
                    env_value: "https://registry.npmmirror.com/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "pip".into(),
                    method: "env".into(),
                    env_var: Some("PIP_INDEX_URL".into()),
                    env_value: "https://mirrors.aliyun.com/pypi/simple/".into(),
                    extra_env: vec![(
                        "PIP_TRUSTED_HOST".into(),
                        "mirrors.aliyun.com".into(),
                    )],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "uv".into(),
                    method: "env".into(),
                    env_var: Some("UV_DEFAULT_INDEX".into()),
                    env_value: "https://mirrors.aliyun.com/pypi/simple/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "git".into(),
                    method: "git".into(),
                    env_var: None,
                    env_value: "https://hub.fastgit.xyz/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "github-release".into(),
                    method: "shim".into(),
                    env_var: None,
                    env_value: "https://ghproxy.net/https://github.com/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "go".into(),
                    method: "env".into(),
                    env_var: Some("GOPROXY".into()),
                    env_value: "https://goproxy.cn,direct".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "composer".into(),
                    method: "config_file".into(),
                    env_var: None,
                    env_value: "https://mirrors.aliyun.com/composer/".into(),
                    extra_env: vec![],
                    config_file: Some(".composer/config.json".into()),
                    config_content: Some(r#"{
    "repositories": {
        "packagist": {
            "type": "composer",
            "url": "https://mirrors.aliyun.com/composer/"
        }
    }
}"#.into()),
                },
                ToolMirrorConfig {
                    tool_name: "flutter".into(),
                    method: "env".into(),
                    env_var: Some("PUB_HOSTED_URL".into()),
                    env_value: "https://pub.flutter-io.cn".into(),
                    extra_env: vec![(
                        "FLUTTER_STORAGE_BASE_URL".into(),
                        "https://storage.flutter-io.cn".into(),
                    )],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "playwright".into(),
                    method: "env".into(),
                    env_var: Some("PLAYWRIGHT_DOWNLOAD_HOST".into()),
                    env_value: "https://npmmirror.com/mirrors/playwright".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "electron".into(),
                    method: "env".into(),
                    env_var: Some("ELECTRON_MIRROR".into()),
                    env_value: "https://npmmirror.com/mirrors/electron/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "electron-builder".into(),
                    method: "env".into(),
                    env_var: Some("ELECTRON_BUILDER_BINARIES_MIRROR".into()),
                    env_value: "https://npmmirror.com/mirrors/electron-builder-binaries/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "homebrew".into(),
                    method: "env".into(),
                    env_var: Some("HOMEBREW_BOTTLE_DOMAIN".into()),
                    env_value: "https://mirrors.aliyun.com/homebrew/homebrew-bottles".into(),
                    extra_env: vec![
                        ("HOMEBREW_API_DOMAIN".into(), "https://mirrors.aliyun.com/homebrew/homebrew-bottles".into()),
                    ],
                    config_file: None, config_content: None,
                },
            ],
        },

        // ====================================================================
        // 腾讯云镜像
        // ====================================================================
        MirrorConfig {
            source: MirrorSource {
                id: "tencent".into(),
                name: "腾讯云".into(),
                description: "腾讯云开源镜像站".into(),
            },
            tools: vec![
                ToolMirrorConfig {
                    tool_name: "npm".into(),
                    method: "env".into(),
                    env_var: Some("npm_config_registry".into()),
                    env_value: "https://mirrors.cloud.tencent.com/npm/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "bun".into(),
                    method: "env".into(),
                    env_var: Some("npm_config_registry".into()),
                    env_value: "https://mirrors.cloud.tencent.com/npm/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "nvm".into(),
                    method: "env".into(),
                    env_var: Some("NVM_NODEJS_ORG_MIRROR".into()),
                    env_value: "https://mirrors.cloud.tencent.com/nodejs-release/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "pip".into(),
                    method: "env".into(),
                    env_var: Some("PIP_INDEX_URL".into()),
                    env_value: "https://mirrors.cloud.tencent.com/pypi/simple/".into(),
                    extra_env: vec![(
                        "PIP_TRUSTED_HOST".into(),
                        "mirrors.cloud.tencent.com".into(),
                    )],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "uv".into(),
                    method: "env".into(),
                    env_var: Some("UV_DEFAULT_INDEX".into()),
                    env_value: "https://mirrors.cloud.tencent.com/pypi/simple/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "go".into(),
                    method: "env".into(),
                    env_var: Some("GOPROXY".into()),
                    env_value: "https://mirrors.cloud.tencent.com/go/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "github-release".into(),
                    method: "shim".into(),
                    env_var: None,
                    env_value: "https://ghproxy.net/https://github.com/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "git".into(),
                    method: "git".into(),
                    env_var: None,
                    env_value: "https://hub.fastgit.xyz/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
            ],
        },

        // ====================================================================
        // 清华大学 TUNA 镜像
        // ====================================================================
        MirrorConfig {
            source: MirrorSource {
                id: "tsinghua".into(),
                name: "清华大学".into(),
                description: "清华大学 TUNA 镜像站（全面、稳定）".into(),
            },
            tools: vec![
                ToolMirrorConfig {
                    tool_name: "npm".into(),
                    method: "env".into(),
                    env_var: Some("npm_config_registry".into()),
                    env_value: "https://mirrors.tuna.tsinghua.edu.cn/npm/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "bun".into(),
                    method: "env".into(),
                    env_var: Some("npm_config_registry".into()),
                    env_value: "https://mirrors.tuna.tsinghua.edu.cn/npm/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "nvm".into(),
                    method: "env".into(),
                    env_var: Some("NVM_NODEJS_ORG_MIRROR".into()),
                    env_value: "https://mirrors.tuna.tsinghua.edu.cn/nodejs-release/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "pip".into(),
                    method: "env".into(),
                    env_var: Some("PIP_INDEX_URL".into()),
                    env_value: "https://pypi.tuna.tsinghua.edu.cn/simple/".into(),
                    extra_env: vec![(
                        "PIP_TRUSTED_HOST".into(),
                        "pypi.tuna.tsinghua.edu.cn".into(),
                    )],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "uv".into(),
                    method: "env".into(),
                    env_var: Some("UV_DEFAULT_INDEX".into()),
                    env_value: "https://pypi.tuna.tsinghua.edu.cn/simple/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "go".into(),
                    method: "env".into(),
                    env_var: Some("GOPROXY".into()),
                    env_value: "https://mirrors.tuna.tsinghua.edu.cn/go/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "flutter".into(),
                    method: "env".into(),
                    env_var: Some("PUB_HOSTED_URL".into()),
                    env_value: "https://mirrors.tuna.tsinghua.edu.cn/dart-pub/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "github-release".into(),
                    method: "shim".into(),
                    env_var: None,
                    env_value: "https://ghproxy.net/https://github.com/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "git".into(),
                    method: "git".into(),
                    env_var: None,
                    env_value: "https://hub.fastgit.xyz/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
            ],
        },

        // ====================================================================
        // 中科大 USTC 镜像
        // ====================================================================
        MirrorConfig {
            source: MirrorSource {
                id: "ustc".into(),
                name: "中科大".into(),
                description: "中国科学技术大学镜像站（支持 Rust/Cargo）".into(),
            },
            tools: vec![
                ToolMirrorConfig {
                    tool_name: "npm".into(),
                    method: "env".into(),
                    env_var: Some("npm_config_registry".into()),
                    env_value: "https://npmreg.mirrors.ustc.edu.cn/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "bun".into(),
                    method: "env".into(),
                    env_var: Some("npm_config_registry".into()),
                    env_value: "https://npmreg.mirrors.ustc.edu.cn/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "nvm".into(),
                    method: "env".into(),
                    env_var: Some("NVM_NODEJS_ORG_MIRROR".into()),
                    env_value: "https://mirrors.ustc.edu.cn/nodejs-release/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "pip".into(),
                    method: "env".into(),
                    env_var: Some("PIP_INDEX_URL".into()),
                    env_value: "https://pypi.mirrors.ustc.edu.cn/simple/".into(),
                    extra_env: vec![(
                        "PIP_TRUSTED_HOST".into(),
                        "pypi.mirrors.ustc.edu.cn".into(),
                    )],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "uv".into(),
                    method: "env".into(),
                    env_var: Some("UV_DEFAULT_INDEX".into()),
                    env_value: "https://pypi.mirrors.ustc.edu.cn/simple/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "cargo".into(),
                    method: "config_file".into(),
                    env_var: None,
                    env_value: "sparse+https://mirrors.ustc.edu.cn/crates.io-index/".into(),
                    extra_env: vec![],
                    config_file: Some(".cargo/config.toml".into()),
                    config_content: Some(r#"[source.crates-io]
replace-with = "ustc"

[source.ustc]
registry = "sparse+https://mirrors.ustc.edu.cn/crates.io-index/""#.into()),
                },
                ToolMirrorConfig {
                    tool_name: "go".into(),
                    method: "env".into(),
                    env_var: Some("GOPROXY".into()),
                    env_value: "https://mirrors.ustc.edu.cn/go/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "homebrew".into(),
                    method: "env".into(),
                    env_var: Some("HOMEBREW_BOTTLE_DOMAIN".into()),
                    env_value: "https://mirrors.ustc.edu.cn/homebrew-bottles".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "github-release".into(),
                    method: "shim".into(),
                    env_var: None,
                    env_value: "https://ghproxy.net/https://github.com/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                ToolMirrorConfig {
                    tool_name: "git".into(),
                    method: "git".into(),
                    env_var: None,
                    env_value: "https://hub.fastgit.xyz/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
            ],
        },
    ]
}

pub const ALL_TOOLS: &[&str] = &[
    "npm", "nvm", "bun", "pip", "uv",
    "git", "github-release", "go", "cargo", "composer",
    "flutter", "playwright", "electron", "electron-builder",
    "homebrew", "docker",
];

pub fn tool_display_name(tool: &str) -> &'static str {
    match tool {
        "npm"              => "npm (JS/Node)",
        "nvm"              => "nvm (Node 版本管理)",
        "bun"              => "bun (JS 运行时)",
        "pip"              => "pip (Python)",
        "uv"               => "uv (Python)",
        "git"              => "git clone (GitHub)",
        "github-release"   => "GitHub Releases (通用代理)",
        "go"               => "Go modules",
        "cargo"            => "Cargo (Rust)",
        "composer"         => "Composer (PHP)",
        "flutter"          => "Flutter/Dart",
        "playwright"       => "Playwright (浏览器)",
        "electron"         => "Electron (桌面)",
        "electron-builder" => "electron-builder (打包)",
        "homebrew"         => "Homebrew (macOS)",
        "docker"           => "Docker",
        _                  => "unknown",
    }
}

pub fn find_mirror(id: &str) -> Option<MirrorConfig> {
    all_mirrors().into_iter().find(|m| m.source.id == id)
}
