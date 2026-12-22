#!/usr/bin/env python3
"""Latency-first task router for agy-turbo-desktop."""
import json
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RECIPES = ROOT / "recipes"

ROUTES = {
    "close-tab": ("layer_1_local_script", RECIPES / "chrome_close_tab.sh"),
    "excalidraw-paste": ("layer_1_local_script", RECIPES / "excalidraw_paste_fit.sh"),
    "open-app": ("layer_1_local_script", RECIPES / "app_switch.sh"),
    "reveal-file": ("layer_1_local_script", RECIPES / "finder_reveal.sh"),
}

def main():
    if len(sys.argv) < 2 or sys.argv[1] in ("-h", "--help"):
        print("Usage: route.py <recipe> [args...]")
        print("Recipes:", ", ".join(ROUTES))
        return
    recipe = sys.argv[1]
    args = sys.argv[2:]
    if recipe not in ROUTES:
        print(json.dumps({"layer": "layer_3_or_4", "fallback": ["open-computer-use", "deskDive"], "reason": "no direct recipe"}))
        return
    layer, script = ROUTES[recipe]
    t0 = time.perf_counter()
    res = subprocess.run([str(script), *args], capture_output=True, text=True)
    ms = round((time.perf_counter() - t0) * 1000, 1)
    print(json.dumps({
        "recipe": recipe,
        "layer": layer,
        "elapsed_ms": ms,
        "exit_code": res.returncode,
        "stdout": res.stdout.strip(),
        "stderr": res.stderr.strip(),
    }, indent=2))
    sys.exit(res.returncode)

if __name__ == "__main__":
    main()
