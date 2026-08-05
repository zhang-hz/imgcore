#![no_main]
use libfuzzer_sys::fuzz_target;

// 预设（Preset）完整反序列化路径：嵌套 PersistedGraph + PresetMetadata。
// 与 dag_serde（裸 PersistedGraph）区分——本靶走 imgcore_state::Preset 入口。
fuzz_target!(|data: &[u8]| {
    let _: Result<imgcore_state::Preset, _> = serde_json::from_slice(data);
});
