//! Plugin loading via dlopen / LoadLibrary.

use crate::abi;
use crate::errors::PluginError;
use crate::manifest::PluginManifest;
use libloading::Library;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;

/// Returns a placeholder `Arc<Library>` for deserialization.
///
/// `#[serde(skip)]` calls this during deserialization. A deserialized
/// `LoadedPlugin` without a real library handle must not be used for FFI.
fn no_library() -> Arc<Library> {
    panic!("LoadedPlugin cannot be deserialized without a library handle")
}

/// A plugin that has been loaded from a dynamic library.
#[derive(Serialize, Deserialize)]
pub struct LoadedPlugin {
    /// Parsed manifest metadata.
    pub manifest: PluginManifest,
    /// Handle to the loaded dynamic library.
    #[serde(skip, default = "no_library")]
    pub library: Arc<Library>,
}

impl LoadedPlugin {
    /// Load a plugin from a directory containing `manifest.json` and the shared library.
    ///
    /// The library is expected to be named `lib{name}.so` on Unix or `{name}.dll` on Windows,
    /// where `{name}` is taken from the manifest's `name` field.
    pub fn load(plugin_dir: &Path) -> Result<Self, PluginError> {
        // 1. Read and parse manifest.json
        let manifest_path = plugin_dir.join("manifest.json");
        let manifest_bytes = std::fs::read(&manifest_path)?;
        let manifest = PluginManifest::from_json(&manifest_bytes)?;

        // 2. Verify ABI compatibility
        if !manifest.supports_abi(abi::ABI_VERSION) {
            return Err(PluginError::AbiVersion {
                plugin_ver: manifest.abi_min,
                host_ver: abi::ABI_VERSION,
            });
        }

        // 3. Determine library filename
        let lib_name = if cfg!(unix) {
            format!("lib{}.so", manifest.name)
        } else {
            format!("{}.dll", manifest.name)
        };
        let lib_path = plugin_dir.join(&lib_name);

        // 4. dlopen the library
        let library = Arc::new(unsafe { Library::new(&lib_path)? });

        // 5. Verify the ABI version symbol
        let abi_version_fn: libloading::Symbol<extern "C" fn() -> u32> =
            unsafe { library.get(b"imgcore_plugin_abi_version\0")? };

        let plugin_abi = abi_version_fn();
        if plugin_abi != abi::ABI_VERSION {
            return Err(PluginError::AbiVersion {
                plugin_ver: plugin_abi,
                host_ver: abi::ABI_VERSION,
            });
        }

        Ok(LoadedPlugin { manifest, library })
    }
}
