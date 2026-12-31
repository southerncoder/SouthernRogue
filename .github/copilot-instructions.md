# Copilot Instructions — SouthernRogue

> Full docs: [`rogue-rs/docs/`](../rogue-rs/docs/) — architecture, level authoring, themes, gameplay, credits.

---

## Build & Test

Run all commands from `rogue-rs/` (the workspace root — assets are loaded relative to cwd).

```bash
cargo run --bin southern-rogue               # macroquad desktop
cargo test --workspace                       # full suite
cargo test -p rogue-engine --test bot_playthrough bot_descends_from_the_first_level  # single test
cargo clippy --workspace
```

**WASM build + deploy:**
```bash
RUSTFLAGS="-C link-arg=--allow-undefined" cargo build --release -p rogue-web --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/southern-rogue.wasm rogue-web/web/rogue-web.wasm
# bump ?v=N in rogue-web/web/index.html, then serve rogue-web/web/
```
Recent Rust versions (seen on 1.98) refuse to link without that flag, because the WebGL and miniquad functions are only supplied at runtime by `mq_js_bundle.js`. In PowerShell, set it first with `$env:RUSTFLAGS = "-C link-arg=--allow-undefined"`.

---

## Critical rules

### 1. Single game implementation
All gameplay logic lives in `rogue-engine/src/game.rs`; the desktop and browser builds in `rogue-web` share it.

### 2. WASM constraints
- **Never** use `getrandom = { features = ["js"] }` — breaks WASM. Use `features = ["custom"]`.
- `std::fs` must be `#[cfg(not(target_arch = "wasm32"))]` guarded.
- New hand-authored levels need an `include_str!` constant + match arm in `rogue-core/src/gen/defs.rs` (`bundled_level_text`).
- `config.ron`, `monsters.ron` and `items.ron` are always embedded, so editing them needs a recompile on every platform.
- After any engine change: rebuild WASM and bump the `?v=N` cache-buster in `index.html`.

### 3. Colors
Game code uses `(u8, u8, u8)` tuples throughout.

---

## Key file locations

| What | Where |
|------|-------|
| Game loop (engine) | `rogue-engine/src/game.rs` |
| Player input enum | `rogue-engine/src/action.rs` |
| Framebuffer API | `rogue-engine/src/framebuffer.rs` |
| ECS components | `rogue-engine/src/components.rs` |
| Color themes | `rogue-engine/src/theme.rs` |
| Dungeon + level embed | `rogue-core/src/gen/defs.rs` |
| macroquad key input | `rogue-web/src/keys.rs` |
| macroquad drawing | `rogue-web/src/browser.rs` (WASM) / `rogue-web/src/desktop.rs` (native) |
| Dungeon definition | `assets/dungeon.ron` |
| Level files | `assets/levels/*.ron` |

---

## Attribution
The original C/C++ sources came from the **[Retro Rogue Collection](https://github.com/mikeyk730/Rogue-Collection)** by mikeyk730. They are no longer in this repository. Original Rogue © 1980–1985 Michael Toy, Ken Arnold, Glenn Wichman (BSD 3-Clause). See [`rogue-rs/docs/credits-and-licenses.md`](../rogue-rs/docs/credits-and-licenses.md).