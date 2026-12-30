---
name: sync-color-themes
description: Add or change color themes or tile, item and monster colors in rogue-rs, keeping the engine and CLI copies in step. Use when asked to add a theme or change colors.
---

# Color Themes

Paths are relative to `rogue-rs/`. A `Theme` is an optional tint, an optional `MapPalette` (wall, floor, passage, header and accent colors) and a glyph style. Colors are written as `(u8, u8, u8)`; `Theme::apply` tints them. The engine's version returns a tuple and the CLI's returns bracket-lib `RGB`, so the files differ in types but must agree on values.

## Add a theme

1. In both `rogue-engine/src/theme.rs` and `rogue-cli/src/theme.rs`: add a constructor and a `from_name` arm.
2. Engine only: add it to `Theme::name()`, which identifies a tinted theme by its tint, so the tint must be unique. Then add it to the rotation in `theme_switch` in `rogue-engine/src/game.rs`.
3. The CLI has no in-game switching; `--theme <name>` works through `from_name`.

For a theme with its own map colors instead of a tint, give it a `MapPalette`, as `cyberpunk` and `southern` do, and recognize it in `Theme::name()`.

## Change colors

- Text colors (`fg`, `header`, `dim_ui`, `accent`): both `theme.rs` files.
- Map, item and monster colors (`tile_render`, `boxy_tile_render`, `item_render`, `monster_color`): both `game.rs` files.

New glyphs need handling in `rogue-web`: in `printable` or `box_arms` in `src/browser.rs` if the browser font lacks them, and in `char_index` in `src/desktop.rs`.

Finish by updating `docs/themes.md` and running `cargo test --workspace`.
