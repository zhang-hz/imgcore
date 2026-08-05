use crate::{AppState, StateResult};
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::fs;

/// 状态持久化器（审计 F16/F17/F23 修复）。公开 API（load/save）保持不变；
/// 内部新增写盘串行化与唯一临时文件名：命令 save 与自动保存并发时不会
/// 交错写坏同一 tmp 文件，临时文件名不可预测不跟随预置符号链接。
#[derive(Debug)]
pub struct Persister {
    path: std::path::PathBuf,
    /// 写盘互斥：同一时刻只允许一个 save 在途（审计 F17——所有保存共用
    /// 固定 tmp 路径时并发写可截断/交错，rename 后成为撕裂的非法 JSON）。
    lock: tokio::sync::Mutex<()>,
}

impl Persister {
    pub fn new(path: impl Into<std::path::PathBuf>) -> Self {
        Self {
            path: path.into(),
            lock: tokio::sync::Mutex::new(()),
        }
    }

    /// Atomic write: unique temp file + rename.
    pub async fn save(&self, state: &AppState) -> StateResult<()> {
        let json = serde_json::to_string_pretty(state)?;
        // 内部串行化：锁内完成临时文件写入与 rename，保证同一时刻只有
        // 一个写盘在途，避免命令 save 与自动保存交错写坏状态文件（F17）。
        let _guard = self.lock.lock().await;
        let tmp = self.unique_tmp_path();
        fs::write(&tmp, json).await?;
        fs::rename(&tmp, &self.path).await?;
        Ok(())
    }

    /// 唯一临时文件路径：进程 id + 递增序号 + 随机后缀，与目标同目录
    /// 保证 fs::rename 原子替换。文件名不可预测，攻击者无法预置同名
    /// 符号链接让 fs::write 跟随（审计 F23）。
    fn unique_tmp_path(&self) -> std::path::PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let suffix = uuid::Uuid::new_v4().simple();
        self.path
            .with_extension(format!("tmp.{}.{}.{}", std::process::id(), seq, suffix))
    }

    pub async fn load(&self) -> StateResult<AppState> {
        let bytes = fs::read(&self.path).await?;
        let state: AppState = serde_json::from_slice(&bytes)?;
        if state.version != super::app_state::STATE_VERSION {
            return Err(crate::StateError::VersionMismatch {
                expected: super::app_state::STATE_VERSION,
                found: state.version,
            });
        }
        Ok(state)
    }
}
