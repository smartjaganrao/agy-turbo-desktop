# Verification Helpers

Verify state **once at the end of a batched sequence** (or after critical mutations) instead of polling after every step.

- Native apps: call `open-computer-use` `get_app_state` once at the end.
- Canvas/visual apps: inspect the final screenshot only when structure is unavailable.
