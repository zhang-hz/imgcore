# Plugin Author Manual

## Overview

imgcore plugins are dynamically loaded shared libraries (.so on Linux, .dll on Windows)
that export specific C ABI symbols. They register operator nodes with the DAG engine.

## ABI Contract

Each plugin must export:

1. **`imgcore_plugin_abi_version()`** — returns `uint32_t`, must match host ABI version
2. **`imgcore_register_nodes(host, register, ctx)`** — called during loading to register nodes
3. **`imgcore_plugin_init()`** (optional) — called after loading
4. **`imgcore_plugin_fini()`** (optional) — called before unloading

## manifest.json

```json
{
  "name": "my_plugin",
  "version": "0.1.0",
  "author": "Your Name",
  "description": "My awesome filter",
  "abi_min": 1,
  "abi_max": 1,
  "provides": []
}
```

Place this file in your plugin directory alongside the compiled shared library.

## Plugin Node Descriptor

Each registered node provides:
- `id` — unique node identifier
- `display_name` — human-readable name
- `schema_json` — JSON Schema describing parameters
- Lifecycle functions: `create`, `destroy`, `set_params`, `process`

## Example

See `examples/plugins/hue_shift/` for a complete example.

## Building

```bash
cd examples/plugins/hue_shift
cargo build --release
# Copy to plugin directory:
cp target/release/libhue_shift.so /path/to/imgcore/plugins/hue_shift/
```

## JSON Schema Parameters

Operators declare their UI parameters as JSON Schema. Supported types:
- `number` with `minimum`/`maximum`/`default`
- `integer` with `minimum`/`maximum`
- `boolean` with default
- `enum` for dropdowns
- `array` for curves/LUTs

Custom widgets can be declared via `CustomWidget` trait.
