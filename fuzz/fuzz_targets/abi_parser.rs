#![no_main]
use libfuzzer_sys::fuzz_target;

// 插件清单 ABI 解析（PluginManifest::from_json）：任意输入不得 panic，
// 非法声明（如未知权限串）必须以 Err 返回而非崩溃（strict 解析）。
fuzz_target!(|data: &[u8]| {
    let _ = imgcore_plugin::PluginManifest::from_json(data);
});
