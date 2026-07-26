#![deny(unsafe_op_in_unsafe_fn)]
#![allow(missing_docs)]

pub mod error;
pub mod logging;

#[cfg(feature = "tauri-backend")]
pub mod commands;
pub mod events;
pub mod runtime;
pub mod state;

#[cfg(feature = "tauri-backend")]
pub use commands::*;
pub use events::*;
pub use state::*;
