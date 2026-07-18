//! C-ABI compatible types for plugin node descriptors.

/// API provided by the host to plugins.
#[repr(C)]
pub struct HostApiV1 {
    /// ABI version of the host API.
    pub abi_version: u32,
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
