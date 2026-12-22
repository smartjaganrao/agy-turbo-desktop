# Benchmarks

Per Rule 6 in `rules/computer-automation-rules.md`, **pure routing/parse (`--dry-run`)** benchmarks are strictly separated from **live OS execution** benchmarks.

## 1. Pure Routing / Parse (No OS Side Effects, 20 runs each incl. process startup)

| Implementation | Total (20 runs) | Avg per call | Speedup vs. Python |
| :--- | :--- | :--- | :--- |
| **Python** `router/fast_intent.py "draw diagram"` (no-launch escalate) | 1,016.8 ms | **50.84 ms** | 1.0x |
| **Rust** `agy-turbo-core --dry-run intent "draw diagram"` | **82.4 ms** | **4.12 ms** | **12.3x faster** |
| **Rust** `agy-turbo-core --dry-run intent "open chrome"` | **80.0 ms** | **4.00 ms** | **12.7x faster** |
| **Rust MCP in-process** `turbo_intent` (`dry_run: true`) | — | **0.002 ms** | (no process spawn) |

## 2. Live OS Execution (Measured Individually)

| Command | Measured Time | Output / Notes |
| :--- | :--- | :--- |
| `agy-turbo-core open-app "Finder"` | **59.9 ms** | Launches/focuses Finder via Rust `open -a` |
| `agy-turbo-core open-app "ChatGPT"` | **83.5 ms** | Launches/focuses ChatGPT desktop app |
| `agy-turbo-core open-app "Calculator"` | **86.6 ms** | Launches/focuses Calculator app |
| `agy-turbo-core chrome-js "document.title"` | **171.2 ms** | Exact DOM eval on active Chrome tab |
| `agy-turbo-core mcp` (`turbo_media` `status`) | **187.2 ms** | Verified Spotify state over stdio JSON-RPC |
| `agy-turbo-core chrome-info` | **197.2 ms** | Title + URL + window bounds in 1 call |
| `agy-turbo-core window-bounds "Google Chrome"` | **201.9 ms** | Bounds + embedded Swift Retina scale (`2.0x`) |
| `agy-turbo-core media status` | **235.5 ms** | Verified Spotify player state & track |

## 3. Why `--dry-run` Separation Matters
Earlier runs of `agy-turbo-core intent "open chrome"` (without `--dry-run`) averaged **192.93 ms/call** because the command actually launched Chrome on every iteration. Adding `--dry-run` isolates pure routing (**4.00 ms/call** CLI, **0.002 ms** inside MCP).

## 4. Workflow Estimates vs. Pure Visual Click Loops

| Workflow | Pure Visual Loop (est.) | `agy-turbo-desktop` | LLM Calls Saved |
| :--- | :--- | :--- | :--- |
| Excalidraw tree diagram + center | ~15,000–30,000 ms (10+ clicks) | ~700 ms (paste + zoom-to-fit) | ~90% |
| Close Chrome tab by URL | ~5,000–10,000 ms | ~150 ms (AppleScript) | 100% |
| Open/switch desktop app | ~3,000–6,000 ms | **59.9–86.6 ms** (Rust) | 100% |
| Intent parse (zero-LLM fast path) | ~1,500–3,000 ms | **4.00 ms** CLI / **0.002 ms** MCP | 100% |
