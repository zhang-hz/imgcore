#!/bin/bash
# scripts/check.sh — 全量质量检查
set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/utils/log.sh"

TOTAL=9; PASSED=0; FAILED=0

check_step() {
  local num=$1 name=$2 cmd=$3
  log_step "[$num/$TOTAL] $name"
  if eval "$cmd"; then
    ((PASSED++))
    log_ok "$name"
  else
    ((FAILED++))
    log_error "$name FAILED"
    [[ "${SKIP_CONTINUE:-false}" != "true" ]] && exit 1
  fi
}

log_section
log_info "⚠️  imgcore check v$(cargo metadata --format-version 1 --no-deps 2>/dev/null | grep -o '"version":"[^"]*"' | head -1 | cut -d'"' -f4 || echo '?')"
log_section

[[ -z "$SKIP_FMT" ]] && check_step 1 "Rust format" "cargo fmt --all -- --check"
[[ -z "$SKIP_CLIPPY" ]] && check_step 2 "Rust clippy" "cargo clippy --workspace --all-targets -- -D warnings"
[[ -z "$SKIP_BUILD" ]] && check_step 3 "Rust build" "cargo build --workspace --all-targets"
check_step 4 "Rust test" "cargo test --workspace"
[[ -z "$SKIP_NO_TAURI" ]] && check_step 5 "Non-Tauri test" "cargo test -p imgcore-state -p imgcore-thumb -p imgcore-tasks"
check_step 6 "TS typecheck" "cd \"$SCRIPT_DIR/../frontend\" && npx tsc --noEmit"
[[ -z "$SKIP_LINT" ]] && check_step 7 "ESLint" "cd \"$SCRIPT_DIR/../frontend\" && npx eslint src/"
check_step 8 "Frontend test" "cd \"$SCRIPT_DIR/../frontend\" && npx vitest run"
check_step 9 "Frontend build" "cd \"$SCRIPT_DIR/../frontend\" && npx vite build"

log_section
log_info "✓ $PASSED/$TOTAL checks passed"
[[ $FAILED -gt 0 ]] && log_error "$FAILED checks failed"
log_section
