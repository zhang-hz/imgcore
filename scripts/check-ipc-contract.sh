#!/bin/bash
# scripts/check-ipc-contract.sh — 校验前端 invoke 命令名与后端 Tauri 注册命令的一致性
#
# 背景（Task 11 E2E 发现）：前端曾用点分命令名（'system.ping'），而 Tauri 按
# Rust 函数名原样注册（snake_case：system_ping），导致全部后端调用 command-not-found。
# 本脚本将两端命令名集合做严格相等比对，防止再次漂移。
#
# 提取范围：
#   - 前端：frontend/src 下所有 .ts/.tsx（排除 __tests__ 中的假命令），
#     匹配 invoke(...)/invoke<T>(...)/api.invoke<T>(...) 的字符串字面量。
#   - 后端：crates/imgcore-tui/src/main.rs 的 generate_handler![...] 列表。
#
# 白名单（有意的、有据可查的前端专用命令）：
#   log_event — 前端生产日志通道（utils/logger.ts），后端无对应 command；
#   后端日志改经 app_event（log_entry）桥推送。若后端未来注册 log_event，须从白名单移除。
#
# 退出码：0 = 一致；1 = 不一致（或解析失败）。
set -u

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FRONTEND_SRC="$ROOT_DIR/frontend/src"
MAIN_RS="$ROOT_DIR/crates/imgcore-tui/src/main.rs"
ALLOWLIST_FRONTEND_ONLY="log_event"

fail=0
warn() { echo "WARN: $*"; }
err() { echo "ERROR: $*"; fail=1; }

# ---------- 前端命令集合 ----------
# 匹配 invoke、invoke<T>、api.invoke<T> 后紧跟的 'command' 字符串字面量
FRONTEND_CMDS=$(
  find "$FRONTEND_SRC" -type f \( -name '*.ts' -o -name '*.tsx' \) ! -path '*/__tests__/*' \
    -exec grep -hoE "invoke[^(]*\([[:space:]]*'[a-z_]+'" {} + \
  | sed "s/.*'\([a-z_]*\)'/\1/" \
  | sort -u
)

# ---------- 后端命令集合 ----------
# 从 generate_handler![...] 块提取 module::fn 并取函数名
BACKEND_CMDS=$(
  sed -n '/invoke_handler(tauri::generate_handler!/,/])/p' "$MAIN_RS" \
  | grep -oE "commands::[a-z_]+::[a-z_]+" \
  | sed 's/.*:://' \
  | sort -u
)

if [ -z "$BACKEND_CMDS" ]; then
  err "无法从 $MAIN_RS 提取 generate_handler 命令列表（解析失败？）"
fi

# ---------- 后端命令合法性（snake_case + 唯一） ----------
BACKEND_RAW=$(
  sed -n '/invoke_handler(tauri::generate_handler!/,/])/p' "$MAIN_RS" \
  | grep -oE "commands::[a-z_]+::[a-z_]+" \
  | sed 's/.*:://'
)
for c in $BACKEND_RAW; do
  if ! echo "$c" | grep -qE '^[a-z][a-z0-9_]*$'; then
    err "后端命令名非 snake_case: '$c'（前端必须按此名字精确匹配）"
  fi
done
DUP=$(echo "$BACKEND_RAW" | sort | uniq -d)
[ -n "$DUP" ] && err "后端注册了重复命令名: $(echo "$DUP" | tr '\n' ' ')"

# ---------- 集合比对 ----------
FRONTEND_COUNT=$(echo "$FRONTEND_CMDS" | grep -c .)
BACKEND_COUNT=$(echo "$BACKEND_CMDS" | grep -c .)

FRONTEND_ONLY=$(comm -23 <(echo "$FRONTEND_CMDS") <(echo "$BACKEND_CMDS"))
BACKEND_ONLY=$(comm -13 <(echo "$FRONTEND_CMDS") <(echo "$BACKEND_CMDS"))

ALLOWED=$(for a in $ALLOWLIST_FRONTEND_ONLY; do echo "$a"; done)
UNALLOWED_FRONTEND_ONLY=$(comm -23 <(echo "$FRONTEND_ONLY") <(echo "$ALLOWED"))

# 白名单有效性：条目必须仍被前端调用
for a in $ALLOWED; do
  if ! echo "$FRONTEND_CMDS" | grep -qx "$a"; then
    err "白名单条目 '$a' 已无前端调用，应从 ALLOWLIST_FRONTEND_ONLY 移除"
  fi
  if echo "$BACKEND_CMDS" | grep -qx "$a"; then
    err "白名单条目 '$a' 已由后端注册，应从 ALLOWLIST_FRONTEND_ONLY 移除"
  fi
done

# ---------- 输出 ----------
echo "IPC 命令契约检查:"
echo "  前端命令数: $FRONTEND_COUNT"
echo "  后端命令数: $BACKEND_COUNT"
[ -n "$ALLOWED" ] && echo "  白名单(前端专用): $(echo "$ALLOWED" | tr '\n' ' ' | sed 's/ $//')"

if [ -n "$FRONTEND_ONLY" ]; then
  warn "前端调用但后端未注册:"
  for c in $FRONTEND_ONLY; do
    if echo "$ALLOWED" | grep -qx "$c"; then
      echo "    [allowlisted] $c"
    else
      err "    $c"
    fi
  done
fi
if [ -n "$BACKEND_ONLY" ]; then
  err "后端注册但前端未调用:"
  for c in $BACKEND_ONLY; do
    err "    $c"
  done
fi

if [ "$fail" -eq 0 ]; then
  echo "OK: 前端 invoke 命令与后端注册命令集合一致 ($FRONTEND_COUNT = $BACKEND_COUNT)"
  exit 0
fi
echo "FAIL: IPC 命令契约不一致"
exit 1
