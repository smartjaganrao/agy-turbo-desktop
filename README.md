# agy-turbo-desktop

**Latency-first hybrid desktop automation toolkit for macOS & Antigravity.**

Most computer-use agents default to slow `screenshot → LLM → click` loops for every step. `agy-turbo-desktop` routes every task to the **fastest deterministic layer first**, cutting latency and LLM calls by up to 90–100%.

## Architecture (4-Layer Router)

| Layer | Approach | Typical Latency | Best For |
| :--- | :--- | :--- | :--- |
| **1** | **Local scripts / AppleScript / JSON injection** | ~100–700 ms | App switching, tab closing, Finder ops, Excalidraw paste+fit |
| **2** | **Browser DOM / Chrome CDP / Playwright** | ~200–1,000 ms | Web forms, dashboards, bulk DOM actions |
| **3** | **OS Accessibility Trees (`open-computer-use` MCP)** | ~500–1,500 ms | Native macOS apps, dialogs, menus, named UI controls |
| **4** | **Visual / Canvas Fallback (`deskDive` MCP)** | Seconds/step | Canvas, WebGL, or custom UIs without accessibility trees |

All layers use **single end-of-batch verification** rather than polling after every trivial action.

## Quick Install

```bash
git clone <your-repo-url>/agy-turbo-desktop.git
cd agy-turbo-desktop
./install.sh
```

What `./install.sh` does:
1. Marks `router/route.py` and `recipes/*.sh` as executable.
2. Symlinks `router/route.py` to `~/.local/bin/agy-turbo`.
3. Installs `rules/computer-automation-rules.md` into `~/.gemini/config/rules/` (with backup if one already exists).

## Usage

Run any recipe through the router and get exact local timing in JSON:

```bash
# Open or focus any macOS app
agy-turbo open-app "Finder"

# Close all Chrome tabs matching a URL substring
agy-turbo close-tab "chatgpt.com"

# Reveal a file or folder in Finder
agy-turbo reveal-file ~/Downloads

# Paste an .excalidraw JSON diagram into Chrome and zoom to fit
agy-turbo excalidraw-paste ./path/to/diagram.excalidraw
```

Or run directly without installing:

```bash
python3 router/route.py --help
```

## Included Files

- [`router/route.py`](router/route.py) — Python CLI router with JSON timing output
- [`router/policy.json`](router/policy.json) — machine-readable 4-layer routing policy
- [`recipes/`](recipes/) — ready-to-use one-shot macOS & browser scripts
- [`rules/computer-automation-rules.md`](rules/computer-automation-rules.md) — drop-in Antigravity always-on rule
- [`verify/README.md`](verify/README.md) — end-of-batch verification guidelines
- [`benchmarks/README.md`](benchmarks/README.md) — speed & LLM-call comparison vs. pure visual loops

## Requirements

- macOS (AppleScript / `open` / `pbcopy`)
- Python 3.8+
- Optional MCP servers for Layers 3 & 4: `open-computer-use` and `deskDive`

## License

MIT
