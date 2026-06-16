# MIDOOR

系统级镜像源切换 CLI。运行 `midoor on` 即可一键将所有包管理器切换到国内镜像，`midoor off` 恢复原状。

## Build & Test

```powershell
# Build (debug)
cargo build

# Release (optimized for size)
cargo build --release

# Run tests
cargo test
```

**Windows build prerequisite:** Requires MinGW-w64 GCC in PATH. The project defaults to `x86_64-pc-windows-gnu` toolchain. Build via:

```powershell
$mingwBin = "C:\Users\HUAWEI\AppData\Local\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin"
$env:Path = "$mingwBin;$env:USERPROFILE\.cargo\bin;$env:Path"
cargo build
```

## CLI Commands

```
midoor on             启用镜像（默认阿里云，记忆上次选择）
midoor on -m tsinghua 启用指定镜像（aliyun/tencent/tsinghua/ustc）
midoor off            关闭镜像，恢复所有配置
midoor switch ustc    切换镜像源（智能合并，保留旧源独占工具）
midoor list           列出可用镜像源
midoor status         查看当前状态和工具生效情况
```

## Architecture

- `mirrors.rs` — 4 个镜像源 × 14-16 种工具的静态配置数据
- `controller.rs` — 核心编排：on/off/switch/status/list
- `env_manager.rs` + `platform/{mod,windows,macos,linux}.rs` — 跨平台环境变量（Windows 注册表 / macOS launchctl / Linux shell profile）
- `git_manager.rs` — `git config --global url.insteadOf`
- `config_managers.rs` — Cargo/Composer 配置文件写入 + 备份回滚
- `docker_manager.rs` — Docker daemon.json registry-mirrors
- `shim_manager.rs` — PATH shim 拦截 curl/wget GitHub Release URL
- `path_resolver.rs` — 统一路径查找，优先级：环境变量 > 自治愈 > 默认 fallback

## Key Design

- **Snapshot 回滚:** `on` 时将各工具修改前的值写入 `~/.midoor/snapshot.json` 的 `before` 字段；`off` 据此恢复。`after` 字段仅供 `status` 显示，修改不影响回滚。
- **幂等:** `on` 时检测当前环境是否已匹配目标值；变更时才写 snapshot。
- **工具检测:** `method = "env"` / `"shim"` 不检测直接设置；`"git"` / `"config_file"` / `"docker"` 先 `find_in_path()` + `--version` 验证，未安装则跳过。
- **路径解析:** Docker/Cargo/Composer 配置文件路径支持 `$DOCKER_CONFIG`、`$CARGO_HOME`、`$COMPOSER_HOME` 环境变量覆盖；curl/wget 路径通过 PATH 查找。
- **两个 entrypoints:** `main.rs` (binary) 和 `lib.rs` (library) 各自声明模块，修改时需同步。
