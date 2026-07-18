use imgcore_plugin::descriptor::{HostApiV1, PluginNodeDescriptor, PluginOpOutput};
use std::ffi::CStr;

/// Wrapper around a raw pointer so it can be stored in a static.
#[derive(Copy, Clone)]
#[repr(transparent)]
struct HostPtr(*const HostApiV1);
unsafe impl Send for HostPtr {}
unsafe impl Sync for HostPtr {}

static HOST: std::sync::OnceLock<HostPtr> = std::sync::OnceLock::new();

#[no_mangle]
pub extern "C" fn imgcore_plugin_abi_version() -> u32 {
    1
}

#[no_mangle]
#[allow(clippy::manual_c_str_literals)]
pub extern "C" fn imgcore_register_nodes(
    host: *const HostApiV1,
    register: Option<extern "C" fn(*mut std::ffi::c_void, *const PluginNodeDescriptor)>,
    ctx: *mut std::ffi::c_void,
) -> i32 {
    let Some(reg) = register else {
        return -1;
    };
    let _ = HOST.set(HostPtr(host));
    let desc = PluginNodeDescriptor {
        abi_version: 1,
        id: CStr::from_bytes_with_nul(b"hue_shift.hue_rotate\0")
            .unwrap()
            .as_ptr(),
        display_name: CStr::from_bytes_with_nul(b"Hue Rotate\0").unwrap().as_ptr(),
        schema_json: CStr::from_bytes_with_nul(b"{\"type\":\"object\"}\0")
            .unwrap()
            .as_ptr(),
        context_size: 0,
        create: create_dummy,
        destroy: destroy_dummy,
        set_params: set_params_dummy,
        process: process_dummy,
    };
    reg(ctx, &desc as *const _);
    0
}

#[no_mangle]
pub extern "C" fn imgcore_plugin_init() -> i32 {
    0
}

#[no_mangle]
pub extern "C" fn imgcore_plugin_fini() -> i32 {
    0
}

extern "C" fn create_dummy(ctx_out: *mut *mut std::ffi::c_void) -> i32 {
    // SAFETY: caller guarantees ctx_out is valid.
    unsafe { *ctx_out = std::ptr::null_mut() };
    0
}

extern "C" fn destroy_dummy(_ctx: *mut std::ffi::c_void) {}

extern "C" fn set_params_dummy(_ctx: *mut std::ffi::c_void, _json: *const std::ffi::c_char) -> i32 {
    0
}

extern "C" fn process_dummy(
    _ctx: *mut std::ffi::c_void,
    _host: *const HostApiV1,
    _output: *mut PluginOpOutput,
) -> i32 {
    0
}
