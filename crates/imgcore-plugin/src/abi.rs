//! ABI constants for imgcore plugin system.

pub const ABI_VERSION: u32 = 1;

pub const SYM_ABI_VERSION: &str = "imgcore_plugin_abi_version";
pub const SYM_REGISTER_NODES: &str = "imgcore_register_nodes";
pub const SYM_PLUGIN_INIT: &str = "imgcore_plugin_init";
pub const SYM_PLUGIN_FINI: &str = "imgcore_plugin_fini";
pub const SYM_PLUGIN_CONFIGURE: &str = "imgcore_plugin_configure";
