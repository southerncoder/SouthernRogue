# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

SouthernRogue is a data-driven Rust reimplementation of Rogue. Unix Rogue v5.4.2 is the canonical reference for rules. All code lives in the `rogue-rs/` Cargo workspace.

## Commands

Run everything from `rogue-rs/`: the game loads `assets/` and writes `rogue_scores.json` relative to the cwd.

```bash
cargo run --bin southern-rogue                    # bracket-lib desktop build
cargo run --bin southern-rogue -- --demo          # start with the autopilot playing
cargo run --bin southern-rogue -- --theme tiled   # southern (default) | classic | amber | green | cyberpunk | boxy | tiled
cargo run --release -p rogue-web         # macroquad desktop build, set to replace the bracket-lib one; same options
cargo test --workspace
cargo test -p rogue-cli --test bot_playthrough bot_descends_from_the_first_level   # single integration test
cargo test -p rogue-engine ring_names_round_trip                                   # single unit test
cargo clippy --workspace
```

WASM build and deploy (Bash syntax):

```bash
RUSTFLAGS="-C link-arg=--allow-undefined" cargo build --release -p rogue-web --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/rogue-web.wasm rogue-web/web/
# bump the ?v= cache-buster on rogue-web.wasm in rogue-web/web/index.html
python -m http.server 8081 --directory rogue-web/web/
```

Without that `RUSTFLAGS`, linking fails on Rust 1.98 with undefined symbols (`glBindVertexArray`, `now`, ...). These are imports that `mq_js_bundle.js` supplies at runtime. The copied `.wasm` is gitignored.

## Architecture

```
rogue-core ──┬── rogue-engine ── rogue-web   (macroquad; native + WASM)
             └── rogue-cli                   (bracket-lib; native)
```

- **rogue-core**: rules, map, level generation and RON data. No ECS or rendering.
- **rogue-engine**: the whole game (hecs ECS world, `Mode` state machine, turn loop, autopilot, UI) behind `Game::tick(Option<GameAction>) -> &FrameBuffer`. Frontends translate keys to `GameAction` and blit the 80×28 framebuffer.
- **rogue-web**: a thin frontend over rogue-engine: key mapping and repeat in `keys.rs`, the main loops and the WASM entropy source in `main.rs`, and drawing in `browser.rs` (WASM: macroquad's font, 10×16 cells) and `desktop.rs` (native: the tile sheet from `rogue-cli/resources`, 16×16 cells, `--theme`, `--demo`).
- **rogue-cli**: does **not** depend on rogue-engine. It has its own copies of `game.rs`, `components.rs`, `scores.rs` and `theme.rs`.

### Gameplay changes go in both `game.rs` files

`rogue-engine/src/game.rs` and `rogue-cli/src/game.rs` hold nearly identical logic, so apply every gameplay change (and its unit tests) to both. The other duplicated modules need the same care. The differences are input and drawing:

| | rogue-engine | rogue-cli |
|---|---|---|
| Input | `Option<GameAction>` | `ctx.key` (`VirtualKeyCode`) |
| Set cell | `self.fb.set(x, y, fg, bg, ch)` | `ctx.set(x, y, fg, bg, to_cp437(ch))` |
| Print | `self.fb.print(x, y, fg, bg, s)` | `ctx.print_color(x, y, fg, bg, s)` |
| Box | `self.fb.draw_box(x, y, w, h, fg, bg)` | `ctx.draw_box(x, y, w-1, h-1, fg, bg)` |

Each copy has its own `bot_playthrough` tests.

Only the engine has in-game theme switching (`/`; in the CLI `/` opens help).

When `Game::in_menu()` is true, `rogue-web` sends letters as `GameAction::Char` instead of commands, so every non-`Playing` mode must handle `Char`.

### Colors

Game code uses `(u8, u8, u8)` tuples, not bracket-lib `RGB`. The exception is the CLI's `theme.rs`, whose methods convert to `RGB` for drawing. Keep color values in sync between the two `theme.rs` files.

### Assets

- `dungeon.ron` and `levels/*.ron` are read from disk at startup on native, falling back to the embedded copies if loading fails. Edits need no recompile.
- `config.ron`, `monsters.ron` and `items.ron` are always the copies embedded by `include_str!` (`GameData::bundled()`), so edits need a recompile.
- A new level file also needs an `include_str!` constant and a match arm in `bundled_level_text` (`rogue-core/src/gen/defs.rs`). Without them, the embedded dungeon used by WASM silently substitutes a procedural level.
- Tests in `rogue-core/src/gen.rs` check that the stairs are reachable in the first 8 dungeon levels. Row widths and spawn reachability are only checked for `entrance.ron` and `vault.ron`; add new levels to those tests. See `docs/level-authoring.md` for the map format.

### WASM constraints

- Keep `getrandom` on `features = ["custom"]`. `"js"` pulls in wasm-bindgen, which conflicts with miniquad's JS glue.
- `Cargo.lock` holds `ahash` at 0.8.12 because later versions pull wasm-bindgen into the web build. After `cargo update`, run `cargo update -p ahash --precise 0.8.12` and update `rogue-web/web/licenses.txt`.
- Guard `std::fs` use in rogue-engine with `#[cfg(not(target_arch = "wasm32"))]`. Scores do not persist in the browser.
- The browser build must not include the tile sheet, so it sets `sprite_themes = false` to skip the `tiled` theme. Its font also lacks box-drawing characters, so `browser.rs` draws those it knows as lines (`box_arms`). For the native build, map new characters in `char_index` in `desktop.rs`.

## Docs

`rogue-rs/docs/` covers architecture, gameplay, level authoring, themes and credits.

Task skills live in `.agents/skills/`, with identical copies in `.claude/skills/` for Claude Code. Edit both.
