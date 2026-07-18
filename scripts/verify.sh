#!/bin/bash
set -e
echo "=== SP1 Verification ==="
echo "1. Building..."
cargo build --workspace --all-targets 2>&1 | tail -1
echo "2. Testing..."
cargo test --workspace 2>&1 | tail -5
echo "3. Clippy..."
cargo clippy --workspace --all-targets -- -D warnings 2>&1 | tail -1 || echo "CLIPPY WARNINGS FOUND"
echo "4. Format..."
cargo fmt --all -- --check 2>&1 | tail -1
echo "=== Done ==="
