#![deny(unsafe_op_in_unsafe_fn)]
#![allow(missing_docs)]

pub mod batch;
pub mod cancel;
pub mod errors;
pub mod execution;
pub mod group;
pub mod parallel;
pub mod pause;
pub mod progress;
pub mod task;

pub use batch::{BatchScheduler, BatchState};
pub use cancel::CancelToken;
pub use errors::{BatchError, BatchResult};
pub use group::GroupManager;
pub use imgcore_state::FileGroup;
pub use parallel::execute_layer_parallel;
pub use pause::PauseToken;
pub use progress::{BatchProgress, BatchProgressState, ProgressChannel};
pub use task::{BatchTask, TaskResult};
