use std::sync::Arc;
use tracing::Subscriber;
use tracing_appender::rolling;
use tracing_subscriber::prelude::*;
use tracing_subscriber::EnvFilter;

use crate::log_buffer::LogBuffer;

/// 初始化日志系统。
///
/// 组合安装：fmt/json（滚动文件）layer 与日志桥 layer（`LogBridgeLayer`）
/// 经 `tracing_subscriber::registry()` 并存 —— `tracing_subscriber::fmt()`
/// builder 的 `SubscriberBuilder` 无 `with_layer` 组合 API（tracing-subscriber
/// 0.3.23 已核实），故采用 registry + layer 组合；EnvFilter 同时作用于
/// fmt 输出与日志环（环内容 = 实际输出的日志证据）。
///
/// `env` 参数:
/// - "dev": 终端彩色输出 + 滚动文件 JSON
/// - "production": 滚动文件 JSON
/// - 其他: 仅终端输出
///
/// 返回 `(subscriber, buffer)`：调用方（main）负责 `.init()` 安装 subscriber，
/// 并将 `buffer` 移入 tauri setup 启动桥接任务。
type LogInitResult =
    Result<(Box<dyn Subscriber + Send + Sync>, Arc<LogBuffer>), Box<dyn std::error::Error>>;

pub fn init_logging(env: &str) -> LogInitResult {
    let buffer: Arc<LogBuffer> = Arc::new(LogBuffer::new(512));
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("imgcore=info,warn"));

    let subscriber: Box<dyn Subscriber + Send + Sync> =
        match env {
            // dev：终端彩色输出 + 滚动文件 JSON（审计 F16-7——修复前 dev
            // 分支只有滚动文件 layer，无终端输出，与文档注释不符）。
            "dev" => {
                let file_appender = rolling::daily("logs", "imgcore.log");
                let file_layer = tracing_subscriber::fmt::layer()
                    .with_target(true)
                    .with_thread_ids(true)
                    .with_file(true)
                    .with_line_number(true)
                    .with_writer(file_appender)
                    .json()
                    .with_filter(filter.clone());
                let term_layer = tracing_subscriber::fmt::layer()
                    .with_target(true)
                    .with_thread_ids(true)
                    .with_file(true)
                    .with_line_number(true)
                    .with_filter(filter.clone());
                Box::new(
                    tracing_subscriber::registry()
                        .with(term_layer)
                        .with(file_layer)
                        .with(
                            crate::log_buffer::with_log_bridge(Arc::clone(&buffer))
                                .with_filter(filter),
                        ),
                )
            }
            "production" => {
                let file_appender = rolling::daily("logs", "imgcore.log");
                let fmt_layer = tracing_subscriber::fmt::layer()
                    .with_target(true)
                    .with_thread_ids(true)
                    .with_file(true)
                    .with_line_number(true)
                    .with_writer(file_appender)
                    .json()
                    .with_filter(filter.clone());
                Box::new(tracing_subscriber::registry().with(fmt_layer).with(
                    crate::log_buffer::with_log_bridge(Arc::clone(&buffer)).with_filter(filter),
                ))
            }
            _ => {
                let fmt_layer = tracing_subscriber::fmt::layer()
                    .with_target(true)
                    .with_thread_ids(true)
                    .with_file(true)
                    .with_line_number(true)
                    .with_filter(filter.clone());
                Box::new(tracing_subscriber::registry().with(fmt_layer).with(
                    crate::log_buffer::with_log_bridge(Arc::clone(&buffer)).with_filter(filter),
                ))
            }
        };

    Ok((subscriber, buffer))
}
