//! C-ABI compatible types for plugin node descriptors.

use crate::permissions::PermissionSet;

/// API provided by the host to plugins.
///
/// # Permission context
///
/// `permissions` carries the granted set so plugins can self-check before
/// performing a restricted operation. For example, before reading a file the
/// plugin calls `host.permissions.contains(Permission::FsRead)` (or uses
/// [`crate::permissions::check`]).
///
/// The host constructs one `HostApiV1` per plugin instance (see
/// [`crate::host_api`]), with the `permissions` field populated from the
/// plugin's manifest declarations.
///
/// # FFI note
///
/// The struct is `#[repr(C)]` because the function-pointer fields must follow
/// a stable layout. `permissions` is a Rust `PermissionSet` (backed by
/// `HashSet`) — SP1 plugins are first-party Rust libraries that dereference
/// `host` directly, so this is fine. A future C-ABI plugin SDK would replace
/// this field with an opaque pointer + an extra `check_permission` callback.
#[repr(C)]
pub struct HostApiV1 {
    /// ABI version of the host API.
    pub abi_version: u32,
    /// Permissions granted to this plugin.
    pub permissions: PermissionSet,
    /// Log a message at the given level.
    pub log: extern "C" fn(level: i32, msg: *const std::ffi::c_char),
    /// Allocate a block of memory with the given alignment.
    pub alloc_aligned: extern "C" fn(size: usize, alignment: usize) -> *mut std::ffi::c_void,
    /// Free a block of memory previously allocated by `alloc_aligned`.
    pub free_aligned: extern "C" fn(ptr: *mut std::ffi::c_void),
}

/// Output buffer produced by a plugin node.
#[repr(C)]
pub struct PluginOpOutput {
    /// Pointer to pixel data (f32 planar).
    pub pixels: *mut f32,
    /// Width of the output image in pixels.
    pub width: u32,
    /// Height of the output image in pixels.
    pub height: u32,
    /// Number of channels per pixel.
    pub channels: u8,
    /// Stride in pixels between rows.
    pub stride_pixels: u32,
}

// SAFETY: `PluginOpOutput` is shared between the host and a single plugin
// process at a time. The host owns the lifetime of the `pixels` pointer and is
// responsible for ensuring that no other thread reads or writes the buffer
// during the FFI `process` call. This is enforced by the plugin lifecycle
// (create / process / destroy are called on the same thread) and by the
// `LoadedPlugin` abstraction, which keeps the plugin instance single-threaded.
// We therefore manually implement `Send` and `Sync` so that graph nodes backed
// by `PluginOpOutput` can be driven by parallel worker threads (e.g. via rayon)
// without violating the no-aliasing contract.
unsafe impl Send for PluginOpOutput {}
unsafe impl Sync for PluginOpOutput {}

/// Descriptor for a single plugin node (operator) registered by a plugin.
#[repr(C)]
pub struct PluginNodeDescriptor {
    /// ABI version this descriptor conforms to.
    pub abi_version: u32,
    /// Unique identifier for this node (e.g. `"hue_shift.hue_rotate"`).
    pub id: *const std::ffi::c_char,
    /// Human-readable display name.
    pub display_name: *const std::ffi::c_char,
    /// JSON schema string describing the parameters accepted by this node.
    pub schema_json: *const std::ffi::c_char,
    /// Size of the per-instance context struct (0 if no context needed).
    pub context_size: usize,
    /// Create a new node instance. Returns 0 on success.
    pub create: extern "C" fn(ctx_out: *mut *mut std::ffi::c_void) -> i32,
    /// Destroy a node instance previously created via `create`.
    pub destroy: extern "C" fn(ctx: *mut std::ffi::c_void),
    /// Set parameters on a node instance from a JSON string. Returns 0 on success.
    pub set_params: extern "C" fn(ctx: *mut std::ffi::c_void, json: *const std::ffi::c_char) -> i32,
    /// Execute the node's processing logic. Returns 0 on success.
    pub process: extern "C" fn(
        ctx: *mut std::ffi::c_void,
        host: *const HostApiV1,
        output: *mut PluginOpOutput,
    ) -> i32,
}

// SAFETY: A `PluginNodeDescriptor` is a static, table-of-functions shape shared
// by the host and a plugin library. The raw C string pointers (`id`,
// `display_name`, `schema_json`) point to `&'static CStr` values that live for
// the entire process lifetime (they are owned by the plugin's `.rodata`). The
// `extern "C" fn` pointers are inherently stateless: each call dispatches into
// the plugin, which manages per-instance state via the opaque `ctx` handle, so
// concurrent invocations of `process` across threads are safe as long as each
// thread uses its own `ctx`. The host upholds this through the plugin lifecycle
// (`LoadedPlugin` stores a descriptor once at load time and clones/reads it from
// worker threads, never mutating it). We therefore manually implement `Send` and
// `Sync` so that `PluginNodeDescriptor` instances can be freely shared across
// threads for graph scheduling.
unsafe impl Send for PluginNodeDescriptor {}
unsafe impl Sync for PluginNodeDescriptor {}
