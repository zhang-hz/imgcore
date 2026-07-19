//! imgcore-dag: DAG graph engine for image processing pipelines.
//!
//! This crate provides the core data-flow graph engine for the imgcore photo
//! processing pipeline, including graph construction, topological ordering,
//! execution, caching, cancellation, eventing, undo/redo, metrics, and
//! serialisation.

pub mod cache;
pub mod cancel;
pub mod errors;
pub mod events;
pub mod executor;
pub mod graph;
pub mod invalidation;
pub mod metrics;
pub mod node;
pub mod persistence;
pub mod scheduler;
pub mod topology;
pub mod undo;
pub mod watchdog;

pub use cache::NodeCache;
pub use cancel::CancelToken;
pub use errors::{DagError, DagResult};
pub use events::{DagEvent, EventBus};
pub use graph::{Edge, Graph, NodeId};
pub use node::NodeDescriptor;
pub use persistence::PersistedGraph;
pub use scheduler::{Debouncer, Scheduler};
pub use undo::UndoStack;
pub use watchdog::Watchdog;
