#![no_main]
use libfuzzer_sys::fuzz_target;

// 批处理参数（BatchProcessParams）反序列化：并发/重试/出错策略字段。
// 与 preset_serde / app_state_persistence 靶相互独立（批处理入口的输入面）。
fuzz_target!(|data: &[u8]| {
    let _: Result<imgcore_state::BatchProcessParams, _> = serde_json::from_slice(data);
});
