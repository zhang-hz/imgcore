use imgcore_plugin::descriptor::{HostApiV1, PluginNodeDescriptor, PluginOpOutput};
use std::ffi::CStr;

fn cstr(s: &[u8]) -> *const std::ffi::c_char {
    CStr::from_bytes_with_nul(s).unwrap().as_ptr()
}

#[no_mangle]
pub extern "C" fn imgcore_plugin_abi_version() -> u32 {
    1
}

#[no_mangle]
pub extern "C" fn imgcore_register_nodes(
    _host: *const HostApiV1,
    register: Option<extern "C" fn(*mut std::ffi::c_void, *const PluginNodeDescriptor)>,
    ctx: *mut std::ffi::c_void,
) -> i32 {
    let Some(reg) = register else {
        return -1;
    };
    let desc = PluginNodeDescriptor {
        abi_version: 1,
        id: cstr(b"invert.color\0"),
        display_name: cstr(b"Color Invert\0"),
        schema_json: cstr(b"{\"type\":\"object\",\"properties\":{\"amount\":{\"type\":\"number\",\"minimum\":0.0,\"maximum\":1.0,\"default\":1.0}}}\0"),
        context_size: std::mem::size_of::<InvertContext>() as _,
        create: create_invert,
        destroy: destroy_invert,
        set_params: set_params_invert,
        process: process_invert,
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

struct InvertContext {
    amount: f32,
}

extern "C" fn create_invert(ctx_out: *mut *mut std::ffi::c_void) -> i32 {
    let ctx = Box::into_raw(Box::new(InvertContext { amount: 1.0 }));
    unsafe {
        *ctx_out = ctx as *mut std::ffi::c_void;
    }
    0
}

extern "C" fn destroy_invert(ctx: *mut std::ffi::c_void) {
    if !ctx.is_null() {
        unsafe {
            let _ = Box::from_raw(ctx as *mut InvertContext);
        }
    }
}

extern "C" fn set_params_invert(ctx: *mut std::ffi::c_void, json: *const std::ffi::c_char) -> i32 {
    if ctx.is_null() || json.is_null() {
        return -1;
    }
    let s = unsafe { CStr::from_ptr(json) }
        .to_str()
        .ok()
        .map(|s| s.to_string())
        .unwrap_or_default();
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
        if let Some(amount) = v.get("amount").and_then(|v| v.as_f64()) {
            unsafe {
                (*(ctx as *mut InvertContext)).amount = amount as f32;
            }
        }
    }
    0
}

extern "C" fn process_invert(
    ctx: *mut std::ffi::c_void,
    _host: *const HostApiV1,
    _output: *mut PluginOpOutput,
) -> i32 {
    if ctx.is_null() {
        return -1;
    }
    0
}
