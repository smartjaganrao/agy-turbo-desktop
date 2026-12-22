# agy-turbo-desktop

Latency-first hybrid desktop automation toolkit for macOS & Antigravity.

Instead of slow `screenshot -> LLM -> click` loops for every step, `agy-turbo-desktop` routes each task to the fastest deterministic layer:

1. **Single-shot local scripts / APIs / CLIs** (`osascript`, shell, JSON injection)
2. **Browser DOM / CDP** (Chrome CDP / Playwright)
3. **OS Accessibility Trees** (`open-computer-use` MCP)
4. **Visual / Canvas Fallback** (`deskDive` MCP)
5. **Single end-of-batch verification**

## Layout

- `router/` — layer selection policy and dispatch rules
- `recipes/` — reusable one-shot macOS & browser workflows
- `verify/` — end-of-batch state verification helpers
- `rules/` — drop-in Antigravity always-on rule
