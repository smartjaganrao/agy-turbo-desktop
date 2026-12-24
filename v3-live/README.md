# `agy-turbo-desktop` — `v3-live`

Ultra-low-latency open-source live desktop agent layer built directly on top of **`agy-turbo-core`**.

## Two Ways to Connect
1. **Direct Native Path (Maximum Speed, `<50 ms`):** `agy-live` calls `agy-turbo-core` directly via Unix domain socket / in-process CLI with zero MCP JSON-RPC overhead.
2. **Universal MCP Adapter (Any Client):** Expose the exact same actions via `agy-turbo-core mcp` for Claude, OpenAI, Antigravity, or any MCP-compatible client.

## Architecture
- **Capture:** macOS `ScreenCaptureKit` → rolling in-memory frame buffer (2–5 FPS, zero disk writes).
- **Fast Router:** Checks `shortcuts.json` first so known commands (`open`, `minimize`, `restore`, `pause`, `search`) execute locally in `<50 ms`.
- **Duplex Brain:** Streams voice + frames + async tool calls over a single **Gemini Live API** WebSocket (auto-reconnecting before the 10-min limit).
- **4-Layer Executor:** Native Rust/AppleScript → Chrome DOM/JS → macOS `AXUIElement` → `deskDive` visual fallback.

## Files
- `shortcuts.json` — Local learned shortcut & selector cache (grows automatically as verified commands succeed).
