#!/bin/bash
# scripts/check.sh — 全量质量检查
set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/utils/log.sh"

PASSED=0; FAILED=0

check_step() {
  local num=$1 name=$2 cmd=$3
  log_step "[$num/$TOTAL] $name"
  if eval "$cmd"; then
    PASSED=$((PASSED+1))
    log_ok "$name"
  else
    FAILED=$((FAILED+1))
    log_error "$name FAILED"
    [[ "${SKIP_CONTINUE:-false}" != "true" ]] && exit 1
  fi
}

STEPS=()
[[ -z "$SKIP_FMT" ]] && STEPS+=("Rust format")
[[ -z "$SKIP_CLIPPY" ]] && STEPS+=("Rust clippy")
[[ -z "$SKIP_BUILD" ]] && STEPS+=("Rust build")
STEPS+=("Rust test")
[[ -z "$SKIP_NO_TAURI" ]] && STEPS+=("Non-Tauri test")
STEPS+=("TS typecheck")
[[ -z "$SKIP_LINT" ]] && STEPS+=("ESLint")
STEPS+=("Frontend test")
STEPS+=("Frontend build")
[[ -z "$SKIP_IPC" ]] && STEPS+=("IPC contract")

TOTAL=${#STEPS[@]}

log_section
log_info "⚠️  imgcore check v$(cargo metadata --format-version 1 --no-deps 2>/dev/null | grep -o '"version":"[^"]*"' | head -1 | cut -d'"' -f4 || echo '?')"
log_section

num=0
for name in "${STEPS[@]}"; do
  num=$((num+1))
  case "$name" in
    "Rust format")   cmd="cargo fmt --all -- --check" ;;
    "Rust clippy")   cmd="cargo clippy --workspace --all-targets -- -D warnings" ;;
    "Rust build")    cmd="cargo build --workspace --all-targets" ;;
    "Rust test")     cmd="cargo test --workspace" ;;
    "Non-Tauri test") cmd="cargo test -p imgcore-state -p imgcore-thumb -p imgcore-tasks" ;;
    "TS typecheck")  cmd="cd \"$SCRIPT_DIR/../frontend\" && npx tsc --noEmit" ;;
    "ESLint")        cmd="cd \"$SCRIPT_DIR/../frontend\" && npx eslint src/" ;;
    "Frontend test") cmd="cd \"$SCRIPT_DIR/../frontend\" && npx vitest run" ;;
    "Frontend build") cmd="cd \"$SCRIPT_DIR/../frontend\" && npx vite build" ;;
    "IPC contract") cmd="bash \"$SCRIPT_DIR/check-ipc-contract.sh\"" ;;
  esac
  check_step "$num" "$name" "$cmd"
done

log_section
log_info "✓ $PASSED/$TOTAL checks passed"
[[ $FAILED -gt 0 ]] && log_error "$FAILED checks failed"
log_section
