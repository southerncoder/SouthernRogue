<p align="center">
  <img src="docs/images/southernrogue.png" width="180" alt="The SouthernRogue token: a golden retriever in plate armor with a ruby pendant">
</p>

<h1 align="center">SouthernRogue</h1>

<p align="center"><em>Into the Dungeons of Doom</em></p>

A modern Rust take on **Rogue**, the 1980 dungeon crawler that named a genre. Explore the Dungeons of Doom, find the Amulet of Yendor on level 26, and try not to starve on the way.

It plays in a desktop window or in the browser, follows the rules of Unix Rogue v5.4.2, and keeps its levels, monsters and items in plain data files you can edit.

![The first level, whose rooms spell out ROGUE, in the southern theme](docs/images/rogue-southern.png)

## Features

- **Classic play:** turn-based combat, hunger, traps, secret doors, and potions, scrolls, rings and wands
- **Endless variety:** randomly generated levels mixed with hand-made ones
- **Autopilot:** press `A` and a bot explores, fights and loots for you
- **Themes:** southern (the default), classic, amber, green, cyberpunk and boxy, plus pixel-art tiles on the desktop
- **Easy to extend:** draw a level as text, list it in a file, and play it

Saving a game is not supported yet, and a few items only print a message so far. [Gameplay](rogue-rs/docs/gameplay.md) lists which.

## Play

You need a recent stable [Rust toolchain](https://rustup.rs/) and a display with OpenGL. There are no prebuilt downloads yet.

```bash
git clone https://github.com/southerncoder/SouthernRogue.git
cd SouthernRogue/rogue-rs
cargo run --release --bin southern-rogue
```

Run it from `rogue-rs/`, where the game looks for its `assets/` folder.

| To | Run |
|---|---|
| Watch the bot play | `cargo run --release --bin southern-rogue -- --demo` |
| Pick a theme | `cargo run --release --bin southern-rogue -- --theme amber` (or `southern`, the default, `classic`, `green`, `cyberpunk`, `boxy`, `tiled`) |
| Try the new desktop version, which will replace this one | `cargo run --release -p rogue-web` (takes the same options) |

To run it in an actual browser, follow [Building and serving WASM](rogue-rs/docs/architecture.md#building-and-serving-wasm).

### Main keys

| Key | Action |
|---|---|
| Arrows or `h` `j` `k` `l`, and `y` `u` `b` `n` for diagonals | Move and attack |
| `g` | Pick up an item |
| `i` | Open the pack, then press a letter to use or equip an item |
| `>` | Go down the stairs |
| `s` | Search for secret doors |
| `Tab` | Explore automatically, one step at a time |
| `A` | Turn the autopilot on or off |
| `?` | Show all keys |

## Make your own levels

A level is a drawing in a text file:

```text
----------
|..@...>.|
|..$....E|
----------
```

Here `@` is the start, `>` the stairs, `$` gold, and `E` an emu that would rather you left. Save it in `rogue-rs/assets/levels/`, add it to `dungeon.ron`, and the desktop game picks it up without recompiling. [Level authoring](rogue-rs/docs/level-authoring.md) explains the file format.

Monsters and items are data files too, in `rogue-rs/assets/`. Rebuild after changing those.

## Development

```bash
cd rogue-rs
cargo test --workspace
cargo clippy --workspace
```

| Crate | Role |
|---|---|
| `rogue-core` | Rules, maps, level generation and data loading |
| `rogue-engine` | The game itself, independent of any display |
| `rogue-web` | Browser and new desktop frontend for the engine, using [macroquad](https://github.com/not-fl3/macroquad) |
| `rogue-cli` | Current desktop frontend, using [bracket-lib](https://github.com/amethyst/bracket-lib) |

`rogue-cli` has its own copy of the game, so gameplay changes must be made in both `rogue-engine` and `rogue-cli`.

More detail: [project guide](rogue-rs/README.md) · [architecture](rogue-rs/docs/architecture.md) · [gameplay](rogue-rs/docs/gameplay.md) · [levels](rogue-rs/docs/level-authoring.md) · [themes](rogue-rs/docs/themes.md)

Found a bug or have an idea? [Open an issue](https://github.com/southerncoder/SouthernRogue/issues).

## Credits

- **Rogue** was created by Michael Toy, Ken Arnold and Glenn Wichman.
- The **[Retro Rogue Collection](https://github.com/mikeyk730/Rogue-Collection)** by Mike Kaminski ([@mikeyk730](https://github.com/mikeyk730)) preserves the original versions and was the reference for this project.
- The pixel-art tiles come from that collection, which credits its tilesets to [DawnHack](http://dragondeplatino.deviantart.com/art/DawnHack-NetHack-3-4-3-UnNetHack-5-1-0-416312313) by DragonDePlatino, used under [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/). DawnHack uses the palette by DawnBringer.
- SouthernRogue is by [SouthernCoder](https://github.com/southerncoder), built with AI coding agents.

## License

Copyright © 2026 SouthernCoder. The code is free software under the [GNU General Public License v3](LICENSE), without any warranty: you may use, change and share it, but if you distribute a modified version or a build, you must offer its source under the same license. Rules and tables ported from Unix Rogue remain under [its own BSD-style license](LICENSE-ROGUE.txt), and the pixel-art tiles under CC BY 3.0. If you share a copy or a build, include those notices. See [credits and licenses](rogue-rs/docs/credits-and-licenses.md) for the rest.
