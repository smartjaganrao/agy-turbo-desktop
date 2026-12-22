#!/usr/bin/env bash
# Paste an .excalidraw JSON file into Chrome Excalidraw and zoom to fit.
# Usage: ./excalidraw_paste_fit.sh path/to/diagram.excalidraw
FILE="${1:?Provide path to .excalidraw file}"
pbcopy < "$FILE"
osascript \
  -e 'tell application "Google Chrome" to activate' \
  -e 'delay 0.3' \
  -e 'tell application "System Events" to keystroke "v" using command down' \
  -e 'delay 0.2' \
  -e 'tell application "System Events" to key code 53' \
  -e 'delay 0.15' \
  -e 'tell application "System Events" to keystroke "!"'
