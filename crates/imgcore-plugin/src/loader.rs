//! Plugin loading via dlopen / LoadLibrary.

use crate::abi;
use crate::errors::PluginError;
use crate::manifest::PluginManifest;
use crate::permissions::PermissionSet;
use libloading::Library;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;

/// A plugin that has been loaded from a dynamic library.
#[derive(Serialize, Deserialize)]
pub struct LoadedPlugin {
    /// Parsed manifest metadata.
    pub manifest: PluginManifest,
    /// Permissions granted to this plugin (mirrors `manifest.permissions`).
    ///
    /// The host enforces these: any restricted operation must consult this
    /// set before proceeding. Plugins receive a copy via
    /// `HostApiV1::permissions` so they can self-check too.
    pub permissions: PermissionSet,
    /// Handle to the loaded dynamic library.
    ///
    /// `None` when deserialized — only the `load()` constructor produces `Some`.
    #[serde(skip)]
    pub library: Option<Arc<Library>>,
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

        // Snapshot the declared permissions before moving the manifest into
        // the returned struct.
        let permissions = PermissionSet::from_vec(manifest.permissions.clone());

        Ok(LoadedPlugin {
            manifest,
            permissions,
            library: Some(library),
        })
    }
}
