---
name: sync-gameplay-logic
description: Apply a gameplay, input or UI change to both copies of the rogue-rs game. Use for any edit to game.rs, components.rs or scores.rs in rogue-engine or rogue-cli.
---

# Sync Gameplay Logic

Paths are relative to `rogue-rs/`. `rogue-cli` does not depend on `rogue-engine`; each has its own `game.rs`, `components.rs`, `scores.rs` and `theme.rs`. The game rules in the two `game.rs` files should be identical. Only input and drawing differ:

| | rogue-engine | rogue-cli |
|---|---|---|
| Input | `Option<GameAction>` in `handle_action` and `tick` | `ctx.key` (`VirtualKeyCode`) in `handle_key` and `tick` |
| Set cell | `self.fb.set(x, y, fg, bg, ch)` | `ctx.set(x, y, fg, bg, to_cp437(ch))` |
| Print | `self.fb.print(x, y, fg, bg, s)` | `ctx.print_color(x, y, fg, bg, s)` |
| Box | `self.fb.draw_box(x, y, w, h, fg, bg)` | `ctx.draw_box(x, y, w-1, h-1, fg, bg)` |

## Steps

1. Make the change in `rogue-engine/src/`, then the same change in `rogue-cli/src/`.
2. For a new key:
   - Engine: add a `GameAction` in `action.rs`, handle it in `game.rs`, and map it in `map_key` in `rogue-web/src/keys.rs`.
   - CLI: handle the `VirtualKeyCode` in `handle_key`.
   - Update `render_help` in both. The help panel already fills the screen height, so combine lines instead of adding one.
3. On screens other than the dungeon, `rogue-web` sends letters as `GameAction::Char` (see `Game::in_menu`), so new menus must handle `Char`.
4. In the engine, guard `std::fs` with `#[cfg(not(target_arch = "wasm32"))]`.
5. Add the same unit tests to both `game.rs` files and run `cargo test --workspace`. The `bot_playthrough` tests only cover the CLI copy.
6. Compare the copies and check that only input, drawing and known differences remain:
   ```bash
   diff --strip-trailing-cr rogue-cli/src/game.rs rogue-engine/src/game.rs
   diff --strip-trailing-cr rogue-cli/src/components.rs rogue-engine/src/components.rs
   ```
7. Update `docs/gameplay.md`. If the browser version should change too, continue with the `deploy-web-build` skill.
