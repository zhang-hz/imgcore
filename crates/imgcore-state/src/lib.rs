#![allow(unused_imports, unused_variables, dead_code)]
#![deny(unsafe_op_in_unsafe_fn)]
#![allow(missing_docs, clippy::all)]

pub mod app_state;
pub mod errors;
pub mod library;
pub mod persist;
pub mod preset;
pub mod settings;

pub use app_state::AppState;
pub use errors::{StateError, StateResult};
pub use library::{FileEntry, FileGroup, FileLibrary};
pub use persist::Persister;
pub use preset::Preset;
pub use settings::{GpsProvider, RawEngine, Settings};
