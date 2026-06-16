# MIDOOR (镜像门) Rust 实现计划

> **For Hermes:** 使用 subagent-driven-development 逐任务执行本计划。

**目标：** 用 Rust 开发跨平台（Windows / macOS / Linux）系统级镜像源切换工具，无需修改项目配置，一键将包管理器 URL 重定向到国内镜像。

**名字含义：** **MIDOOR** = **MI**rror + D**OOR**（镜像门）— 打开这扇门，所有依赖自动走镜像。

**Logo：** 两个挨在一起的圆。左圆水波纹（慢），右圆闪电 ⚡（快）。

```
  ┌──────┐  ┌──────┐
 ╱  ﹏﹏  ╲╱  ╲⚡╱  ╲
│        │  │   ╱   │    慢 → 快，通过镜像门
 ╲      ╱  ╲      ╱
  └──────┘  └──────┘
      慢         快
```

- SVG: `~/projects/midoor/midoor-logo.svg`
- Excalidraw: [在线编辑](https://excalidraw.com/#json=eMv2uWUfhMg1Azo17YY1I,ZjSicEIRExdvBOZvISCG_Q)

**核心原则：**
- 🔒 **不侵入项目** — 不改任何 `package.json`、`.npmrc`、`pip.conf`、`Dockerfile`
- ♻️ **完全可逆** — 关闭后一切恢复原状
- 🧩 **跨平台** — Windows、macOS、Linux 同一套代码
- 📦 **单二进制** — 零运行时依赖，下载即用

**技术选型：**

| 层面 | 选择 | 理由 |
|------|------|------|
| 语言 | Rust | 跨平台、系统级 API、单二进制、高性能 |
| CLI | `clap` | Rust 标准 CLI 解析器，支持派生宏 |
| 异步 | `tokio` | Rust 标准异步运行时 |
| HTTP 代理 | `hyper` 1.x | 高性能 HTTP 库（可选） |
| 序列化 | `serde` + `toml` | 配置持久化 |
| 平台抽象 | `#[cfg()]` + trait | 条件编译，差异部分隔离 |

**支持的包管理器（三平台统一）：**

| 包管理器 | 语言/生态 | 镜像策略 | 实现机制 |
|---------|----------|---------|---------|
| **npm / yarn / pnpm** | JavaScript/Node | `registry.npmjs.org` ⇒ `registry.npmmirror.com` | 环境变量 `npm_config_registry` |
| **pip / poetry** | Python | `pypi.org` ⇒ `mirrors.aliyun.com/pypi/simple/` | 环境变量 `PIP_INDEX_URL` |
| **uv** | Python | `pypi.org` ⇒ `pypi.tuna.tsinghua.edu.cn/simple` | 环境变量 `UV_DEFAULT_INDEX` |
| **nvm** | Node.js 版本管理 | `nodejs.org/dist` ⇒ `npmmirror.com/mirrors/node` | 环境变量 `NVM_NODEJS_ORG_MIRROR` |
| **git clone** | 通用 (GitHub) | `github.com` ⇒ `hub.fastgit.xyz` | `git config --global url.insteadOf` |
| **Go modules** | Go | `proxy.golang.org` ⇒ `goproxy.cn` | 环境变量 `GOPROXY` |
| **Cargo** | 🦀 Rust | `crates.io` ⇒ `mirrors.ustc.edu.cn/crates.io-index` | `~/.cargo/config.toml` 源替换 |
| **Composer** | 🐘 PHP | `packagist.org` ⇒ `mirrors.aliyun.com/composer/` | `~/.composer/config.json` 全局配置 |
| **Flutter / Dart** | 📱 Dart | `pub.dev` ⇒ `mirrors.aliyun.com/dart-pub/` | 环境变量 `PUB_HOSTED_URL` |
| **bun** | JavaScript 运行时 | 包 registry + GitHub 二进制 | 环境变量 `npm_config_registry`（与 npm 共用） |
| **Playwright** | 浏览器自动化 | `playwright.azureedge.net` ⇒ `npmmirror.com/mirrors/playwright` | 环境变量 `PLAYWRIGHT_DOWNLOAD_HOST` |
| **Electron** | 桌面框架 | `github.com/electron/electron` ⇒ `npmmirror.com/mirrors/electron` | 环境变量 `ELECTRON_MIRROR` |
| **electron-builder** | Electron 打包 | `github.com/electron-userland` ⇒ `npmmirror.com/mirrors/electron-builder-binaries` | 环境变量 `ELECTRON_BUILDER_BINARIES_MIRROR` |
| **Homebrew** | 🍺 macOS 包 | `github.com/Homebrew` ⇒ `mirrors.ustc.edu.cn/homebrew` | 环境变量 `HOMEBREW_BOTTLE_DOMAIN` |
|| **Docker** | 容器 | `docker.io` ⇒ `docker.mirrors.ustc.edu.cn` | daemon.json registry-mirrors |
|| **GitHub Releases** | 通用二进制下载 | `github.com/*/releases/download/*` ⇒ `ghproxy.net` | PATH shim 拦截 curl/wget，重写 Release URL |
|
---

## 项目结构

```
midoor/
├── Cargo.toml
├── src/
│   ├── main.rs                # 入口：CLI 命令解析 (clap)
│   ├── mirrors.rs             # 镜像源配置数据（全部 16 种工具）
│   ├── controller.rs          # 核心控制器：协调所有模块
│   ├── env_manager.rs         # 环境变量工具（统一接口）
│   ├── shim_manager.rs        # PATH 包装脚本（curl/wget 拦截 GitHub Release URL + sudo/已开终端/项目配置覆盖）
│   ├── config_managers.rs     # 配置文件管理器（Cargo/Composer/Docker）
│   ├── git_manager.rs         # Git insteadOf 管理
│   ├── docker_manager.rs      # Docker daemon 配置
│   ├── proxy.rs               # 本地 HTTP 代理（可选）
│   ├── path_resolver.rs       # 统一路径查找（环境变量 → 自治愈 → 默认 fallback）
│   └── platform/
│       ├── mod.rs             # Platform trait
│       ├── windows.rs         # Windows: winreg HKCU\Environment
│       ├── macos.rs           # macOS: launchctl + shell profile
│       └── linux.rs           # Linux: shell profile + pam_env
└── tests/
    └── integration_test.rs    # 集成测试
```

---

## 任务详情

### Task 1: 安装 Rust 并创建项目骨架

**目标:** 搭建 Rust 开发环境和项目基础结构

**步骤 1: 安装 Rust**

```bash
# 访问 https://rustup.rs 或运行：
# Windows (在 PowerShell 中):
# $env:RUSTUP_DIST_SERVER="https://mirrors.ustc.edu.cn/rust-static"
# $env:RUSTUP_UPDATE_ROOT="https://mirrors.ustc.edu.cn/rust-static/rustup"
# curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 验证
rustc --version     # 预期: rustc 1.8x.x
cargo --version     # 预期: cargo 1.8x.x
```

**步骤 2: 配置 Rust 国内镜像（加速后续 crate 下载）**

```bash
# 创建或编辑 ~/.cargo/config.toml
mkdir -p ~/.cargo
cat > ~/.cargo/config.toml << 'EOF'
[source.crates-io]
replace-with = "ustc"

[source.ustc]
registry = "sparse+https://mirrors.ustc.edu.cn/crates.io-index/"
EOF
```

**步骤 3: 初始化 cargo 项目**

```bash
cargo new midoor
cd midoor
```

**步骤 4: 编写 Cargo.toml**

```toml
[package]
name = "midoor"
version = "0.1.0"
edition = "2021"
description = "系统级镜像源切换工具 🇨🇳 — 不侵入项目配置，一键切换国内镜像"
authors = ["MIDOOR"]

[dependencies]
# === CLI ===
clap = { version = "4", features = ["derive"] }

# === Async ===
tokio = { version = "1", features = ["full"] }

# === Serialization ===
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.8"

# === Logging ===
log = "0.4"
env_logger = "0.11"

# === Signal handling (crash-safe cleanup) ===
ctrlc = { version = "3", features = ["termination"] }

# === System ===
dirs = "6"

# === HTTP Proxy (optional) ===
# hyper = "1"
# hyper-util = { version = "0.1", features = ["tokio"] }
# http-body-util = "0.1"

# === Platform-specific ===
[target.'cfg(windows)'.dependencies]
winreg = "0.52"

[profile.release]
opt-level = "z"        # 最小体积
lto = true
strip = true
codegen-units = 1
```

**步骤 5: 验证编译**

```bash
cargo build
```

预期: 编译成功，生成 `target/debug/midoor.exe`

---

### Task 2: 镜像源配置模块 (mirrors.rs)

**目标:** 定义所有镜像源和工具配置的数据结构

**文件:**
- 创建: `src/mirrors.rs`

**步骤 1: 实现镜像配置结构体**

```rust
// src/mirrors.rs
use serde::{Deserialize, Serialize};

/// 单个镜像源的元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MirrorSource {
    pub id: String,
    pub name: String,
    pub description: String,
}

/// 单个工具在特定镜像源下的配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolMirrorConfig {
    pub tool_name: String,
    /// 配置方式: "env" (环境变量) | "config_file" (配置文件) | "git" (git config) | "docker" (docker daemon) | "shim" (PATH 包装脚本)
    pub method: String,
    /// 环境变量名称（仅 method="env" 时使用）
    pub env_var: Option<String>,
    /// 环境变量值 / 镜像URL
    pub env_value: String,
    /// 额外的环境变量
    pub extra_env: Vec<(String, String)>,
    /// 配置文件路径（相对用户 home 目录，仅 method="config_file" 时使用）
    pub config_file: Option<String>,
    /// 配置文件写入内容（仅 method="config_file" 时使用）
    pub config_content: Option<String>,
}

/// 完整镜像源及其所有工具配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MirrorConfig {
    pub source: MirrorSource,
    pub tools: Vec<ToolMirrorConfig>,
}

/// 所有预定义镜像源
pub fn all_mirrors() -> Vec<MirrorConfig> {
    vec![
        // ====================================================================
        // 阿里云镜像（npmmirror 由阿里维护，支持 Electron/Playwright 等二进制镜像）
        // ====================================================================
        MirrorConfig {
            source: MirrorSource {
                id: "aliyun".into(),
                name: "阿里云".into(),
                description: "阿里巴巴开源镜像站（速度快，支持二进制镜像，推荐）".into(),
            },
            tools: vec![
                // --- JS/Node ---
                ToolMirrorConfig {
                    tool_name: "npm".into(),
                    method: "env".into(),
                    env_var: Some("npm_config_registry".into()),
                    env_value: "https://registry.npmmirror.com/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                // --- nvm (Node 版本管理) ---
                ToolMirrorConfig {
                    tool_name: "nvm".into(),
                    method: "env".into(),
                    env_var: Some("NVM_NODEJS_ORG_MIRROR".into()),
                    env_value: "https://npmmirror.com/mirrors/node".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                // --- bun ---
                ToolMirrorConfig {
                    tool_name: "bun".into(),
                    method: "env".into(),
                    env_var: Some("npm_config_registry".into()),
                    env_value: "https://registry.npmmirror.com/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                // --- Python ---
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
                // --- uv ---
                ToolMirrorConfig {
                    tool_name: "uv".into(),
                    method: "env".into(),
                    env_var: Some("UV_DEFAULT_INDEX".into()),
                    env_value: "https://mirrors.aliyun.com/pypi/simple/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                // --- Git (通用) ---
                ToolMirrorConfig {
                    tool_name: "git".into(),
                    method: "git".into(),
                    env_var: None,
                    env_value: "https://hub.fastgit.xyz/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                // --- GitHub Releases (通用代理) ---
                ToolMirrorConfig {
                    tool_name: "github-release".into(),
                    method: "shim".into(),
                    env_var: None,
                    env_value: "https://ghproxy.net/https://github.com/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                // --- Go ---
                ToolMirrorConfig {
                    tool_name: "go".into(),
                    method: "env".into(),
                    env_var: Some("GOPROXY".into()),
                    env_value: "https://goproxy.cn,direct".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                // --- PHP: Composer ---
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
                // --- Flutter/Dart ---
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
                // --- Playwright 浏览器自动化 ---
                ToolMirrorConfig {
                    tool_name: "playwright".into(),
                    method: "env".into(),
                    env_var: Some("PLAYWRIGHT_DOWNLOAD_HOST".into()),
                    env_value: "https://npmmirror.com/mirrors/playwright".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                // --- Electron 桌面框架 ---
                ToolMirrorConfig {
                    tool_name: "electron".into(),
                    method: "env".into(),
                    env_var: Some("ELECTRON_MIRROR".into()),
                    env_value: "https://npmmirror.com/mirrors/electron/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                // --- electron-builder 打包工具 ---
                ToolMirrorConfig {
                    tool_name: "electron-builder".into(),
                    method: "env".into(),
                    env_var: Some("ELECTRON_BUILDER_BINARIES_MIRROR".into()),
                    env_value: "https://npmmirror.com/mirrors/electron-builder-binaries/".into(),
                    extra_env: vec![],
                    config_file: None, config_content: None,
                },
                // --- Homebrew (macOS) ---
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
                // --- GitHub Releases (通用代理) ---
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
                // --- GitHub Releases (通用代理) ---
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
                // --- Rust: Cargo ---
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
                // --- GitHub Releases (通用代理) ---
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

/// 所有支持的工具列表（按语言分类）
pub const ALL_TOOLS: &[&str] = &[
    "npm",              // JavaScript/Node
    "nvm",              // Node.js 版本管理
    "bun",              // JavaScript 运行时
    "pip",              // Python
    "uv",               // Python (uv)
    "git",              // 通用 (GitHub)
    "github-release",   // GitHub Releases 通用代理
    "go",               // Go
    "cargo",            // Rust 🦀
    "composer",         // PHP 🐘
    "flutter",          // Dart/Flutter 📱
    "playwright",       // 浏览器自动化
    "electron",         // 桌面框架
    "electron-builder", // Electron 打包工具
    "homebrew",         // macOS 🍺
    "docker",           // 容器
];

/// 各工具的中文显示名和图标
pub fn tool_display_name(tool: &str) -> &'static str {
    match tool {
        "npm"              => "📦 npm (JS/Node)",
        "nvm"              => "📦 nvm (Node 版本管理)",
        "bun"              => "🥟 bun (JS 运行时)",
        "pip"              => "🐍 pip (Python)",
        "uv"               => "🐍 uv (Python)",

        "git"              => "🔀 git clone (GitHub)",
        "github-release"   => "🌐 GitHub Releases (通用代理)",
        "go"               => "🔵 Go modules",
        "cargo"            => "🦀 Cargo (Rust)",
        "composer"         => "🐘 Composer (PHP)",
        "flutter"          => "📱 Flutter/Dart",
        "playwright"       => "🎭 Playwright (浏览器)",
        "electron"         => "⚡ Electron (桌面)",
        "electron-builder" => "🔨 electron-builder (打包)",
        "homebrew"         => "🍺 Homebrew (macOS)",
        "docker"           => "🐳 Docker",
        _                  => tool,
    }
}

/// 查找指定镜像源的配置
pub fn find_mirror(id: &str) -> Option<MirrorConfig> {
    all_mirrors().into_iter().find(|m| m.source.id == id)
}
```

---

---

### Task 3: CLI 入口与命令解析 (main.rs)

**目标:** 使用 clap 定义 CLI 子命令，默认启用阿里云镜像

**命令设计:**

```bash
# 查看帮助
midoor --help

# 启用镜像（默认阿里云，~/.midoor/config.toml 中记录偏好）
midoor on

# 启用并指定镜像源
midoor on --mirror tsinghua
midoor on -m ustc

# 切换镜像源（等价于 off + on --mirror）
midoor switch tencent

# 关闭所有镜像，恢复所有配置
midoor off

# 列出可用镜像源及其描述
midoor list

# 查看当前状态：是否启用、当前镜像源、各工具生效情况
midoor status

# 查看指定工具的当前镜像配置
midoor status --tool npm
```

**默认行为:**
- 首次运行 `midoor on`（无参数）→ 启用阿里云镜像，并写入 `~/.midoor/config.toml`
- 之后运行 `midoor on` → 读取 `~/.midoor/config.toml` 中的 `default_mirror`，使用上次选择的源
- 所有操作输出镜像状态变化摘要（什么环境变量设了、什么配置文件写了）

**文件:** `src/main.rs`

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "midoor", version, about = "系统级镜像门 — 一键切换国内镜像")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 启用镜像（默认阿里云）
    On {
        /// 镜像源 ID: aliyun, tencent, tsinghua, ustc
        #[arg(short, long)]
        mirror: Option<String>,
    },
    /// 关闭所有镜像，恢复原始配置
    Off,
    /// 切换镜像源
    Switch {
        /// 镜像源 ID
        mirror: String,
    },
    /// 列出可用镜像源
    List,
    /// 查看当前状态
    Status {
        /// 按工具筛选
        #[arg(short, long)]
        tool: Option<String>,
    },
}
```

---

### Task 4: 平台环境变量模块 (env_manager.rs + platform/)

**目标:** 实现跨平台的环境变量设置/恢复

| 平台 | 写入目标 | 读取方式 | 持久化 |
|------|---------|---------|--------|
| Windows | `HKCU\Environment` (winreg) | 进程继承 + 广播 `WM_SETTINGCHANGE` | 重启后保持 |
| macOS | `~/.zshrc` / `~/.bash_profile` + `launchctl setenv` | shell profile | 新终端生效 |
| Linux | `~/.bashrc` / `~/.zshrc` + 可选 `pam_env` | shell profile | 新终端生效 |

**接口设计:**
```rust
pub trait PlatformEnv: Send + Sync {
    /// 设置单个环境变量（持久化）
    fn set_env(&self, key: &str, value: &str) -> Result<()>;
    /// 批量设置
    fn set_envs(&self, vars: &[(String, String)]) -> Result<()>;
    /// 删除单个环境变量
    fn unset_env(&self, key: &str) -> Result<()>;
    /// 批量删除
    fn unset_envs(&self, keys: &[String]) -> Result<()>;
    /// 读取当前进程的环境变量值
    fn get_env(&self, key: &str) -> Option<String>;
    /// 记录变更（用于回滚）
    fn snapshot(&self) -> HashMap<String, Option<String>>;
    /// 回滚至快照
    fn restore(&self, snapshot: &HashMap<String, Option<String>>) -> Result<()>;
}

pub fn create_platform_env() -> Box<dyn PlatformEnv>;
```

**安全措施:**
- 每次 `on` 前做 `snapshot()`，将当前环境变量值写入 `~/.midoor/snapshot.json`
- `off` 时执行 `restore()` 恢复到快照状态
- 如果 `off` 时 snapshot 文件不存在，逐个删除已知的 MIDOOR 环境变量

---

### Task 5: Git 配置管理 (git_manager.rs)

**目标:** 通过 `git config --global url.insteadOf` 实现 GitHub clone 加速

```bash
# 启用时
git config --global url."https://hub.fastgit.xyz/".insteadOf "https://github.com/"

# 关闭时
git config --global --unset url."https://hub.fastgit.xyz/".insteadOf
```

**接口设计:**
```rust
pub struct GitManager {
    mirror_url: String,        // 镜像前缀, e.g. "https://hub.fastgit.xyz/"
    original_url: String,      // "https://github.com/"
    snapshot_file: PathBuf,    // ~/.midoor/git-snapshot.json
}

impl GitManager {
    pub fn new(mirror_url: &str) -> Self;
    /// 设置 insteadOf（记录快照以便回滚）
    pub fn apply(&self) -> Result<()>;
    /// 恢复 insteadOf 到 before 状态
    pub fn rollback(&self) -> Result<()>;
    /// 检查是否已启用
    pub fn is_active(&self) -> bool;
}
```

---

### Task 6: 配置文件管理 (config_managers.rs)

**目标:** 通过写入用户 home 目录下的配置文件，实现 Cargo/Composer/Docker 等工具的镜像加速

| 工具 | 配置文件 | 写入方式 |
|------|---------|---------|
| Cargo | `~/.cargo/config.toml` | 写入 source 替换 |
| Composer | `~/.composer/config.json` | 写入 packagist 仓库地址 |
| Docker | daemon.json (见 Task 7) | 写入 registry-mirrors |

**回滚机制:**
- 每次写入前备份原始文件到 `~/.midoor/backups/<tool>/<timestamp>.bak`
- `off` 时恢复原始文件
- 如果原始文件不存在，`off` 时删除 MIDOOR 创建的配置文件

---

### Task 7: Docker 配置管理 (docker_manager.rs)

**目标:** 修改 Docker daemon 的 registry-mirrors 配置

| 平台 | 配置文件路径（默认） |
|------|-------------------|
| Linux | `/etc/docker/daemon.json` |
| macOS | `~/.docker/daemon.json` |
| Windows | `C:\ProgramData\Docker\config\daemon.json` |

实际路径由 `path_resolver.rs` 按以下优先级动态解析：
1. `$DOCKER_CONFIG/daemon.json` → 如果文件存在
2. 遍历已知路径中第一个存在的文件
3. 各平台默认路径（上表）

**回滚机制:** 与 Task 6 一致——修改前备份原始 daemon.json 到 `~/.midoor/backups/docker/daemon.json.bak`。`midoor off` 时恢复。意外崩溃时，下次启动检测残留并自动恢复。

---

### Task 7.5: 统一路径解析模块 (path_resolver.rs)

**目标:** 解决各模块硬编码工具路径的问题，提供统一的按环境变量 → 自治愈 → 默认 fallback 三级优先级路径查找。

**接口:**
```rust
pub struct ToolPaths;
impl ToolPaths {
    pub fn docker_daemon_json() -> PathBuf;  // 支持 $DOCKER_CONFIG
    pub fn cargo_config_toml() -> PathBuf;   // 支持 $CARGO_HOME
    pub fn composer_config_json() -> PathBuf; // 支持 $COMPOSER_HOME
    pub fn curl_path() -> PathBuf;            // PATH 查找 curl
    pub fn wget_path() -> PathBuf;            // PATH 查找 wget
    pub fn find_executable(name: &str) -> Option<PathBuf>;  // 通用可执行文件查找
}
```

**被调用方:**
| 调用模块 | 使用的方法 | 解决的问题 |
|---------|-----------|-----------|
| `docker_manager.rs` | `ToolPaths::docker_daemon_json()` | Docker 自定义安装路径 |
| `config_managers.rs` | `ToolPaths::cargo_config_toml()` / `composer_config_json()` | Cargo/Composer 自定义 home 目录 |
| `shim_manager.rs` | `ToolPaths::curl_path()` / `wget_path()` | curl/wget 不在标准路径时 |

---

### Task 8: PATH Shim — GitHub Releases 代理 (shim_manager.rs)

**目标:** 拦截 `curl`/`wget` 的 GitHub Release 下载请求，自动添加 `ghproxy.net` 前缀

**原理:**
在 `$PATH` 最前面注入一个包装脚本目录，里面放 `curl` 和 `wget` 的 wrapper：

```bash
#!/bin/bash
# ~/.midoor/shim/curl — wrapper script
ARGS=()
for arg in "$@"; do
    if [[ "$arg" =~ ^https://github\.com/.+/releases/download/ ]]; then
        ARGS+=("https://ghproxy.net/${arg}")
    else
        ARGS+=("$arg")
    fi
done
exec /usr/bin/curl "${ARGS[@]}"
```

`enable`: 创建 `~/.midoor/shim/` 目录，写入包装脚本，将该目录添加到 `$PATH` 最前面（通过环境变量方式持久化）
`disable`: 从 `$PATH` 中移除该目录

---

### Task 9: 核心控制器 (controller.rs)

**目标:** 协调所有模块，实现 `on`/`off`/`switch` 逻辑

```rust
pub struct Controller {
    env_manager: Box<dyn PlatformEnv>,
    git_manager: GitManager,
    docker_manager: DockerManager,
    config_managers: ConfigManagers,
    shim_manager: ShimManager,
    config: MidoorConfig,      // ~/.midoor/config.toml
}

impl Controller {
    pub fn new() -> Self;

    /// midoor on — 启用镜像（默认 aliyun，或使用上次选择的源）
    pub fn enable(&self, mirror_id: Option<&str>) -> Result<()>;

    /// midoor off — 关闭所有镜像，恢复原状
    pub fn disable(&self) -> Result<()>;

    /// midoor switch — 切换镜像源（智能合并：新镜像有的工具更新，没有的保留旧值）
    pub fn switch(&self, mirror_id: &str) -> Result<()>;

    /// midoor status — 当前状态
    pub fn status(&self, tool_filter: Option<&str>) -> Result<StatusReport>;

    /// midoor list — 列出可用镜像源
    pub fn list_mirrors(&self) -> Vec<MirrorSummary>;
}
```

**`enable` 执行流程:**
1. 解析 mirror_id（None → 从 `~/.midoor/config.toml` 读取 `default_mirror` → 还是 None → "aliyun"）
2. 从 `mirrors.rs` 获取该镜像源的 `MirrorConfig`
3. 遍历所有 `ToolMirrorConfig`：
   - **策略一（`method = "env"`）**：不检测工具是否安装，直接设环境变量
     → 无害，变量空置；后续安装工具后自动生效
   - **策略二（`method = "git" / "config_file" / "docker"`）**：Rust 原生路径查找（不依赖 `which`）
     → 先遍历 `PATH` 目录查找工具可执行文件（Windows 自动处理 `.exe`/`.bat`/`.cmd` 后缀）
     → 找到文件后，再 `--version` 验证可运行
     → 通过 → 执行 `apply()`
     → 未通过 → 跳过，记录到 `skip_log` 中
   - **策略三（`method = "shim"`）**：不检测，直接创建 shim 目录
     → 无害，空目录
4. 记录快照到 `~/.midoor/snapshot.json`（含 skip_log）
5. 将 `default_mirror` 写入 `~/.midoor/config.toml`
6. 输出变更摘要，含被跳过的工具列表

**`switch` 执行流程（智能合并，非简单 off + on）：**
1. 从快照和 `~/.midoor/config.toml` 读取当前镜像源 ID（如 "aliyun"）
2. 获取旧镜像源和新镜像源的配置
3. 遍历所有工具：
   - **新镜像有该工具** → 更新为新镜像的值（更新环境变量/配置）
   - **新镜像没有，但旧镜像有** → **保持旧镜像的值，不做清除**
     → 确保 Electron/Playwright 等阿里云独占的镜像在切换到腾讯云后仍然可用
   - **新旧都没有** → 跳过
4. 更新快照（保留累积的工具集）
5. 将 `default_mirror` 写入 `~/.midoor/config.toml`
6. 输出变更摘要：`✅ 已切换至 tencent（8 个工具更新，3 个保持原 aliyun 配置）`

---

### Task 10: 配置持久化 (config.toml)

**目标:** 保存用户偏好，确保默认镜像源跨会话记忆

```toml
# ~/.midoor/config.toml
default_mirror = "aliyun"       # 上次选择的镜像源
enabled_tools = [
    "npm", "pip", "uv", "nvm", "git",
    "go", "cargo", "composer", "flutter",
    "bun", "playwright", "electron", "electron-builder",
    "homebrew", "docker", "github-release",
]                               # 启用的工具子集（可选）
```

```rust
#[derive(Debug, Serialize, Deserialize)]
pub struct MidoorConfig {
    pub default_mirror: String,
    pub enabled_tools: Option<Vec<String>>,
}

impl MidoorConfig {
    pub fn load() -> Self;
    pub fn save(&self) -> Result<()>;
}
```

---

### Task 11: 打包与发布

| 目标平台 | 构建命令 | 产物 |
|---------|---------|------|
| Windows x86_64 | `cargo build --release --target x86_64-pc-windows-msvc` | `midoor.exe` |
| macOS x86_64 | `cargo build --release --target x86_64-apple-darwin` | `midoor` |
| macOS ARM | `cargo build --release --target aarch64-apple-darwin` | `midoor` |
| Linux x86_64 | `cargo build --release --target x86_64-unknown-linux-gnu` | `midoor` |
| Linux ARM | `cargo build --release --target aarch64-unknown-linux-gnu` | `midoor` |

**发布产物:** 每个平台一个单二进制文件，无任何运行时依赖。提供 GitHub Releases 发布脚本。

---

---

## 总结

**MIDOOR** — 系统级镜像门

| 名字 | MIDOOR | MIrror + DOOR |
|------|--------|---------------|
| 字符 | 6 个字母 | 朗朗上口 |
| 语言 | Rust | 跨平台单二进制 |
| 工具 | 16 种 | npm/nvm/bun/pip/uv/git/github-release/go/cargo/composer/flutter/playwright/electron/electron-builder/homebrew/docker |
| 默认源 | 阿里云 | `midoor on` 即启用 |
| 切换 | CLI 命令 | `midoor switch tsinghua` |
| 机制 | 三层 | 环境变量 + 配置文件 + PATH shim |

### 卡通形象

**MIDOOR** 是一扇有魔法的小门 👇

```
     ✦
   ╭───╮     ← 门顶半圆形魔法镜面（紫色漩涡 + 星星）
   │ 👀👀│    ← 门板上的大眼睛
   │  ◡ │    ← 微笑
   │ ⭐ │    ← 金色星星门把手
 ◇╯     ╰◇   ← 透明小翅膀
  🪵  🪵     ← 木纹质感
```

SVG 文件：`~/projects/midoor/mascot.html`（双击打开）

### 开始执行

准备好开始了吗？Task 1 就是安装 Rust 并 `cargo new midoor`！
