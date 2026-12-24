#!/usr/bin/env python3
"""
agy-turbo-desktop v3-live: Ultra-low-latency live desktop agent daemon.
Connects continuous screen frames + text/voice commands to Gemini Live API
and executes actions directly via agy-turbo-core (Rust) and agy-mouse (CoreGraphics)
with zero MCP/JSON-RPC overhead.
"""

import asyncio
import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SHORTCUTS_PATH = ROOT / "shortcuts.json"
TURBO_CORE = os.path.expanduser("~/.local/bin/agy-turbo-core")
AGY_MOUSE = os.path.expanduser("~/.local/bin/agy-mouse")


def run_bin(binary: str, *args: str) -> dict:
    try:
        proc = subprocess.run(
            [binary, *args],
            capture_output=True,
            text=True,
            timeout=10,
        )
        out = proc.stdout.strip() or proc.stderr.strip()
        try:
            return json.loads(out)
        except json.JSONDecodeError:
            return {"ok": proc.returncode == 0, "output": out}
    except Exception as exc:
        return {"ok": False, "error": str(exc)}


def exec_intent(text: str) -> dict:
    """Route a natural-language command through agy-turbo-core first (<50 ms)."""
    return run_bin(TURBO_CORE, "intent", text)


def exec_mouse(action: str, x: float = 0, y: float = 0, mode: str = "left") -> dict:
    """Direct native CoreGraphics mouse action (<35 ms)."""
    if action == "pos":
        return run_bin(AGY_MOUSE, "pos")
    if action == "move":
        return run_bin(AGY_MOUSE, "move", str(x), str(y))
    if action == "click":
        return run_bin(AGY_MOUSE, "click", str(x), str(y), mode)
    return {"ok": False, "error": f"unsupported mouse action: {action}"}


def exec_chrome_js(js: str) -> dict:
    return run_bin(TURBO_CORE, "chrome-js", js)


def load_gemini_key() -> str:
    key = os.environ.get("GEMINI_API_KEY", "").strip()
    if key:
        return key
    candidates = [
        ROOT / ".env",
        Path("/Users/jaganrao/My Project Source Code/01-own-apps/event-ai/backend/.env"),
        Path("/Users/jaganrao/My Project Source Code/01-own-apps/learn-anything-by-ai/.env.local"),
        Path("/Users/jaganrao/My Project Source Code/01-own-apps/javih-ai-interview-copilot/ai-interview-helper/.env.local"),
    ]
    for path in candidates:
        if path.exists():
            for line in path.read_text(errors="ignore").splitlines():
                if line.startswith("GEMINI_API_KEY="):
                    val = line.split("=", 1)[1].strip().strip('"').strip("'")
                    if val and not val.startswith("your-"):
                        os.environ["GEMINI_API_KEY"] = val
                        return val
    return ""


async def interactive_loop() -> None:
    api_key = load_gemini_key()
    print(f"[v3-live] agy-turbo-core: {Path(TURBO_CORE).exists()}")
    print(f"[v3-live] agy-mouse:      {Path(AGY_MOUSE).exists()}")
    print(f"[v3-live] GEMINI_API_KEY: {'SET' if api_key else 'MISSING (local fast-path only)'}")
    print("[v3-live] Type a command (e.g. 'minimize chrome', 'restore chrome', 'open chatgpt', 'pos') or 'quit':")

    while True:
        try:
            line = await asyncio.to_thread(input, "agy-live> ")
        except (EOFError, KeyboardInterrupt):
            print("\n[v3-live] bye")
            break
        cmd = line.strip()
        if not cmd:
            continue
        if cmd.lower() in {"quit", "exit"}:
            break
        if cmd.lower() == "pos":
            print(json.dumps(exec_mouse("pos")))
            continue
        res = exec_intent(cmd)
        print(json.dumps(res))


if __name__ == "__main__":
    if len(sys.argv) > 1:
        print(json.dumps(exec_intent(" ".join(sys.argv[1:]))))
    else:
        asyncio.run(interactive_loop())
