#!/bin/bash
# scripts/package.sh — 构建完整 zip 软件包（spec §11）
set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"
cd "$ROOT_DIR"

# 1. 版本（Cargo.toml 单一来源）
VERSION=$(cargo metadata --format-version 1 --no-deps 2>/dev/null | \
  grep -o '"version":"[^"]*"' | head -1 | cut -d'"' -f4)
echo "📦 Packaging imgcore v$VERSION"
mkdir -p release

# 2. 构建 release（前端资源嵌入二进制）
cargo build --release -p imgcore-tui --features tauri-backend

# 3. 组装目录
ARCHIVE_DIR="release/imgcore-$VERSION-linux-x64"
rm -rf "$ARCHIVE_DIR"
mkdir -p "$ARCHIVE_DIR/icons"
cp target/release/imgcore-tui "$ARCHIVE_DIR/imgcore"
cp README.md LICENSE "$ARCHIVE_DIR/" 2>/dev/null || echo "⚠️ README/LICENSE 缺失（跳过）"
cp crates/imgcore-tui/icons/icon.png "$ARCHIVE_DIR/icons/" 2>/dev/null || echo "⚠️ icon 缺失（跳过）"

# 4. 打包
ZIP_PATH="release/imgcore-$VERSION-linux-x64.zip"
rm -f "$ZIP_PATH"
(cd release && zip -r -9 "imgcore-$VERSION-linux-x64.zip" "imgcore-$VERSION-linux-x64" > /dev/null)

# 5. 完整性校验
unzip -t "$ZIP_PATH" > /dev/null
file "$ARCHIVE_DIR/imgcore" | grep -q "ELF" || { echo "❌ 二进制非 ELF"; exit 1; }
test -x "$ARCHIVE_DIR/imgcore" || { echo "❌ 二进制不可执行"; exit 1; }

# 6. 摘要
SHA=$(sha256sum "$ZIP_PATH" | cut -d' ' -f1)
echo "✅ $ZIP_PATH"
echo "   size: $(du -h "$ZIP_PATH" | cut -f1)"
echo "   sha256: $SHA"
