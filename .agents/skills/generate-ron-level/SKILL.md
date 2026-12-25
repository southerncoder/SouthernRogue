---
name: generate-ron-level
description: Create a hand-authored rogue-rs dungeon level (.ron) from a description. Use for requests such as "make a level with a central vault and three exits".
---

# Generate a RON Level

Paths are relative to `rogue-rs/`. Read `docs/level-authoring.md` for the characters and legend, and `assets/levels/entrance.ron` for a working example.

1. Write `assets/levels/<name>.ron` as `Fixed(( rows: [...], legend: [...], dark: false ))`.
   - Make every row the same length. Use 80 columns and at most 24 rows, which is all the screen shows.
   - Include one `@` (start) and one `>` (stairs), connected by walkable tiles.
   - Put doors (`+`) in walls, and join separate rooms with `#` corridors.
2. Add `File("<name>.ron")` at the wanted position in `assets/dungeon.ron`.
3. In `rogue-core/src/gen/defs.rs`, add an `include_str!` constant and a match arm in `bundled_level_text`. Without this the browser build silently uses a random level instead.
4. In the tests in `rogue-core/src/gen.rs`, add the file to `fixed_levels_have_uniform_row_widths`, and add a reachability test for its spawns modelled on `fixed_vault_spawns_are_reachable`. The general stairs test only covers the first 8 dungeon levels.
5. Run `cargo test --workspace`. The autopilot tests play the real dungeon, so a new early level affects them.

Tell the user the file name, its depth in the dungeon, and a short summary of the layout. For the browser version, continue with the `deploy-web-build` skill.
