#!/usr/bin/env bash
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="${HOME}/.local/bin"
RULES_DIR="${HOME}/.gemini/config/rules"

echo "Installing agy-turbo-desktop from: $REPO_DIR"

chmod +x "$REPO_DIR/router/route.py" "$REPO_DIR/recipes/"*.sh

mkdir -p "$BIN_DIR"
ln -sf "$REPO_DIR/router/route.py" "$BIN_DIR/agy-turbo"
echo "Linked Python CLI: $BIN_DIR/agy-turbo"

if command -v cargo >/dev/null 2>&1; then
  (cd "$REPO_DIR/core" && cargo build --release)
  ln -sf "$REPO_DIR/core/target/release/agy-turbo-core" "$BIN_DIR/agy-turbo-core"
  echo "Built & linked Rust binary: $BIN_DIR/agy-turbo-core"
else
  echo "Note: cargo not found; skipping native Rust binary build."
fi

if command -v swiftc >/dev/null 2>&1 && [[ -f "$REPO_DIR/core/native/screen_info.swift" ]]; then
  mkdir -p "$REPO_DIR/core/target/release"
  swiftc -O "$REPO_DIR/core/native/screen_info.swift" -o "$REPO_DIR/core/target/release/agy-screen-info"
  ln -sf "$REPO_DIR/core/target/release/agy-screen-info" "$BIN_DIR/agy-screen-info"
  echo "Built & linked Swift DPI helper: $BIN_DIR/agy-screen-info"
fi

if [[ -d "${HOME}/.gemini/config" ]]; then
  mkdir -p "$RULES_DIR"
  TARGET_RULE="$RULES_DIR/computer-automation-rules.md"
  if [[ -f "$TARGET_RULE" ]] && cmp -s "$REPO_DIR/rules/computer-automation-rules.md" "$TARGET_RULE"; then
    echo "Antigravity rule already up to date: $TARGET_RULE"
  else
    if [[ -f "$TARGET_RULE" ]]; then
      cp "$TARGET_RULE" "$TARGET_RULE.bak"
      echo "Backed up existing rule to computer-automation-rules.md.bak"
    fi
    cp "$REPO_DIR/rules/computer-automation-rules.md" "$TARGET_RULE"
    echo "Installed Antigravity rule: $TARGET_RULE"
  fi
fi

echo ""
echo "Done! Test it with:"
echo "  $BIN_DIR/agy-turbo-core --dry-run intent \"open chrome\""
echo "  $BIN_DIR/agy-screen-info"
if [[ ":$PATH:" != *":$BIN_DIR:"* ]]; then
  echo "Note: Add $BIN_DIR to your PATH (e.g. export PATH=\"\$HOME/.local/bin:\$PATH\")."
fi
