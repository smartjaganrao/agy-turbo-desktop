#!/usr/bin/env bash
# Open or bring a macOS app to front in one shot.
APP="${1:?Provide app name}"
open -a "$APP"
