mod platform;
mod mirrors;
mod env_manager;
mod git_manager;
mod config_managers;
mod docker_manager;
mod shim_manager;
mod proxy;
mod controller;
mod path_resolver;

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

fn main() {
    env_logger::init();
    let cli = Cli::parse();

    let mut ctrl = match controller::Controller::new() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error initializing MIDOOR: {}", e);
            std::process::exit(1);
        }
    };

    let result = match cli.command {
        Commands::On { mirror } => ctrl.enable(mirror.as_deref()),
        Commands::Off => ctrl.disable(),
        Commands::Switch { mirror } => ctrl.switch(&mirror),
        Commands::List => {
            let mirrors = ctrl.list_mirrors();
            println!("可用的镜像源：\n");
            for m in mirrors {
                println!("  {:<12} {} — {}", m.id, m.name, m.description);
                println!("              支持 {} 种工具", m.tool_count);
                println!();
            }
            Ok(())
        }
        Commands::Status { tool } => {
            let status = ctrl.status(tool.as_deref());
            if status.enabled {
                let mirror_name = status.mirror_id.as_deref().unwrap_or("unknown");
                println!("MIDOOR 状态 — 已启用 ({})", mirror_name);
            } else {
                println!("MIDOOR 状态 — 未启用");
                return;
            }
            println!();
            for t in &status.tools {
                let icon = match t.status {
                    controller::ToolStatusKind::Active => "✅",
                    controller::ToolStatusKind::Skipped(_) => "⚠",
                    controller::ToolStatusKind::Inactive => "  ",
                };
                let skip_msg = match &t.status {
                    controller::ToolStatusKind::Skipped(msg) => format!("  → {}", msg),
                    _ => String::new(),
                };
                if t.env_values.is_empty() && skip_msg.is_empty() {
                    println!("  {}  {}{}", icon, t.display_name, skip_msg);
                } else if !skip_msg.is_empty() {
                    println!("  {}  {}{}", icon, t.display_name, skip_msg);
                } else {
                    for (key, val) in &t.env_values {
                        let val_str = val.as_deref().unwrap_or("(unset)");
                        println!("  {}  {}  → {} = {}", icon, t.display_name, key, val_str);
                    }
                }
            }
            Ok(())
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
