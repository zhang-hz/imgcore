//! Plugin error types.

/// Errors that can occur during plugin loading and lifecycle operations.
#[derive(Debug, thiserror::Error)]
pub enum PluginError {
    /// Plugin manifest could not be parsed.
    #[error("manifest error: {0}")]
    Manifest(
        #[from]
        #[source]
        serde_json::Error,
    ),
    /// Plugin ABI version is incompatible with the host.
    #[error("ABI version {plugin_ver} not supported by host {host_ver}")]
    AbiVersion {
        /// Plugin's reported ABI version.
        plugin_ver: u32,
        /// Host's expected ABI version.
        host_ver: u32,
    },
    /// Dynamic library could not be loaded (dlopen / LoadLibrary failed).
    #[error("dlopen failed: {0}")]
    DlOpen(String),
    /// A required symbol was not found in the loaded library.
    #[error("symbol not found: {0}")]
    SymbolNotFound(String),
    /// Plugin init function returned a non-zero exit code.
    #[error("plugin init failed with code {0}")]
    InitFailed(i32),
    /// An I/O error occurred.
    #[error("I/O error: {0}")]
    Io(
        #[from]
        #[source]
        std::io::Error,
    ),
    /// No library handle available (plugin was deserialized, not loaded).
    #[error("plugin has no library handle")]
    NoLibrary,
    /// Other miscellaneous error.
    #[error("{0}")]
    Other(String),
}

impl From<libloading::Error> for PluginError {
    fn from(e: libloading::Error) -> Self {
        PluginError::DlOpen(e.to_string())
    }
}
