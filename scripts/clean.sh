#!/bin/bash
# scripts/clean.sh — 清理构建产物
set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/utils/log.sh"

log_info "Cleaning Rust build artifacts..."
cargo clean

log_info "Cleaning frontend build..."
rm -rf "$SCRIPT_DIR/../frontend/dist"
rm -rf "$SCRIPT_DIR/../frontend/node_modules/.vite"

log_info "Cleaning backup files..."
find "$SCRIPT_DIR/.." -name "*.rs.bk" -delete 2>/dev/null || true
rm -f "$SCRIPT_DIR/../Cargo.lock.bak"

if [[ "$CLEAN_DEEP" == "true" ]]; then
  log_info "Deep clean: removing node_modules..."
  rm -rf "$SCRIPT_DIR/../frontend/node_modules"
fi

log_ok "Clean complete"
