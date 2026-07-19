//! imgcore-plugin: plugin ABI, manifest, loader, and lifecycle management.
//!
//! # Threading model
//!
//! The FFI descriptors in [`descriptor`] (`PluginOpOutput`, `PluginNodeDescriptor`)
//! are declared as `#[repr(C)]` types but contain raw pointers and are therefore
//! not automatically `Send`/`Sync`. The host manually implements `Send` and `Sync`
//! for them, on the following contract:
//!
//! * A `PluginNodeDescriptor` is a static table owned by the loaded plugin
//!   library. It is shared by reference across threads but never mutated after
//!   load. The `extern "C" fn` fields it contains dispatch into the plugin,
//!   which keeps per-instance state behind an opaque `ctx` handle, so calling
//!   `process` from multiple threads is safe as long as each thread uses its
//!   own `ctx`.
//! * A `PluginOpOutput` is single-threaded for the duration of a `process` call.
//!   The host owns the `pixels` buffer and is responsible for not aliasing it
//!   across threads. The plugin's `create` / `process` / `destroy` lifecycle is
//!   driven by the host from a single worker thread at a time.
//!
//! These `unsafe impl`s are what allow plugin-backed nodes to participate in
//! parallel export pipelines (e.g. via rayon).

pub mod abi;
pub mod descriptor;
pub mod errors;
pub mod host_api;
pub mod lifecycle;
pub mod loader;
pub mod manifest;
pub mod permissions;
pub mod registry;

pub use abi::ABI_VERSION;
pub use errors::PluginError;
pub use loader::LoadedPlugin;
pub use manifest::PluginManifest;
pub use permissions::{Permission, PermissionError, PermissionSet};
pub use registry::PluginRegistry;
