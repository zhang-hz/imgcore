#![no_main]
use libfuzzer_sys::fuzz_target;
use imgcore_plugin::manifest::PluginManifest;

fuzz_target!(|data: &[u8]| {
    let _ = PluginManifest::from_json(data);
});