#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

pub mod batch;
pub mod cancel;
pub mod errors;
pub mod group;
pub mod parallel;
pub mod progress;
pub mod task;

pub use batch::{BatchScheduler, BatchState};
pub use cancel::CancelToken;
pub use errors::{BatchError, BatchResult};
pub use group::{FileGroup, GroupManager};
pub use parallel::execute_layer_parallel;
pub use progress::{BatchProgress, ProgressChannel};
pub use task::{BatchTask, TaskResult};
