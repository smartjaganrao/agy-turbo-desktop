---
trigger: always_on
---
# Computer Automation Tool Priority (Maximum Speed & Accuracy)

- **1. Single-shot local scripts / APIs / CLIs first:** Batch multi-step native macOS actions (opening/closing apps, tabs, window management, keystrokes, clipboard injection) into a single `osascript` / shell command to eliminate per-step LLM round trips.
- **2. Web workflows:** Use Chrome CDP / Playwright scripts for deterministic DOM automation and bulk actions; use the browser subagent only for interactive exploration.
- **3. Default for native macOS UI:** Use **`open-computer-use`** MCP (`list_apps`, `get_app_state`, `click`, `type_text`, `set_value`, `press_key`, `scroll`, `drag`, `perform_secondary_action`) for targeting OS accessibility trees when no direct CLI/script path exists.
- **4. Fallback for visual/canvas-heavy apps:** Use **`deskDive`** only when an app does not expose reliable accessibility elements (e.g. canvas, WebGL, custom UIs).
- **5. Closed-loop verification:** Verify state once at the end of a batched sequence (or after critical mutations) rather than polling after every trivial step.
