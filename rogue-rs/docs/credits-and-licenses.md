# Credits & Licenses

| Part | License |
|------|---------|
| SouthernRogue code, levels and docs | [GPL v3](../../LICENSE), © 2026 SouthernCoder |
| Rules, tables and level generation ported from Unix Rogue v5.4.2 | [BSD-style, 3 clauses](../../LICENSE-ROGUE.txt) |
| Sprites in `rogue-cli/resources/rogue_tiles.png` | [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) |
| Text characters in the same file | [MIT (bracket-lib)](../rogue-cli/resources/LICENSE-bracket-lib.txt) |
| Program icon (`assets/icon/`, `rogue-web/web/favicon.png`, `docs/images/southernrogue.png`) | © SouthernCoder, GPL v3 with the project |
| `rogue-web/web/mq_js_bundle.js` | MIT or Apache-2.0 (macroquad and miniquad) |

## Original Rogue

> Rogue: Exploring the Dungeons of Doom  
> Copyright (C) 1980-1983, 1985, 1999 Michael Toy, Ken Arnold and Glenn Wichman  
> All rights reserved.

The combat, level generation, monsters, items and constants in `rogue-core` and `assets/` are ported from Unix Rogue v5.4.2 (`fight.c`, `rooms.c`, `passages.c`, `new_level.c`, `extern.c`, `weapons.c`, `rogue.h`). Its license must accompany both source copies and builds. This project is not endorsed by the original authors.

## Pixel-art tiles

The sprites (cells 128-169 of the sheet) are from [DawnHack](https://opengameart.org/content/16x16-dawnhack-roguelike-tileset) by **DragonDePlatino**, using the palette by **DawnBringer**. They were adapted for Rogue in the Retro Rogue Collection (`tilemap_v4.bmp`), which used them under CC BY 3.0. Here they were rearranged into a new sheet. The artist's page now offers the set under CC BY 4.0.

The text characters are bracket-lib's `terminal8x8.png`, enlarged to 16x16.

Both desktop versions, `southern-rogue` and the native `rogue-web`, embed the sheet, so its notices go with either. The browser version does not contain it.

## Retro Rogue Collection

The **[Retro Rogue Collection](https://github.com/mikeyk730/Rogue-Collection)** by **Mike Kaminski** (mikeyk730) preserves the original versions and was the reference for this project. Its own engine and its copy of Rog-O-Matic are under the GNU GPL v3, and its PC Rogue sources are copyrighted by their publishers. None of that code is used here: port only from the Unix versions.

## Rust crates

The direct dependencies are bracket-lib (MIT) and hecs, macroquad, serde, ron, rand and getrandom (MIT or Apache-2.0). Indirect ones also use other permissive licenses.

The notices for the browser version are in `rogue-web/web/licenses.txt`, which must be uploaded with the game. A desktop build shared with others needs access to its source code, `LICENSE`, `LICENSE-ROGUE.txt`, this file and the notices of its own crates.
