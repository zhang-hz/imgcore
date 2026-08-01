#![deny(unsafe_op_in_unsafe_fn)]
#![allow(missing_docs)]

pub mod error;
pub mod log_buffer;
pub mod logging;

#[cfg(feature = "tauri-backend")]
pub mod commands;
pub mod events;
pub mod runtime;
pub mod state;

#[cfg(feature = "tauri-backend")]
pub use commands::*;
pub use events::*;
// 显式列出（不用 glob）：`state::batch` 与 `commands::batch` 同名，
// glob 重导出会在 crate 根产生 ambiguous_glob_reexports 警告。
pub use state::{AppStateHandle, AppStateWrapper, PipelineRunState};
