---
trigger: always_on
---
# Computer Automation Tool Priority (Maximum Speed & Accuracy)

- **1. Single-shot local scripts / APIs / CLIs first:** Batch multi-step native macOS actions (opening/closing apps, tabs, window management, keystrokes, clipboard injection) into a single `osascript` / shell command to eliminate per-step LLM round trips.
- **2. Web workflows:** Use Chrome CDP / Playwright / targeted DOM JS for deterministic web automation and bulk actions; **never** rely on blind OS `x, y` coordinate clicking for web apps (use external Google Chrome when requested, browser subagent only for interactive exploration).
- **3. Default for native macOS UI:** Use **`open-computer-use`** MCP (`list_apps`, `get_app_state`, `click`, `type_text`, `set_value`, `press_key`, `scroll`, `drag`, `perform_secondary_action`) for targeting OS accessibility trees when no direct CLI/script path exists.
- **4. Fallback for visual/canvas-heavy apps:** Use **`deskDive`** only when an app does not expose reliable accessibility elements (e.g. canvas, WebGL, custom UIs). Before any fallback coordinate click, query actual window bounds and Retina DPI scale instead of guessing pixels.
- **5. Closed-loop verification:** Verify state once at the end of a batched sequence (or after critical mutations) rather than polling after every trivial step.
- **6. Benchmarking & language standard:** Always separate `--dry-run` routing/parse timing from live OS execution when benchmarking; use **Rust** for core automation binaries when benchmarks confirm a speedup.
