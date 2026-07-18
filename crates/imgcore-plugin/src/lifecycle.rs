//! Plugin lifecycle helpers: init, fini, configure.

use crate::abi::{SYM_PLUGIN_FINI, SYM_PLUGIN_INIT};
use crate::errors::PluginError;
use crate::loader::LoadedPlugin;

/// Call the plugin's `imgcore_plugin_init()` function.
///
/// Returns an error if the symbol is not found or if it returns a non-zero value.
pub fn call_init(plugin: &LoadedPlugin) -> Result<(), PluginError> {
    let func: libloading::Symbol<extern "C" fn() -> i32> = unsafe {
        plugin
            .library
            .as_ref()
            .ok_or(PluginError::NoLibrary)?
            .get(b"imgcore_plugin_init\0")
            .map_err(|_| PluginError::SymbolNotFound(SYM_PLUGIN_INIT.into()))?
    };
    let rc = func();
    if rc != 0 {
        return Err(PluginError::InitFailed(rc));
    }
    Ok(())
}

/// Call the plugin's `imgcore_plugin_fini()` function.
///
/// Returns an error if the symbol is not found. The return value is currently
/// informational and a non-zero result is treated as success.
pub fn call_fini(plugin: &LoadedPlugin) -> Result<(), PluginError> {
    let func: libloading::Symbol<extern "C" fn() -> i32> = unsafe {
        plugin
            .library
            .as_ref()
            .ok_or(PluginError::NoLibrary)?
            .get(b"imgcore_plugin_fini\0")
            .map_err(|_| PluginError::SymbolNotFound(SYM_PLUGIN_FINI.into()))?
    };
    let rc = func();
    if rc != 0 {
        // Defined as informational; still report but don't fail
        tracing::warn!("plugin fini returned non-zero: {}", rc);
    }
    Ok(())
}

/// Call a configure function on the plugin if it exports one.
///
/// Convention: the symbol name is `imgcore_plugin_configure`.
/// Returns an error if the symbol is found but returns non-zero, or if the
/// symbol is missing (which is allowed).
pub fn call_configure(plugin: &LoadedPlugin, config: &str) -> Result<(), PluginError> {
    let config_c = std::ffi::CString::new(config)
        .map_err(|e| PluginError::Other(format!("invalid config string: {e}")))?;

    let func: libloading::Symbol<extern "C" fn(*const std::ffi::c_char) -> i32> = unsafe {
        match plugin
            .library
            .as_ref()
            .and_then(|lib| lib.get(b"imgcore_plugin_configure\0").ok())
        {
            Some(sym) => sym,
            None => {
                // configure is optional
                return Ok(());
            }
        }
    };
    let rc = func(config_c.as_ptr());
    if rc != 0 {
        return Err(PluginError::Other(format!(
            "plugin configure failed with code {}",
            rc
        )));
    }
    Ok(())
}
