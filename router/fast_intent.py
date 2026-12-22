#!/usr/bin/env python3
"""Zero-LLM local fast-path intent engine for agy-turbo-desktop.

Matches common natural-language commands locally in <5 ms and dispatches
them straight to Layer 1 scripts. Unknown or complex commands return
fallback metadata so the caller can escalate to an LLM, open-computer-use,
or deskDive.
"""
import json
import re
import subprocess
import sys
import time
from pathlib import Path

ROUTER = Path(__file__).resolve().parent / "route.py"

PATTERNS = [
    (re.compile(r"^(?:open|launch|focus|switch to)\s+(?:the\s+)?(.+?)(?:\s+app)?$", re.I), "open-app"),
    (re.compile(r"^close\s+(?:the\s+)?(.+?)\s+tab$", re.I), "close-tab"),
    (re.compile(r"^(?:reveal|show)\s+(.+?)\s+in\s+finder$", re.I), "reveal-file"),
]

ALIASES = {
    "browser": "Google Chrome",
    "chrome": "Google Chrome",
    "chatgpt": "ChatGPT",
    "finder": "Finder",
}

def dispatch(text: str):
    t0 = time.perf_counter()
    cleaned = text.strip().rstrip(".!?")
    for regex, recipe in PATTERNS:
        m = regex.match(cleaned)
        if m:
            arg = m.group(1).strip()
            arg = ALIASES.get(arg.lower(), arg)
            res = subprocess.run([sys.executable, str(ROUTER), recipe, arg], capture_output=True, text=True)
            total_ms = round((time.perf_counter() - t0) * 1000, 1)
            payload = json.loads(res.stdout) if res.stdout.strip().startswith("{") else {"raw": res.stdout.strip()}
            payload["intent"] = cleaned
            payload["total_ms"] = total_ms
            payload["llm_calls"] = 0
            return res.returncode, payload
    return 0, {
        "intent": cleaned,
        "layer": "escalate",
        "llm_calls": 1,
        "fallback": ["plan_once_llm", "open-computer-use", "deskDive"],
        "parse_ms": round((time.perf_counter() - t0) * 1000, 3),
    }

def main():
    if len(sys.argv) < 2:
        print("Usage: fast_intent.py \"open chrome\"")
        sys.exit(1)
    code, result = dispatch(" ".join(sys.argv[1:]))
    print(json.dumps(result, indent=2))
    sys.exit(code)

if __name__ == "__main__":
    main()
