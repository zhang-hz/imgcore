//! Plugin registry for managing loaded plugins.

use crate::errors::PluginError;
use crate::loader::LoadedPlugin;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

/// A registry of loaded plugins, keyed by their manifest name.
#[derive(Serialize, Deserialize)]
pub struct PluginRegistry {
    plugins: HashMap<String, LoadedPlugin>,
}

impl PluginRegistry {
    /// Create a new empty plugin registry.
    pub fn new() -> Self {
        PluginRegistry {
            plugins: HashMap::new(),
        }
    }

    /// Insert a loaded plugin into the registry.
    ///
    /// If a plugin with the same name already exists, it is replaced.
    pub fn insert(&mut self, plugin: LoadedPlugin) {
        let name = plugin.manifest.name.clone();
        self.plugins.insert(name, plugin);
    }

    /// Get a reference to a loaded plugin by name.
    pub fn get(&self, name: &str) -> Option<&LoadedPlugin> {
        self.plugins.get(name)
    }

    /// Iterate over all registered plugins.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &LoadedPlugin)> {
        self.plugins.iter()
    }

    /// Load a plugin from the given directory and add it to the registry.
    ///
    /// This is a convenience wrapper around `LoadedPlugin::load` + `insert`.
    pub fn load_plugin_dir(&mut self, dir: &Path) -> Result<(), PluginError> {
        let plugin = LoadedPlugin::load(dir)?;
        self.insert(plugin);
        Ok(())
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}
