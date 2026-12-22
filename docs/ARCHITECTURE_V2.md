# agy-turbo-desktop — Architecture v2 (R&D Redesign)

## 1. Root Causes Identified in Live Testing
Testing against live Chrome web apps (`excalidraw.com`, `playtictactoe.org`) exposed four fundamental failure modes of naive computer-use wrappers:

| Failure Mode | What Happened | Root Cause |
| :--- | :--- | :--- |
| **Coordinate Drift** | Clicking `(735, 450)` hit top-left; `(1000, 700)` hit a link outside the board | Blind `x, y` clicks assume 1:1 mapping between screenshot pixels, logical points, and Chrome window bounds (breaks on Retina 2x / window offsets). |
| **Wrong Execution Layer** | Used OS coordinate clicks for a web app inside Chrome | Web apps have exact DOM/CDP APIs; using OS mouse events throws away structure and determinism. |
| **LLM-in-the-Loop Latency** | Simple multi-step tasks took 20–60+ seconds | Every click + screenshot verification triggered a full cloud LLM round-trip instead of running locally. |
| **No Local Closed-Loop** | Caller had to manually re-read screenshots and guess retries | Router lacked an embedded observe → verify → retry state machine in Rust. |

---

## 2. Redesigned Core Architecture (v2)

```mermaid
flowchart TD
    U["User / Agent Intent"] --> R["agy-turbo-core (Rust Daemon)"]
    R --> P["Fast Intent Matcher (< 50 us, zero LLM)"]
    P -->|Known Recipe| L1["Layer 1: Native OS / AppleScript / CLI"]
    P -->|Web App| L2["Layer 2: Chrome CDP Direct Engine (WS :9222/9223)"]
    P -->|Native macOS UI| L3["Layer 3: Compiled Swift AXUIElement Helper"]
    P -->|Canvas / Unknown| L4["Layer 4: Vision + Calibrated DPI Clicker"]

    L1 --> V["Local Verifier (DOM / AX / Bounds Check)"]
    L2 --> V
    L3 --> V
    L4 --> V

    V -->|OK| D["Done (JSON Result + Latency ms)"]
    V -->|Mismatch| E["Escalate One Layer / LLM Re-plan ONCE"]
```

### Key Architectural Shifts
1. **Persistent Rust Daemon (`agy-turbo-core serve`) instead of one-shot CLI spawning**
   - Keeps a persistent **Chrome CDP WebSocket**, cached **AXUIElement** handles, and a local **Unix socket / stdio MCP server**.
   - Cuts per-action overhead from `5–60 ms` process spawn down to **`< 1 ms`**.
2. **Layer 2 (CDP) Replaces OS Clicking for All Browsers**
   - Exact CSS/DOM selector targeting (`DOM.querySelector` → `DOM.getBoxModel` → `Input.dispatchMouseEvent` with `isTrusted`-compatible CDP mouse events).
   - Zero coordinate guessing, zero Retina scaling bugs, works even when Chrome is unfocused.
3. **DPI & Window-Bounds Calibration Layer (macOS)**
   - Before any fallback coordinate click, query actual `window.bounds` + `backingScaleFactor` in a single Swift helper call.
   - Convert normalized screenshot coords `(u, v) ∈ [0, 1]` directly to verified screen points `(x, y)` before firing `CGEventPost`.
4. **Plan Once, Execute Locally (Closed-Loop State Machine)**
   - For multi-step workflows (games, forms, bulk browser tasks), the LLM outputs a **declarative plan or state-transition rule once**.
   - The Rust engine executes the entire loop (observe → act → verify) locally at millisecond speed, escalating to the LLM **only** on an unexpected state or hard failure.
5. **Single MCP Interface**
   - Expose `agy-turbo-core` directly as an MCP server (`turbo_open_app`, `turbo_cdp_eval`, `turbo_cdp_click`, `turbo_ax_click`, `turbo_verify`) so Antigravity, ChatGPT Desktop, Claude Desktop, and Cursor all share the exact same fast local engine.

---

## 3. Target Latency & Reliability Matrix

| Action | v1 (Current) | v2 (Redesigned) | Primary Mechanism |
| :--- | :--- | :--- | :--- |
| Intent routing | `5.0 ms` (CLI) | **`< 0.1 ms`** | Persistent Rust daemon |
| Open native app | `59 ms` | **`< 20 ms`** | Cached NSWorkspace launch |
| Click web element | `2–15 s` (blind + retry) | **`3–15 ms` (99.9%)** | Chrome CDP WebSocket |
| Click native UI button | `1–5 s` (MCP round-trip) | **`5–15 ms`** | Compiled Swift `AXUIElement` |
| Multi-step game/workflow | `30–90 s` | **`< 500 ms`** | Local Rust state machine |

---

## 4. Implementation Roadmap
- **Phase 1 — DPI-Safe Calibration:** Add a tiny compiled Swift helper (`core/native/mac_ax.swift`) exposing exact screen scale, window bounds, `CGEventPost`, and targeted `AXUIElement` actions.
- **Phase 2 — Built-in Chrome CDP Client in Rust:** Connect directly to Chrome remote debugging (`127.0.0.1:9222/9223`) for deterministic DOM queries, clicks, and instant state verification.
- **Phase 3 — Local State-Machine Loop + MCP Server:** Expose `agy-turbo-core mcp` over stdio so any AI client gets sub-15ms browser and native desktop tools without per-step cloud latency.
