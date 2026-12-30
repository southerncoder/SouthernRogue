# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

SouthernRogue is a data-driven Rust reimplementation of Rogue. Unix Rogue v5.4.2 is the canonical reference for rules. All code lives in the `rogue-rs/` Cargo workspace.

## Commands

Run everything from `rogue-rs/`: the game loads `assets/` and writes `rogue_scores.json` relative to the cwd.

```bash
cargo run --bin southern-rogue                    # desktop build (macroquad)
cargo run --bin southern-rogue -- --demo          # start with the autopilot playing
cargo run --bin southern-rogue -- --theme tiled   # southern (default) | classic | amber | green | cyberpunk | boxy | tiled
cargo test --workspace
cargo test -p rogue-engine --test bot_playthrough bot_descends_from_the_first_level   # single integration test
cargo test -p rogue-engine ring_names_round_trip                                   # single unit test
cargo clippy --workspace
```

WASM build and deploy (Bash syntax):

```bash
RUSTFLAGS="-C link-arg=--allow-undefined" cargo build --release -p rogue-web --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/southern-rogue.wasm rogue-web/web/rogue-web.wasm
# bump the ?v= cache-buster on rogue-web.wasm in rogue-web/web/index.html
python -m http.server 8081 --directory rogue-web/web/
```

Without that `RUSTFLAGS`, linking fails on Rust 1.98 with undefined symbols (`glBindVertexArray`, `now`, ...). These are imports that `mq_js_bundle.js` supplies at runtime. The copied `.wasm` is gitignored.

## Architecture

```
rogue-core ── rogue-engine ── rogue-web   (macroquad; native + WASM)
```

- **rogue-core**: rules, map, level generation and RON data. No ECS or rendering.
- **rogue-engine**: the whole game (hecs ECS world, `Mode` state machine, turn loop, autopilot, UI) behind `Game::tick(Option<GameAction>) -> &FrameBuffer`. Frontends translate keys to `GameAction` and blit the 80×28 framebuffer.
- **rogue-web**: the only frontend: the package builds the `southern-rogue` binary for desktop, and the same source compiles to `rogue-web.wasm` for the browser. Key mapping and repeat in `keys.rs`, the main loops and the WASM entropy source in `main.rs`, drawing in `browser.rs` (WASM: macroquad's font, 10×16 cells) and `desktop.rs` (native: `resources/rogue_tiles.png`, 16×16 cells, `--theme`, `--demo`).

All gameplay logic lives in `rogue-engine/src/game.rs` (single copy). The desktop and browser builds share it.

When `Game::in_menu()` is true, `rogue-web` sends letters as `GameAction::Char` instead of commands, so every non-`Playing` mode must handle `Char`.

### Colors

Game code uses `(u8, u8, u8)` tuples throughout.

### Assets

- `dungeon.ron` and `levels/*.ron` are read from disk at startup on native, falling back to the embedded copies if loading fails. Edits need no recompile.
- `config.ron`, `monsters.ron` and `items.ron` are always the copies embedded by `include_str!` (`GameData::bundled()`), so edits need a recompile.
- A new level file also needs an `include_str!` constant and a match arm in `bundled_level_text` (`rogue-core/src/gen/defs.rs`). Without them, the embedded dungeon used by WASM silently substitutes a procedural level.
- Tests in `rogue-core/src/gen.rs` check that the stairs are reachable in the first 8 dungeon levels. Row widths and spawn reachability are only checked for `entrance.ron` and `vault.ron`; add new levels to those tests. See `docs/level-authoring.md` for the map format.

### WASM constraints

- Keep `getrandom` on `features = ["custom"]`. `"js"` pulls in wasm-bindgen, which conflicts with miniquad's JS glue.
- After `cargo update`, check that `cargo tree -p rogue-web --target wasm32-unknown-unknown -e normal` lists no `wasm-bindgen`, and update `rogue-web/web/licenses.txt`.
- Guard `std::fs` use in rogue-engine with `#[cfg(not(target_arch = "wasm32"))]`. Scores do not persist in the browser.
- The browser build must not include the tile sheet, so it sets `sprite_themes = false` to skip the `tiled` theme. Its font also lacks box-drawing characters, so `browser.rs` draws those it knows as lines (`box_arms`). For the native build, map new characters in `char_index` in `desktop.rs`.
- The package is named `rogue-web` (the site expects `rogue-web/web/rogue-web.wasm`), but its binary is `southern-rogue`, so `cargo run --release --bin southern-rogue` works for the desktop build. The WASM build therefore writes `southern-rogue.wasm`, which is copied and renamed to `rogue-web.wasm`.

## Docs

`rogue-rs/docs/` covers architecture, gameplay, level authoring, themes and credits.

Task skills live in `.agents/skills/`, with identical copies in `.claude/skills/` for Claude Code. Edit both.
