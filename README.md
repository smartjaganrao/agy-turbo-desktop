# agy-turbo-desktop

**Latency-first hybrid desktop automation toolkit for macOS & Antigravity.**

Most computer-use agents default to slow `screenshot → LLM → click` loops for every step. `agy-turbo-desktop` routes every task to the **fastest deterministic layer first** via a zero-dependency Rust core (`agy-turbo-core`), a Swift Retina DPI calibration helper (`agy-screen-info`), and a built-in stdio MCP server.

See [docs/ARCHITECTURE_V2.md](docs/ARCHITECTURE_V2.md) for the full v2 redesign.

## Architecture (4-Layer Router)

| Layer | Approach | Typical Latency | Best For |
| :--- | :--- | :--- | :--- |
| **1** | **Native Rust CLI / AppleScript / JSON injection** | ~0.002–235 ms | App open/close, Spotify media verify, tab closing, Finder reveal, Excalidraw paste+fit |
| **2** | **Browser DOM (`chrome-info`, `chrome-js`) / CDP / Playwright** | ~170–200 ms | Exact DOM targeting, tab state, bulk actions (no blind `x, y` clicks) |
| **3** | **DPI/Bounds Calibration (`agy-screen-info`) + Accessibility (`open-computer-use`)** | ~200 ms–1.5 s | Native macOS controls and calibrated window coordinates |
| **4** | **Visual / Canvas Fallback (`deskDive` MCP)** | Seconds/step | Canvas, WebGL, or custom UIs without DOM/AX trees |

All layers use **single end-of-batch / post-mutation verification** rather than polling after every trivial step.

## Quick Install

```bash
git clone https://github.com/smartjaganrao/agy-turbo-desktop.git
cd agy-turbo-desktop
./install.sh
```

What `./install.sh` does:
1. Marks `router/route.py` and `recipes/*.sh` executable and links `~/.local/bin/agy-turbo`.
2. If `cargo` is installed, builds `core/target/release/agy-turbo-core` (zero external crates) and links `~/.local/bin/agy-turbo-core`.
3. If `swiftc` is installed, compiles `core/native/screen_info.swift` and links `~/.local/bin/agy-screen-info`.
4. Installs `rules/computer-automation-rules.md` into `~/.gemini/config/rules/` (skips overwrite if already identical; backs up if different).

## Usage

```bash
# Dry-run intent routing (zero side effects, zero LLM calls)
agy-turbo-core --dry-run intent "open chrome"
agy-turbo-core --dry-run intent "pause music"

# App lifecycle
agy-turbo-core open-app "chrome"
agy-turbo-core close-app "chatgpt"
agy-turbo-core reveal-file ~/Downloads

# Spotify playback with closed-loop state verification
agy-turbo-core media status
agy-turbo-core media play
agy-turbo-core media pause

# Chrome deterministic inspection & DOM JS (no blind screen clicks)
agy-turbo-core chrome-info
agy-turbo-core chrome-js "document.title"
agy-turbo-core close-tab "chatgpt.com"

# Retina DPI + window bounds calibration before any visual fallback click
agy-turbo-core window-bounds "Google Chrome"
agy-screen-info 0.5 0.5 0 34 1470 922

# Execute multiple commands in one process
printf 'intent open chrome\nintent pause music\n' | agy-turbo-core --dry-run batch

# Run as a zero-dependency stdio MCP server
agy-turbo-core mcp
```

### MCP Client Config Snippet

```json
{
  "mcpServers": {
    "agy-turbo-core": {
      "command": "/Users/<you>/.local/bin/agy-turbo-core",
      "args": ["mcp"]
    }
  }
}
```

Exposed MCP tools: `turbo_intent`, `turbo_open_app`, `turbo_close_app`, `turbo_close_tab`, `turbo_media`, `turbo_chrome_info`, `turbo_chrome_js`, `turbo_window_bounds`, `turbo_reveal_file`, `turbo_batch`.

## Included Files

- [`core/src/main.rs`](core/src/main.rs) — zero-dependency Rust CLI, batch runner, intent router, stdio MCP server, and unit tests
- [`core/native/screen_info.swift`](core/native/screen_info.swift) — standalone Swift Retina DPI & normalized-to-screen converter
- [`docs/ARCHITECTURE_V2.md`](docs/ARCHITECTURE_V2.md) — v2 R&D architecture redesign
- [`router/route.py`](router/route.py) / [`router/fast_intent.py`](router/fast_intent.py) — Python reference router
- [`router/policy.json`](router/policy.json) — machine-readable 4-layer routing policy
- [`recipes/`](recipes/) — one-shot macOS & browser shell recipes
- [`rules/computer-automation-rules.md`](rules/computer-automation-rules.md) — drop-in Antigravity always-on rule
- [`verify/README.md`](verify/README.md) — verification guidelines
- [`benchmarks/README.md`](benchmarks/README.md) — separated dry-run vs. live benchmark results

## Requirements

- macOS (AppleScript / `open` / `pbcopy`)
- Rust (`cargo` / `rustc`) for `agy-turbo-core` (zero crates)
- Swift (`swiftc`, macOS Command Line Tools) for `agy-screen-info`
- Python 3.8+ (for legacy `router/*.py`)
- Optional MCP servers for Layers 3 & 4: `open-computer-use` and `deskDive`

## License

MIT
