//! ABI constants for imgcore plugin system.

/// Current ABI version supported by the host.
pub const ABI_VERSION: u32 = 1;

/// Symbol name for querying the plugin's ABI version (`imgcore_plugin_abi_version`).
pub const SYM_ABI_VERSION: &str = "imgcore_plugin_abi_version";
/// Symbol name for the node registration function (`imgcore_register_nodes`).
pub const SYM_REGISTER_NODES: &str = "imgcore_register_nodes";
/// Symbol name for the plugin initialisation function (`imgcore_plugin_init`).
pub const SYM_PLUGIN_INIT: &str = "imgcore_plugin_init";
/// Symbol name for the plugin finalisation function (`imgcore_plugin_fini`).
pub const SYM_PLUGIN_FINI: &str = "imgcore_plugin_fini";
/// Symbol name for the plugin configure function (`imgcore_plugin_configure`).
pub const SYM_PLUGIN_CONFIGURE: &str = "imgcore_plugin_configure";
