#!/bin/bash
# scripts/release.sh — 发布打包
set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/utils/log.sh"

# 版本 bump 类型
BUMP_TYPE="${1:-patch}"  # patch | minor | major | interactive

log_section
log_info "📦 imgcore release"
log_section

# 检查 git 状态
if [[ -n "$(git status --porcelain)" ]]; then
  log_error "Working directory is not clean. Commit or stash first."
  exit 1
fi

# 获取当前版本
CURRENT_VERSION=$(cargo metadata --format-version 1 --no-deps 2>/dev/null | \
  grep -o '"version":"[^"]*"' | head -1 | cut -d'"' -f4)
log_info "Current version: $CURRENT_VERSION"

# 计算新版本
if [[ "$BUMP_TYPE" == "interactive" ]]; then
  read -p "New version (current: $CURRENT_VERSION): " NEW_VERSION
else
  IFS='.' read -r MAJOR MINOR PATCH <<< "$CURRENT_VERSION"
  case "$BUMP_TYPE" in
    major) MAJOR=$((MAJOR+1)); MINOR=0; PATCH=0 ;;
    minor) MINOR=$((MINOR+1)); PATCH=0 ;;
    patch) PATCH=$((PATCH+1)) ;;
  esac
  NEW_VERSION="$MAJOR.$MINOR.$PATCH"
fi

log_step "Version bump: $CURRENT_VERSION → $NEW_VERSION"

# 更新版本号
sed -i "s/^version = \"$CURRENT_VERSION\"/version = \"$NEW_VERSION\"/" "$SCRIPT_DIR/../Cargo.toml"
sed -i "s/\"version\": \"$CURRENT_VERSION\"/\"version\": \"$NEW_VERSION\"/" "$SCRIPT_DIR/../frontend/package.json"

# 运行全量 check
log_step "Running full quality check"
"$SCRIPT_DIR/check.sh"

# 构建（先前端后后端：frontendDist 缺失时 tauri-backend 编译期失败；
# feature 属于 imgcore-tui 成员包，根包无 tauri-backend feature）
log_step "Building frontend"
cd "$SCRIPT_DIR/../frontend" && npm run build
cd "$SCRIPT_DIR/.."

log_step "Building release"
cargo build --release -p imgcore-tui --features tauri-backend

# Tauri bundle（如果可用；tauri.conf.json 位于 crates/imgcore-tui/，
# CLI 需在该目录（或其 src-tauri/）下执行，产物在 workspace 根 target/）
if command -v cargo-tauri &> /dev/null; then
  log_step "Building Tauri bundle"
  (cd crates/imgcore-tui && cargo tauri build --features tauri-backend)
fi

# 生成 CHANGELOG 片段
log_step "Generating changelog"
LAST_TAG=$(git tag --sort=-creatordate | head -1)
if [[ -n "$LAST_TAG" ]]; then
  git log "$LAST_TAG"..HEAD --oneline --no-decorate > /tmp/changelog-tmp.md
else
  git log --oneline --no-decorate -20 > /tmp/changelog-tmp.md
fi
log_info "Changelog preview:"
cat /tmp/changelog-tmp.md

# 创建 tag
git add Cargo.toml frontend/package.json
git commit -m "chore: bump version to $NEW_VERSION"
git tag "v$NEW_VERSION"

log_section
log_ok "Release v$NEW_VERSION ready!"
log_info "Tag: v$NEW_VERSION"
if [[ -d "target/release/bundle" ]]; then
  log_info "Artifacts:"
  find "target/release/bundle" -type f 2>/dev/null | while read -r f; do
    log_info "  📎 $f"
  done
fi
log_info "Run 'git push --tags' to publish."
log_section
