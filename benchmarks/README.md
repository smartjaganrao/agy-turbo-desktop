# Benchmarks

Track end-to-end execution time (ms) and LLM round-trips against pure visual click loops.

| Workflow | Pure Visual Loop (est.) | `agy-turbo-desktop` | LLM Calls Saved |
| :--- | :--- | :--- | :--- |
| Excalidraw tree diagram + center | ~15,000–30,000 ms (10+ clicks) | ~700 ms (paste + zoom-to-fit) | ~90% |
| Close Chrome tab by URL | ~5,000–10,000 ms | ~150 ms (AppleScript) | 100% |
| Open/switch desktop app | ~3,000–6,000 ms | ~120 ms (`open -a`) | 100% |
| Reveal file in Finder | ~4,000–8,000 ms | ~120 ms (`open -R`) | 100% |

Run any recipe through the router to record exact local timing:

```bash
python3 router/route.py open-app "Finder"
```
