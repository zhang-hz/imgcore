//! imgcore-plugin: plugin ABI, manifest, loader, and lifecycle management.

pub mod abi;
pub mod descriptor;
pub mod errors;
pub mod lifecycle;
pub mod loader;
pub mod manifest;
pub mod registry;

pub use abi::ABI_VERSION;
pub use errors::PluginError;
pub use loader::LoadedPlugin;
pub use manifest::PluginManifest;
pub use registry::PluginRegistry;
