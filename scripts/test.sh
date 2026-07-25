#!/bin/bash
# scripts/test.sh — 统一测试入口
set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/utils/log.sh"

log_section
log_info "🧪 imgcore test suite"
log_section

arg="${1#--}"
case "${arg:-all}" in
  rust)
    log_step "Rust tests"
    cargo test --workspace
    ;;
  frontend)
    log_step "Frontend tests"
    cd "$SCRIPT_DIR/../frontend" && npx vitest run
    ;;
  no-tauri)
    log_step "Non-Tauri tests"
    cargo test -p imgcore-state -p imgcore-thumb -p imgcore-tasks
    ;;
  fuzz)
    log_step "Fuzz tests"
    cargo fuzz run schema_parser -- -runs=10000
    ;;
  all|*)
    log_step "Rust tests"
    cargo test --workspace
    log_step "Frontend tests"
    cd "$SCRIPT_DIR/../frontend" && npx vitest run
    log_step "Done"
    ;;
esac
