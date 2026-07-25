#!/bin/bash
# scripts/verify.sh — 快捷质量检查 (delegates to check.sh)
set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
exec "$SCRIPT_DIR/check.sh"
