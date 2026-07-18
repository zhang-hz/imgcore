//! PluginManifest definition and parsing.

use serde::{Deserialize, Serialize};

/// Default entry point symbol name.
fn default_entry() -> String {
    "imgcore_register_nodes".into()
}

/// A capability provided by a plugin.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProvidesCapability {
    /// A graph node (operator) provided by the plugin.
    Node {
        /// Unique identifier for the node type.
        id: String,
        /// Human-readable display name for the node.
        display_name: String,
    },
    /// A custom widget provided by the plugin.
    #[serde(rename = "custom_widget")]
    CustomWidget {
        /// Kind of custom widget provided.
        widget_kind: String,
    },
}

/// Declared metadata for a plugin, typically read from `manifest.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    /// Unique name of the plugin.
    pub name: String,
    /// Semantic version of the plugin.
    pub version: String,
    /// Author name (optional).
    #[serde(default)]
    pub author: String,
    /// Human-readable description (optional).
    #[serde(default)]
    pub description: String,
    /// Symbol name to call when registering nodes.
    #[serde(default = "default_entry")]
    pub entry_point: String,
    /// Minimum host ABI version supported.
    pub abi_min: u32,
    /// Maximum host ABI version supported.
    pub abi_max: u32,
    /// List of capabilities this plugin provides.
    #[serde(default)]
    pub provides: Vec<ProvidesCapability>,
}

impl PluginManifest {
    /// Parse a `PluginManifest` from a JSON byte slice.
    pub fn from_json(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(bytes)
    }

    /// Returns `true` if this plugin supports the given host ABI version.
    pub fn supports_abi(&self, host_abi: u32) -> bool {
        host_abi >= self.abi_min && host_abi <= self.abi_max
    }
}
