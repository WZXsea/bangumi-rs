#![allow(dead_code)]

use anyhow::Result;
use clap::{Parser, Subcommand};
use config::load_from_file;
use server::server;
use std::path::PathBuf;

mod config;

#[derive(Debug, Subcommand)]
pub enum Commands {
    Start,
    /// 测试通知功能
    TestNotify,
}

#[derive(Parser)]
#[command(name = "bangumi")]
#[command(about = "bangumi", long_about = None)]
pub struct Cli {
    #[clap(subcommand)]
    pub commands: Commands,

    #[clap(short, long, default_value = "config.toml")]
    pub config: PathBuf,
}

// 注释掉 jemalloc 内存分配器，解决 Mac M1 Docker 环境下的 SIGTRAP 133 崩溃问题
// #[global_allocator]
// static GLOBAL: Jemalloc = Jemalloc;

#[tokio::main]
pub async fn main() -> Result<()> {
    let cli = Cli::parse();
    let (config, writer) = load_from_file(cli.config)?;

    setup_panic_hook();

    match cli.commands {
        Commands::Start => match server::Server::new(config, writer).await?.serve().await {
            Ok(_) => {}
            Err(e) => {
                tracing::error!("服务启动失败，错误原因: {}", e);
                std::process::exit(1);
            }
        },
        Commands::TestNotify => {
            tracing::info!("开始执行通知测试...");
            if !config.notify.telegram.enabled {
                tracing::error!("Telegram 通知未在配置中开启，请检查 config.toml");
                return Ok(());
            }

            let client = reqwest::Client::new();
            let notifier = notify::telegram::TelegramNotifier::new_with_client(
                client,
                &config.notify.telegram.token,
                &config.notify.telegram.chat_id,
            )?;

            use notify::Notifier;
            match notifier.send_message("✅ 来自 Bangumi-rs 后端程序的直接测试信息").await {
                Ok(_) => tracing::info!("测试消息发送成功！请检查您的手机。"),
                Err(e) => tracing::error!("测试消息发送失败: {}", e),
            }
        }
    }
    Ok(())
}

fn setup_panic_hook() {
    std::panic::set_hook(Box::new(|panic_info| {
        let thread = std::thread::current();
        let thread_name = thread.name().unwrap_or("unnamed-thread");

        // 提取Panic的位置和消息
        let location = panic_info.location().unwrap_or_else(|| {
            eprintln!("无法获取panic位置信息");
            std::panic::Location::caller()
        });

        let message = panic_info
            .payload()
            .downcast_ref::<String>()
            .map(|s| s.as_str())
            .or_else(|| panic_info.payload().downcast_ref::<&str>().copied())
            .unwrap_or("<no message>");

        // 获取当前的调用栈
        let backtrace = std::backtrace::Backtrace::capture();

        // 输出详细错误信息
        eprintln!("=== 程序发生严重错误 ===");
        eprintln!(
            "线程 '{}' 在 {}:{} 发生panic: {}",
            thread_name,
            location.file(),
            location.line(),
            message
        );
        eprintln!("调用栈:\n{}", backtrace);

        // 在输出错误信息后结束进程
        eprintln!("程序因严重错误终止运行");
        std::process::exit(1);
    }));
}
