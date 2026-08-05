#![deny(unsafe_op_in_unsafe_fn)]
#![allow(missing_docs)]

pub mod app_state;
pub mod batch;
pub mod errors;
pub mod library;
pub mod persist;
pub mod preset;
pub mod settings;

pub use app_state::AppState;
pub use batch::{BatchProcessParams, BatchRecord, ItemRecord};
pub use errors::{StateError, StateResult};
pub use library::{FileEntry, FileGroup, FileLibrary};
pub use persist::Persister;
pub use preset::Preset;
pub use settings::{GpsProvider, RawEngine, Settings, SettingsPatch};
