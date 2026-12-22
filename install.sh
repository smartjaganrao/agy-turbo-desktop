#!/usr/bin/env bash
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="${HOME}/.local/bin"
RULES_DIR="${HOME}/.gemini/config/rules"

echo "Installing agy-turbo-desktop from: $REPO_DIR"

chmod +x "$REPO_DIR/router/route.py" "$REPO_DIR/recipes/"*.sh

mkdir -p "$BIN_DIR"
ln -sf "$REPO_DIR/router/route.py" "$BIN_DIR/agy-turbo"
echo "Linked CLI: $BIN_DIR/agy-turbo"

if [[ -d "${HOME}/.gemini/config" ]]; then
  mkdir -p "$RULES_DIR"
  if [[ -f "$RULES_DIR/computer-automation-rules.md" ]]; then
    cp "$RULES_DIR/computer-automation-rules.md" "$RULES_DIR/computer-automation-rules.md.bak"
    echo "Backed up existing rule to computer-automation-rules.md.bak"
  fi
  cp "$REPO_DIR/rules/computer-automation-rules.md" "$RULES_DIR/computer-automation-rules.md"
  echo "Installed Antigravity rule: $RULES_DIR/computer-automation-rules.md"
fi

echo ""
echo "Done! Test it with:"
echo "  $BIN_DIR/agy-turbo --help"
if [[ ":$PATH:" != *":$BIN_DIR:"* ]]; then
  echo "Note: Add $BIN_DIR to your PATH (e.g. export PATH=\"\$HOME/.local/bin:\$PATH\")."
fi
