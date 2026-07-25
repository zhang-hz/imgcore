use tracing_subscriber::EnvFilter;
use tracing_appender::rolling;

/// 初始化日志系统
///
/// `env` 参数:
/// - "dev": 终端彩色输出 + 滚动文件 JSON
/// - "production": 滚动文件 JSON
/// - 其他: 仅终端输出
pub fn init_logging(env: &str) -> Result<(), Box<dyn std::error::Error>> {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("imgcore=info,warn"));

    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true);

    match env {
        "dev" => {
            let file_appender = rolling::daily("logs", "imgcore.log");
            subscriber
                .with_writer(file_appender)
                .json()
                .init();
        }
        "production" => {
            let file_appender = rolling::daily("logs", "imgcore.log");
            subscriber
                .with_writer(file_appender)
                .json()
                .init();
        }
        _ => {
            subscriber.init();
        }
    }

    tracing::info!("Logging initialized (env: {})", env);
    Ok(())
}
