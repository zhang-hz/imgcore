#!/bin/bash
# scripts/dev.sh — 开发模式一键启动
set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/utils/log.sh"

log_section
log_info "🚀 imgcore dev mode"
log_section

# 仅前端模式
if [[ "$1" == "--frontend-only" ]]; then
  log_step "Starting frontend only"
  cd "$SCRIPT_DIR/../frontend"
  npx vite dev
  exit 0
fi

# 后端监控
log_step "Building & watching backend"
cargo watch -x "run -p imgcore-tui --features tauri-backend" &
BE_PID=$!

# 前端 dev server
log_step "Starting frontend dev server"
cd "$SCRIPT_DIR/../frontend"
npx vite dev &
FE_PID=$!

log_section
log_info "BE PID: $BE_PID | FE PID: $FE_PID"
log_info "Press Ctrl+C to stop all"
log_section

trap "kill $BE_PID $FE_PID 2>/dev/null; exit 0" SIGINT SIGTERM
wait
