//! Re-export of the canonical [`CancelToken`] defined in `imgcore-ops-sdk`.
//!
//! 历史上本 crate 自带同构的 `CancelToken`（AtomicBool 封装，接口相同）。
//! 与 `imgcore-dag` 的做法一致（见 imgcore-dag/src/cancel.rs），改为重导出
//! ops-sdk 的权威实现：若类型不同，`execute_layer_parallel` 无法把调用方
//! 令牌注入算子 `OpContext`（`ctx.cancel` 字段是 ops-sdk 类型），算子内
//! `ctx.cancel.is_cancelled()` 将永远观察不到外部取消（audit P0-E-7）。
pub use imgcore_ops_sdk::CancelToken;
