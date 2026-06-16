# MIDOOR 需求文档

> 版本: v1.0  
> 状态: 已定稿  
> 最后更新: 2026-06-12

---

## 1. 产品概述

**MIDOOR**（**MI**rror + D**OOR**）是一款跨平台系统级镜像源切换 CLI 工具。用户运行一条命令，即可将所有主流包管理器的下载请求重定向到国内镜像，无需修改任何项目配置文件。关闭后一切恢复原状。

**一句话：** 打开镜像门，所有依赖自动走国内镜像。

---

## 2. 目标用户

| 用户画像 | 痛点 | 使用场景 |
|---------|------|---------|
| 国内开发者（个人） | npm/pip 下载龟速、频繁超时 | 日常开发 `npm install`、`pip install` |
| 前端/Electron 开发者 | Electron/Playwright 二进制下载几十 KB/s | `npm install electron`、`npx playwright install` |
| CI/CD 构建 | 构建超时、镜像配置分散在多个文件 | 在构建脚本前加 `midoor on` |
| 企业内网 | 完全无法访问境外源 | 配置企业内网镜像后 `midoor on` |
| 技术团队负责人 | 团队成员各自配镜像，不统一、容易配错 | 提供统一的 `midoor on` 命令标准化开发环境 |

---

## 3. 核心原则

| 原则 | 说明 | 验收标准 |
|------|------|---------|
| 🔒 **不侵入项目** | 不改任何 `package.json` `.npmrc` `pip.conf` `Dockerfile` 等 | 项目仓库内无任何 MIDOOR 产生的文件 |
| ♻️ **完全可逆** | `midoor off` 恢复所有原始配置 | 关闭后与运行前系统状态完全一致 |
| 🧩 **跨平台** | Windows / macOS / Linux 同一套代码 | 三平台 CLI 命令行为一致 |
| 📦 **单二进制** | 零运行时依赖，下载即用 | 仅一个可执行文件，无需安装任何运行时 |

---

## 4. 功能需求

### 4.1 CLI 命令

| 命令 | 功能 | 详细说明 |
|------|------|---------|
| `midoor on` | 启用镜像 | 默认使用阿里云镜像源（首次）；后续使用上次选择的源 |
| `midoor on -m <id>` | 启用指定镜像 | `-m aliyun` / `-m tsinghua` / `-m tencent` / `-m ustc` |
| `midoor off` | 关闭所有镜像 | 恢复所有环境变量、配置文件、git config、docker config 到启用前的状态 |
| `midoor switch <id>` | 切换镜像源 | 智能合并：新镜像有的工具更新为新值，新镜像没有的工具保留旧镜像的配置（确保 Electron/Playwright 等独占镜像不丢失） |
| `midoor list` | 列出可用镜像源 | 显示每个源的 id、名称、描述 |
| `midoor status` | 查看当前状态 | 显示：是否启用、当前镜像源、各工具的生效情况 |
| `midoor status --tool npm` | 查看指定工具 | 显示单个工具当前的环境变量/配置值 |
| `midoor --help` | 查看帮助 | clap 自动生成的帮助信息 |
| `midoor --version` | 查看版本 | 显示当前版本号 |

### 4.2 默认行为

| 场景 | 行为 |
|------|------|
| 首次 `midoor on` | 启用阿里云镜像，写入 `~/.midoor/config.toml` 记录 `default_mirror = "aliyun"` |
| 再次 `midoor on` | 读取 `~/.midoor/config.toml` 中的 `default_mirror`，使用上次选择的源 |
| `midoor on -m tsinghua` | 启用清华镜像，更新 `default_mirror` |
| `midoor off` | 读取 `~/.midoor/snapshot.json`，逐一恢复所有变更 |
| `midoor switch ustc` | 智能合并：8 个工具更新，3 个保持原 aliyun 配置 |

### 4.3 支持的工具（共 16 种）

| # | 工具 | 语言/生态 | 镜像策略 | 实现方式 | 关键变量 |
|---|------|----------|---------|---------|---------|
| 1 | npm / yarn / pnpm | JavaScript/Node | `registry.npmjs.org` → `registry.npmmirror.com` | 环境变量 | `npm_config_registry` |
| 2 | nvm | Node 版本管理 | `nodejs.org/dist` → `npmmirror.com/mirrors/node` | 环境变量 | `NVM_NODEJS_ORG_MIRROR` |
| 3 | bun | JS 运行时 | 包 registry 走 `npm_config_registry` | 环境变量 | 共用 `npm_config_registry` |
| 4 | pip / poetry | Python | `pypi.org` → `mirrors.aliyun.com/pypi/simple/` | 环境变量 | `PIP_INDEX_URL` |
| 5 | uv | Python | 同上（PyPI 镜像） | 环境变量 | `UV_DEFAULT_INDEX` |
| 6 | git clone | 通用 (GitHub) | `github.com` → `hub.fastgit.xyz` | git config | `url.insteadOf` |
| 7 | GitHub Releases | 通用二进制 | `github.com/*/releases/download/*` → `ghproxy.net` | PATH shim | curl/wget wrapper |
| 8 | Go modules | Go | `proxy.golang.org` → `goproxy.cn` | 环境变量 | `GOPROXY` |
| 9 | Cargo | Rust | `crates.io` → `mirrors.ustc.edu.cn/crates.io-index` | 配置文件 | `~/.cargo/config.toml` |
| 10 | Composer | PHP | `packagist.org` → `mirrors.aliyun.com/composer/` | 配置文件 | `~/.composer/config.json` |
| 11 | Flutter / Dart | Dart | `pub.dev` → `pub.flutter-io.cn` | 环境变量 | `PUB_HOSTED_URL` |
| 12 | Playwright | 浏览器自动化 | `playwright.azureedge.net` → `npmmirror.com/mirrors/playwright` | 环境变量 | `PLAYWRIGHT_DOWNLOAD_HOST` |
| 13 | Electron | 桌面框架 | GitHub Releases → `npmmirror.com/mirrors/electron/` | 环境变量 | `ELECTRON_MIRROR` |
| 14 | electron-builder | 打包工具 | GitHub Releases → `npmmirror.com/mirrors/electron-builder-binaries/` | 环境变量 | `ELECTRON_BUILDER_BINARIES_MIRROR` |
| 15 | Homebrew | macOS | `github.com/Homebrew` → `mirrors.ustc.edu.cn/homebrew` | 环境变量 | `HOMEBREW_BOTTLE_DOMAIN` |
| 16 | Docker | 容器 | `docker.io` → `mirrors.ustc.edu.cn` | daemon.json | `registry-mirrors` |

### 4.4 镜像源提供方

| ID | 名称 | 覆盖度 | 推荐场景 |
|----|------|--------|---------|
| `aliyun` | 阿里云 | ⭐⭐⭐⭐⭐ 全 | 默认推荐（binary 镜像: Electron/Playwright 等） |
| `tencent` | 腾讯云 | ⭐⭐⭐ 基础 | npm/pip/go/nvm/uv |
| `tsinghua` | 清华 TUNA | ⭐⭐⭐⭐ 全面 | pip/nvm/go/flutter/npm |
| `ustc` | 中科大 | ⭐⭐⭐⭐ Rust+全面 | Cargo(最优)/pip/nvm/go/homebrew |

### 4.5 用户配置持久化

`~/.midoor/config.toml`:

```toml
default_mirror = "aliyun"
# 以下为可选字段，留空则启用全部
# enabled_tools = ["npm", "pip", "git", "go", ...]
```

`~/.midoor/snapshot.json`:
- 每次 `on` 时记录当前环境变量/配置快照
- `off` 时据此恢复

---

## 5. 非功能需求

### 5.1 性能

| 指标 | 要求 |
|------|------|
| midoor on 耗时 | < 500ms（不重启 Docker 情况下） |
| midoor off 耗时 | < 500ms |
| midoor list/status | < 100ms |
| 二进制体积 | < 10MB（release 编译） |
| 内存占用 | < 20MB 常驻（仅运行期间） |

### 5.2 兼容性

| 平台 | 最低版本 | 终端 |
|------|---------|------|
| Windows | 10 1809+ | cmd, PowerShell, git-bash, Windows Terminal |
| macOS | 11 Big Sur+ | zsh (默认), bash |
| Linux | glibc 2.28+ (Ubuntu 20.04+) | bash, zsh |

### 5.3 容错处理 — 工具未安装时的行为

MIDOOR 不要求用户预先安装所有 16 种工具。针对不同实现方式，采用三种策略：

| 策略 | 实现方式 | 检测工具？ | 行为 |
|------|---------|-----------|------|
| **策略一：无条件执行** | `method = "env"`（环境变量） | ❌ 不检测 | 直接设环境变量。无害——变量空置在进程环境中，不影响任何未安装的工具，后续用户安装后自动生效 |
| **策略二：检测后按需执行** | `method = "git" / "config_file" / "docker"` | ✅ Rust 原生遍历 PATH（无需 `which`） | 已安装 → `--version` 验证可运行 → 执行 `apply()`；未安装或运行失败 → 跳过，记录到跳过日志 |
| **策略三：无条件执行** | `method = "shim"`（PATH 包装） | ❌ 不检测 | 直接创建 shim 目录加入 `$PATH`。空目录无任何影响 |

策略二涉及的检测逻辑（Rust 实现，不依赖外部命令）：

```rust
/// 查找 PATH 中是否存在可执行文件（跨平台：Windows 自动补 .exe/.bat/.cmd）
fn find_in_path(tool: &str) -> bool {
    std::env::var_os("PATH").map_or(false, |path| {
        std::env::split_paths(&path).any(|dir| {
            let base = dir.join(tool);
            if cfg!(windows) {
                base.with_extension("exe").exists()
                    || base.with_extension("bat").exists()
                    || base.with_extension("cmd").exists()
                    || base.with_extension("ps1").exists()
            } else {
                base.exists()
            }
        })
    })
}

/// 完整检测：PATH 中存在 + 能成功运行 --version
fn check_tool(tool: &str) -> ToolStatus {
    if !find_in_path(tool) {
        return ToolStatus::NotFound;
    }
    // 对 git/docker/cargo/composer，进一步验证可运行
    let ok = std::process::Command::new(tool)
        .arg("--version")
        .stdout(Stdio::null()).stderr(Stdio::null())
        .status().map(|s| s.success()).unwrap_or(false);
    if ok { ToolStatus::Available } else { ToolStatus::Broken }
}
```

| 工具 | method | 检测方式 | 跳过时行为 |
|------|--------|---------|-----------|
| git clone | `git` | `find_in_path("git")` → `git --version` | 跳过 `url.insteadOf` 配置，输出黄色提示 `⚠ git 未安装，已跳过` |
| Cargo | `config_file` | `find_in_path("cargo")` → `cargo --version` | 跳过 `~/.cargo/config.toml` 写入 |
| Composer | `config_file` | `find_in_path("composer")` → `composer --version` | 跳过 `~/.composer/config.json` 写入 |
| Docker | `docker` | `find_in_path("docker")` → `docker --version` | 跳过 daemon.json 修改 |

`midoor status` 显示示例：

```
MIDOOR 状态 — 已启用 (阿里云)

  ✅ npm          → npm_config_registry = https://registry.npmmirror.com/
  ✅ pip          → PIP_INDEX_URL      = https://mirrors.aliyun.com/pypi/simple/
  ✅ git          → url.insteadOf      = hub.fastgit.xyz
  ⚠ cargo        → ⛔ Rust/Cargo 未安装，已跳过
  ⚠ docker       → ⛔ Docker 未安装，已跳过
  ✅ playwright   → PLAYWRIGHT_DOWNLOAD_HOST = ...
  ...
```

### 5.4 安全性

| 要求 | 实现 |
|------|------|
| 不读取/上传任何用户数据 | 无网络请求（除可选 hyper 代理外） |
| 不修改用户项目文件 | 只操作环境变量、git config、home 目录配置 |
| 崩溃安全 | 进程信号处理 + `Drop` trait + 下次启动检测残留 |
| Docker 配置 | 静默修改 daemon.json，`midoor off` 时自动恢复原文件 |

### 5.5 可测试性

| 要求 | 实现方式 |
|------|---------|
| 无副作用测试 | `MIDOOR_DRY_RUN=1 midoor on` 仅输出变更不执行 |
| CI 测试 | `cargo test` + 集成测试（隔离环境） |
| 快照验证 | `midoor off` 后 diff 系统状态与启用前一致 |

---

## 6. 系统架构

```
┌─────────────────────────────────────────────────────────┐
│                       midoor CLI                         │
│                   (main.rs · clap)                       │
├─────────────────────────────────────────────────────────┤
│                     Controller                           │
│              (controller.rs · 逻辑编排)                   │
├──────────┬──────────┬──────────┬──────────┬─────────────┤
│  Env     │  Git     │ Config   │ Docker   │ Shim        │
│ Manager  │ Manager  │ Manager  │ Manager  │ Manager     │
│ (env_    │ (git_    │ (config_ │ (docker_ │ (shim_      │
│ manager) │ manager) │ managers)│ manager) │ manager)    │
├──────────┴──────────┴──────────┴──────────┴─────────────┤
│                    Platform Layer                         │
│  platform/windows.rs · platform/macos.rs · platform/linux.rs │
├─────────────────────────────────────────────────────────┤
│                    mirrors.rs                            │
│        (阿里云 · 腾讯云 · 清华 · 中科大 配置数据)         │
└─────────────────────────────────────────────────────────┘
```

### 6.1 模块职责

| 模块 | 职责 |
|------|------|
| `main.rs` | CLI 命令解析，调度 Controller |
| `controller.rs` | 编排 on/off/switch/status/list 逻辑 |
| `mirrors.rs` | 16 种工具 × 4 个镜像源的静态配置数据 |
| `env_manager.rs` | 跨平台环境变量读写（shell profile / winreg / launchctl） |
| `git_manager.rs` | `git config --global url.insteadOf` 管理 |
| `config_managers.rs` | Cargo/Composer 等配置文件写入/恢复 |
| `docker_manager.rs` | Docker daemon.json registry-mirrors 管理 |
| `shim_manager.rs` | PATH 包装脚本，拦截 curl/wget 的 GitHub Release URL |
| `proxy.rs` | 可选本地 HTTP 代理（后续扩展） |
| `platform/` | Platform trait + 各平台实现 |

### 6.2 `midoor on` 执行流程

```
1. 解析 mirror_id（None → 读 config.toml → None → "aliyun"）
2. 从 mirrors.rs 获取 MirrorConfig
3. 获取当前快照（对比用）→ ~/.midoor/snapshot.json
4. 遍历 tools，对每个 ToolMirrorConfig：
   - method = "env" / "shim"（策略一/三）→ 直接应用，不检测
   - method = "git" / "config_file" / "docker"（策略二）
     → 先 find_in_path() + --version 验证
       · 通过  → 执行 apply()，记录变更到 snapshot
       · 未通过 → 记录到 skip_log，跳过
5. 写入 ~/.midoor/snapshot.json（含各工具的 before/after 值 + skip_log）
6. 写 default_mirror → ~/.midoor/config.toml
7. 输出变更摘要（含已跳过列表）

幂等优化：第 4 步开始前，比较当前环境 vs 目标值。
如果所有工具的目标值已就位且无 skip_log 变化 → 输出"已启用，无需变更"，提前返回。
```

### 6.3 `midoor off` 执行流程

```
1. 读取 ~/.midoor/snapshot.json
2. 遍历 snapshot 中 each tool 的 before 值:
   - 环境变量 → env_manager.restore()
   - git → git_manager.rollback()
   - 配置文件 → config_managers.restore()
   - docker → docker_manager.restore()
   - shim → shim_manager.disable()
3. 删除 ~/.midoor/snapshot.json
4. 输出恢复摘要（含跳过的工具是否不再跳过）
```

### 6.4 `midoor switch` 执行流程

```
1. 读取当前镜像源 ID（来自 snapshot 或 config.toml 中的 default_mirror）
2. 获取旧镜像源和新镜像源的 MirrorConfig
3. 读取当前 snapshot.json（含 tools 快照）
4. 遍历所有工具：
   - 新镜像有该工具 → 更新为新值（记录 before→after 到 snapshot）
   - 新镜像没有，旧镜像有 → 保持旧值，snapshot 不修改
   - 新旧都没有 → 跳过
5. 写入 ~/.midoor/snapshot.json（保留累积的全量快照，确保 off 能完整回滚）
6. 将 default_mirror 写入 ~/.midoor/config.toml
7. 输出变更摘要：✅ 已切换至 tencent（8 个工具更新，3 个保持原 aliyun 配置）
```

---

## 7. 验收标准（Acceptance Criteria）

### 7.1 核心功能验收

| # | 场景 | 操作 | 预期结果 |
|---|------|------|---------|
| AC1 | 首次启用 | `midoor on` | 输出 "已启用阿里云镜像"，16 种工具状态摘要 |
| AC2 | 指定镜像 | `midoor on -m tsinghua` | 启用清华镜像 |
| AC3 | 记忆偏好 | 先 `midoor on -m ustc`，再 `midoor on` | 启用中科大镜像（非阿里云） |
| AC4 | 切换源（独占工具保持） | `midoor switch tencent` | 输出显示：npm/pip/go 等已切换到腾讯源；Electron/Playwright 等保持阿里云配置不丢失 |
| AC5 | 关闭 | `midoor off` | 所有环境变量/配置恢复到启用前 |
| AC6 | 列表 | `midoor list` | 显示 4 个镜像源及描述 |
| AC7 | 状态 | `midoor status` | 显示当前状态 + 各工具 |
| AC8 | 幂等 | 连续两次 `midoor on` | 第二次不变更任何内容（或仅更新不存在的） |
| AC9 | 无副作用关闭 | 未启用时 `midoor off` | 不报错，提示"尚未启用" |

### 7.2 跨平台验收

| # | 平台 | 验收项 |
|---|------|--------|
| AC10 | Windows | `midoor on` 后新 cmd/PowerShell 中 `echo %npm_config_registry%` 显示镜像地址 |
| AC11 | macOS | `midoor on` 后新终端 `echo $npm_config_registry` 显示镜像地址 |
| AC12 | Linux | 同 macOS |

### 7.3 回滚验收

| # | 场景 | 操作 | 预期 |
|---|------|------|------|
| AC13 | 关闭后验证 | `midoor on` → `midoor off` → 检查变量 | 所有变量恢复原值 |
| AC14 | 配置文件恢复 | `midoor on` 前 `~/.cargo/config.toml` 有自定义内容 | `midoor off` 后恢复原始内容 |
| AC15 | 中断安全 | `midoor on` 过程中 Ctrl+C | 下次启动自动清理残留 |

---

## 8. 发布要求

| 目标 | 格式 | 构建方式 |
|------|------|---------|
| Windows x86_64 | `midoor.exe` | `cargo build --release --target x86_64-pc-windows-msvc` |
| macOS x86_64 | `midoor` | `cargo build --release --target x86_64-apple-darwin` |
| macOS ARM | `midoor` | `cargo build --release --target aarch64-apple-darwin` |
| Linux x86_64 | `midoor` | `cargo build --release --target x86_64-unknown-linux-gnu` |
| Linux ARM | `midoor` | `cargo build --release --target aarch64-unknown-linux-gnu` |

发布渠道：GitHub Releases + 官网下载，每个平台一个独立 zip 包，内含单二进制。

---

## 9. 技术约束

| 约束 | 说明 |
|------|------|
| 语言 | Rust（edition 2021） |
| 依赖 | 最小化，release 构建零运行时依赖 |
| 配置文件格式 | TOML（`serde` + `toml`） |
| CLI 框架 | clap v4（derive macro） |
| 异步 | tokio（预留：当前同步操作无阻塞，后续可能需要） |
| Windows 注册表 | `winreg` crate，写 `HKCU\Environment` |
| macOS 环境变量 | `launchctl setenv` + shell profile 双写 |
| 日志 | `env_logger`，支持 `RUST_LOG=debug midoor on` |
| 路径解析 | `path_resolver` 模块统一处理，优先级：环境变量 > 自治愈查找 > 默认 fallback |

---

## 10. 后续扩展（本版本不实现）

| 功能 | 说明 |
|------|------|
| 本地 HTTP 代理 | 自动启动本地代理服务器转发下载请求 |
| 自定义镜像源 | 用户添加自己的镜像源 URL |
| 按工具粒度启用 | 只对某些工具启用镜像 |
| CI 模式 | `midoor on --ci` 不写 shell profile，只设当前进程变量 |
| 自动检测最佳镜像 | ping 测速后自动选择最快的镜像源 |
| Shell 补全 | `midoor completion bash/zsh/fish/powershell` |
