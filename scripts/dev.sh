#!/bin/bash
# scripts/dev.sh — 开发模式一键启动
#
# 说明（custom-protocol 打包后的回归修复）：release 构建起前端资源内嵌进二进制
# （frontendDist → 编译期内嵌），`cargo run` 加载的是构建时快照的 dist——直接
# cargo run 会跑陈旧前端。本脚本在后端启动前先 `npm run build` 刷新内嵌资源；
# 该模式无热重载：前端改动后需重启本脚本（或手动 npm run build + 重启后端）。
# tauri CLI（tauri dev，devUrl 热重载）未安装时此为本仓库唯一可行的 dev 模式。
set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/utils/log.sh"

log_section
log_info "🚀 imgcore dev mode"
log_section

# 仅前端模式（vite dev server；不涉及后端/内嵌资源）
if [[ "$1" == "--frontend-only" ]]; then
  log_step "Starting frontend only"
  cd "$SCRIPT_DIR/../frontend"
  npx vite dev
  exit 0
fi

# 后端：先构建前端，保证内嵌 dist 新鲜（无热重载，见文件头说明）
log_step "Building frontend (embedded dist for custom-protocol; no hot reload)"
(cd "$SCRIPT_DIR/../frontend" && npm run build)

# 后端监控：有 cargo-watch 则监听 Rust 改动自动重启，否则直接前台运行
log_step "Building & watching backend"
if command -v cargo-watch >/dev/null 2>&1; then
  cargo watch -x "run -p imgcore-tui --features tauri-backend" &
else
  log_info "cargo-watch 未安装——Rust 改动需手动重启后端（cargo install cargo-watch 可启用自动重启）"
  cargo run -p imgcore-tui --features tauri-backend &
fi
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
