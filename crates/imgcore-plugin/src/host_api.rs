//! Host-side [`HostApiV1`] instance and builder.
//!
//! The host installs one [`HostApiV1`] per plugin instance and passes a
//! pointer to it as the `host` argument of `PluginNodeDescriptor::process`.
//! All host-provided callbacks (`log`, `alloc_aligned`, `free_aligned`) live
//! here.
//!
//! # Construction
//!
//! * [`static_host_api`] — a process-wide default with no permissions. Used as
//!   a safe fallback (e.g. for tests) where no plugin-specific grants apply.
//! * [`make_host_api`] — builds a custom `HostApiV1` from a [`PermissionSet`]
//!   for a single plugin instance. The host calls this when wiring up each
//!   loaded plugin's `process` callback.

use crate::abi::ABI_VERSION;
use crate::descriptor::HostApiV1;
use crate::permissions::PermissionSet;
use std::os::raw::c_char;
use std::sync::OnceLock;
use tracing::{info, warn};

/// Default log level used by [`host_log`]. Mirrors the convention from the
/// `tracing` crate: 0 = info, anything else = warn.
const LOG_LEVEL_INFO: i32 = 0;

/// Process-wide default host API.
///
/// Lazily initialised on first access. Permissions are empty — this is the
/// "deny everything" default. Real plugins should use [`make_host_api`] with
/// their declared permissions instead.
static STATIC_HOST_API: OnceLock<HostApiV1> = OnceLock::new();

/// Returns a handle to the process-wide default [`HostApiV1`].
///
/// The pointer is stable for the lifetime of the process because the inner
/// value lives in a `OnceLock` (which never moves once initialised).
pub fn static_host_api() -> &'static HostApiV1 {
    STATIC_HOST_API.get_or_init(|| make_host_api(PermissionSet::new()))
}

/// Build a [`HostApiV1`] from a [`PermissionSet`].
///
/// All plugins start from this template; tests can call this directly to
/// inspect host behaviour under specific grants.
pub fn make_host_api(permissions: PermissionSet) -> HostApiV1 {
    HostApiV1 {
        abi_version: ABI_VERSION,
        permissions,
        log: host_log,
        alloc_aligned: host_alloc_aligned,
        free_aligned: host_free_aligned,
    }
}

/// Host `log` callback installed into [`HostApiV1::log`].
///
/// The raw pointer dereference is wrapped in an `unsafe` block: the FFI
/// contract requires the caller (plugin) to pass a valid C string. Clippy's
/// `not_unsafe_ptr_arg_deref` lint wants us to mark the function `unsafe`, but
/// `HostApiV1::log` is a safe `extern "C" fn` field — keeping the host-side
/// callbacks safe matches the public API.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn host_log(level: i32, msg: *const c_char) {
    // SAFETY: the FFI contract requires `msg` to be a valid C string. Plugins
    // that violate this crash the process; we have no way to recover.
    let s = if msg.is_null() {
        std::borrow::Cow::Borrowed("(null)")
    } else {
        // SAFETY: caller (plugin code) promises msg is a valid C string.
        let cstr = unsafe { std::ffi::CStr::from_ptr(msg) };
        cstr.to_string_lossy()
    };
    match level {
        LOG_LEVEL_INFO => info!("plugin: {}", s),
        _ => warn!("plugin: {}", s),
    }
}

/// Host `alloc_aligned` callback.
///
/// Wraps [`std::alloc::alloc`] with a [`std::alloc::Layout`] built from the
/// requested size and alignment. Panics on invalid layout — the FFI contract
/// says plugins must ask for valid sizes.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "C" fn host_alloc_aligned(size: usize, alignment: usize) -> *mut std::ffi::c_void {
    let layout = match std::alloc::Layout::from_size_align(size, alignment) {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("plugin requested invalid alloc layout: {}", e);
            return std::ptr::null_mut();
        }
    };
    // SAFETY: layout is valid by construction above.
    unsafe { std::alloc::alloc(layout) as *mut std::ffi::c_void }
}

/// Host `free_aligned` callback.
///
/// # Caveat
///
/// The FFI surface only passes the pointer — we don't know the size or
/// alignment of the original allocation. SP1 plugins are expected to free
/// memory through the same allocator that produced it, so for the SP1
/// first-party plugins this is equivalent to calling
/// [`std::alloc::dealloc`] with a `Layout` reconstructed from plugin-tracked
/// metadata.
///
/// A production implementation would maintain an allocation hash table keyed
/// on the pointer (tracking `size`/`alignment` at `alloc_aligned` time). For
/// SP1 we no-op: a plugin that respects the contract will simply leak on
/// shutdown, which is acceptable for a short-lived test/eval build.
pub extern "C" fn host_free_aligned(_ptr: *mut std::ffi::c_void) {
    // No-op in SP1 — see doc above.
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::permissions::{check, Permission};

    #[test]
    fn static_host_api_has_no_permissions() {
        let api = static_host_api();
        assert_eq!(api.abi_version, ABI_VERSION);
        assert!(check(&api.permissions, Permission::FsRead).is_err());
        assert!(check(&api.permissions, Permission::Network).is_err());
    }

    #[test]
    fn make_host_api_carries_granted_permissions() {
        let mut granted = PermissionSet::new();
        granted.grant(Permission::FsRead);
        granted.grant(Permission::Network);
        let api = make_host_api(granted);
        assert!(check(&api.permissions, Permission::FsRead).is_ok());
        assert!(check(&api.permissions, Permission::Network).is_ok());
        assert!(check(&api.permissions, Permission::Exec).is_err());
    }

    #[test]
    fn host_alloc_aligned_returns_aligned_pointer() {
        // 64-byte aligned allocation of 256 bytes
        let ptr = host_alloc_aligned(256, 64);
        assert!(!ptr.is_null());
        assert_eq!(ptr as usize % 64, 0, "pointer must be 64-byte aligned");
        // Don't actually free — host_free_aligned is a no-op in SP1.
    }

    #[test]
    fn host_alloc_invalid_layout_returns_null() {
        // Non-power-of-two alignment is rejected by the global allocator.
        let ptr = host_alloc_aligned(16, 7);
        assert!(ptr.is_null());
    }
}
