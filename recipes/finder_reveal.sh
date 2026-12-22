#!/usr/bin/env bash
# Reveal a file or folder in Finder.
TARGET="${1:?Provide file or folder path}"
open -R "$TARGET"
