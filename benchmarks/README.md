# Benchmarks

## Measured CLI Router Benchmark (20 runs each, including process startup)

| Implementation | Total (20 runs) | Avg per call | Speedup |
| :--- | :--- | :--- | :--- |
| **Python** (`router/fast_intent.py`) | 1,196.5 ms | **59.83 ms** | 1x |
| **Rust** (`core/target/release/agy-turbo-core`) | **100.8 ms** | **5.04 ms** | **11.9x faster** |

## Workflow Estimates vs. Pure Visual Click Loops

| Workflow | Pure Visual Loop (est.) | `agy-turbo-desktop` | LLM Calls Saved |
| :--- | :--- | :--- | :--- |
| Excalidraw tree diagram + center | ~15,000–30,000 ms (10+ clicks) | ~700 ms (paste + zoom-to-fit) | ~90% |
| Close Chrome tab by URL | ~5,000–10,000 ms | ~150 ms (AppleScript) | 100% |
| Open/switch desktop app | ~3,000–6,000 ms | **59.9 ms** (Rust `open-app`) | 100% |
| Intent parse (zero-LLM fast path) | ~1,500–3,000 ms | **5.04 ms** (Rust, `parse_us: 3–31`) | 100% |
