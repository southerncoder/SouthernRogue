# SouthernRogue project guide

A modern, data‑driven reimplementation of the classic dungeon crawler
**Rogue**, written in Rust. The rules follow Unix **Rogue v5.4.2**; the original
sources are in the
[Retro Rogue Collection](https://github.com/mikeyk730/Rogue-Collection).

It is built to be two things at once:

1. **Playable** — `cargo run` drops you straight into the Dungeons of Doom.
2. **Easy to extend** — levels, monsters and items are plain data files
   ([RON](https://github.com/ron-rs/ron)). Adding content needs *no code
   changes*, and levels can be either **procedurally generated** *or*
   **hand‑authored** ASCII maps.

---

## Quick start

```bash
cd rogue-rs
cargo run --bin southern-rogue                    # play
cargo run --bin southern-rogue -- --demo          # watch the autopilot bot play itself
cargo run --bin southern-rogue -- --theme amber   # southern (default), classic, amber, green, cyberpunk, boxy or tiled
cargo run --release -p rogue-web         # the new macroquad desktop version (same options)
cargo test           # run the test suite (incl. the bot playthrough)
cargo clippy         # lints
```

> Run from the `rogue-rs/` directory so the game can find the `assets/` folder.
> If the dungeon files are missing, the game uses the copy embedded in the binary.

Requires a recent stable Rust toolchain and an OpenGL‑capable display
(rendering uses [`bracket-lib`](https://github.com/amethyst/bracket-lib)).

---

## Controls

| Action            | Keys                                             |
| ----------------- | ------------------------------------------------ |
| Move / attack     | `h j k l`, `y u b n` (diagonals), or arrow keys / numpad |
| Wait one turn     | `.`                                              |
| Descend stairs    | `>` (while standing on `>`)                       |
| Pick up item      | `g`                                              |
| Quaff potion      | `q`                                              |
| Eat food          | `e`                                              |
| Read scroll       | `r`                                              |
| Zap wand          | `z`                                              |
| Throw spare weapon | `t` (at the nearest visible monster)            |
| Put on / remove ring | `p` / `Shift+R`                               |
| Search for secret doors | `s`                                        |
| Auto-explore      | `Tab`                                            |
| Inventory         | `i` (then a letter to use, wield or wear)        |
| Message log       | `m`                                              |
| High scores       | `S` (title and end screens)                      |
| Change colors     | `/` (`rogue-web` only; opens help in `southern-rogue`) |
| Show help         | `?` (any key closes it)                          |
| Autopilot bot     | `A` (toggle — a pathfinding bot plays for you)   |
| Start / restart   | `Enter`                                          |
| Quit              | `Esc` (then confirm with `Y` / `Enter`)          |

**Watch the bot play.** Press `A` in game (or launch with `cargo run --bin southern-rogue -- --demo`)
to hand control to a pathfinding autopilot. It explores each level, fights what it
sees, collects items, then heads for the down‑stairs, and grabs the Amulet when it
reaches it — handy for demoing or sanity‑checking that a level is actually completable. The
status line shows `[AUTO]` while it's driving; press `A` again to take over.

**On-screen help.** The two bottom lines are always visible: a permanent key
reminder (`arrows:move  g:get  >:stairs  q:quaff  e:eat  r:read  i:inv  s:srch  ?:help`)
and a context prompt that appears when you stand on something useful — e.g.
stepping onto the down‑stairs (`>`) shows *"Press > to descend to the next
level."* There are **no portals**: you change levels only via the `>` stairs.
Press `?` any time for the full controls overlay.

**Scrolls.** Pick scrolls up with `g`, then read one with `r`. Modelled effects:

| Scroll              | Effect                                              |
| ------------------- | --------------------------------------------------- |
| magic mapping       | reveals the entire level layout                     |
| teleportation       | teleports you to a random spot on the level         |
| enchant weapon      | permanently +1 to hit and damage                    |
| enchant / protect armor | permanently improves your armor by one point    |
| aggravate monsters  | wakes and angers every monster (usually a bad idea) |
| identify            | identifies everything in your pack                  |

Other scroll names exist as flavour and read harmlessly for now.

**Goal:** descend to the Amulet of Yendor (level 26), pick it up, and win.
Watch your **HP**, manage **hunger** (eat before you starve), and pick your
fights — monsters get nastier the deeper you go.

Map glyphs: `@` you · `A`–`Z` monsters · `.` floor · `#` wall/corridor ·
`+` door · `>` stairs down · `^` trap · `!` potion · `:` food · `)` weapon ·
`[` armor · `?` scroll · `=` ring · `/` wand · `&` the Amulet.

---

## How to add a level

A whole dungeon is described by [`assets/dungeon.ron`](assets/dungeon.ron): an
ordered list of levels. Each entry is one of:

```ron
Procedural(())                 // generated with classic Rogue rules (defaults)
Procedural((depth: Some(5)))   // generated, but with depth-5 difficulty
Fixed(( rows: [ ... ] ))       // an inline hand-authored map
File("entrance.ron")           // load a level from assets/levels/entrance.ron
```

`repeat_last: true` keeps generating procedural levels forever once you pass the
last defined entry, so the dungeon never runs out.

### 1. Add a procedural level

Just add an entry to the `levels` list in `dungeon.ron`:

```ron
Procedural((
    depth: Some(8),          // optional: difficulty override (default = real depth)
    allow_dark: true,        // dark rooms appear deeper down
    allow_gone_rooms: true,  // some rooms become corridor junctions
)),
```

That's it — save and run. The desktop builds need no recompile; the browser build
embeds `dungeon.ron`, so rebuild it.

### 2. Add a hand‑authored (fixed) level

Create a file under [`assets/levels/`](assets/levels) — see
[`entrance.ron`](assets/levels/entrance.ron) and
[`vault.ron`](assets/levels/vault.ron) for worked examples — then reference it
from `dungeon.ron` with `File("yourlevel.ron")`. For the browser build, also embed it
as described in [`docs/level-authoring.md`](docs/level-authoring.md).

A fixed level is just rows of text plus an optional legend:

```ron
Fixed((
    rows: [
        "  ----------    ",
        "  |..@...>.|    ",
        "  |..o....E|    ",
        "  ----------    ",
    ],
    legend: [
        // Override or extend the built-in characters.
        (ch: 'o', tile: Some(Floor), spawn: Some(Gold(Some(75)))),
    ],
    dark: false,
))
```

**Built‑in legend** (always available, override via `legend`):

| Char  | Meaning                         |
| ----- | ------------------------------- |
| ` `   | empty rock / void               |
| `.`   | floor                           |
| `#`   | corridor                        |
| `|` `-` | wall                          |
| `+`   | door                            |
| `>`   | stairs down                     |
| `<`   | stairs up                       |
| `^`   | trap                            |
| `@`   | player start                    |
| `$`   | gold (value rolled by depth)    |
| `*`   | a random item                   |
| `A`–`Z` | monster by its glyph          |

**Custom legend entries** map any character to a `tile` and/or a `spawn`:

- `tile`: `Empty`, `Floor`, `Wall`, `Passage`, `Door`, `StairsDown`,
  `StairsUp`, `Trap`.
- `spawn`: `Monster(Some('K'))` / `Monster(None)` (random), `Item`,
  `Gold(Some(75))` / `Gold(None)` (roll by depth), `Player`, `StairsDown`.

---

## How to add monsters or items

Edit the data files, then rebuild — they are embedded in the binary at compile time:

- [`assets/monsters.ron`](assets/monsters.ron) — the 26 archetypes (`A`–`Z`),
  with stats, flags, armor and damage strings like `"1x8"` or `"1x8/1x8/3x10"`.
- [`assets/items.ron`](assets/items.ron) — potion / scroll / ring / wand /
  weapon / armor tables and their spawn weights.
- [`assets/config.ron`](assets/config.ron) — tunables (map size, hunger,
  starting HP/strength/armor, amulet depth, …).

---

## Architecture

A small Cargo workspace:

```
rogue-rs/
├─ rogue-core/      # engine-agnostic library (no renderer)
│  ├─ data.rs       #   data-driven content (serde/RON) + loading
│  ├─ dice.rs       #   "NxM/..." damage parser
│  ├─ combat.rs     #   faithful 5.4.2 to-hit / damage (str tables)
│  ├─ map.rs        #   tile grid, visibility, rooms, spawns
│  ├─ rng.rs        #   Rogue-style rnd()/roll()/percent()
│  └─ gen/          #   level generation
│     ├─ procedural.rs  # faithful 3x3-room + MST-corridor generator
│     ├─ fixed.rs       # ASCII fixed-map loader
│     └─ defs.rs        # serde level/dungeon definitions
├─ rogue-engine/    # the whole game behind Game::tick(), drawing to a FrameBuffer
│  ├─ game.rs       #   world building, turn loop, combat, UI
│  └─ components.rs #   hecs ECS components
├─ rogue-web/       # macroquad frontend for rogue-engine (native + WASM)
└─ rogue-cli/       # bracket-lib desktop frontend, with its own copy of the game
   ├─ components.rs
   └─ game.rs
```

- **Engine:** [`bracket-lib`](https://github.com/amethyst/bracket-lib)
  (terminal rendering) for the current desktop build,
  [`macroquad`](https://github.com/not-fl3/macroquad) for the web build and the new desktop build.
- **ECS:** [`hecs`](https://github.com/Ralith/hecs).
- **Content:** [`serde`](https://serde.rs/) + [`ron`](https://github.com/ron-rs/ron).

The procedural generator is a faithful port of `rooms.c` / `passages.c` /
`new_level.c`: a 3×3 grid of rooms connected by a hardcoded adjacency graph via
a spanning tree plus a few extra loop corridors, with dark rooms, "gone" rooms
(corridor junctions), traps, gold, items and a down staircase. Combat ports the
`str_plus` / `add_dam` tables and the `swing()` to‑hit roll from `fight.c`.

---

## Testing

```bash
cargo test --workspace
```

Highlights:

- Every probability table is validated to sum to 100.
- Levels are flood‑filled to prove the stairs are reachable from the player start
  (procedural seeds + the example dungeon's first 8 levels). For `entrance.ron` and
  `vault.ron`, every authored monster/item/gold spawn is checked too.
- The example dungeon (incl. fixed levels) parses, resolves and builds.
- A headless **autopilot bot** plays the real dungeon end‑to‑end: one test
  proves it can descend from the first level, another that it pushes several
  levels deep. (See `tests/bot_playthrough.rs`
  in `rogue-engine` and `rogue-cli`.)

---

## Status & scope

This is a faithful, playable core — not a 1:1 reproduction of every 5.4.2
feature. Implemented: movement, line‑of‑sight visibility, bump combat, monster
AI (wake‑on‑sight chase) and special attacks, hunger, regeneration, XP/leveling,
gold, potions, scrolls, rings, wands, throwing, trap types, secret doors, item
identification, status effects, high scores, descending, death/win.
Some effects only print a message so far; see [`docs/gameplay.md`](docs/gameplay.md).
Saving is not implemented.
