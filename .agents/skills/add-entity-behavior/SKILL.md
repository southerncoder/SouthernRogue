---
name: add-entity-behavior
description: Add or change how monsters, items, traps or status effects behave in rogue-rs. Use for requests such as "make bats fly erratically" or "add a monster that steals food".
---

# Add Entity Behavior

Paths are relative to `rogue-rs/`. Components are plain data; all behavior lives in methods on `Game` in `game.rs`. `rogue-cli` has its own copy of both files, so **every step applies to `rogue-engine/src/` and `rogue-cli/src/`** (see the `sync-gameplay-logic` skill).

## Where things go

| Behavior | Data (`components.rs`) | Logic (`game.rs`) |
|---|---|---|
| Monster movement or AI | field on `Monster` | `monsters_act`, `step_toward` |
| Monster special attack | `MonsterSpecial` variant | `monster_special_from_symbol`, `apply_monster_special` |
| Potion, scroll, wand, ring | variant of its `*Kind` enum | `*_kind_from_name`, then `apply_potion`, `use_inventory_item` and `read_scroll`, `apply_wand`, or the ring helpers |
| Trap | `TrapKind` variant | `descend_to` (placement), `trigger_trap` |
| Player status effect | field on `StatusEffects` | `apply_status`, `tick_status_effects`, `render_status` |

Monster stats and flags are in `assets/monsters.ron`; item names and spawn weights are in `assets/items.ron`, where the weights in each table must sum to 100. Both are embedded at compile time, so rebuild after editing.

## Rules

- Monsters without the `Mean` flag stay peaceful until `provoke` is called. Call it from anything that harms or targets a monster.
- Hurt the player only through `damage_player`, which records the death once.
- Actions return `true` when they use up a turn; `end_player_turn` then runs status effects, monsters and hunger.
- `*_kind_from_name` matches substrings, so test longer names first (`lightning` before `light`).
- A new component must be added in `spawn_monster` or wherever the entity is spawned.

## Finish

Add unit tests to both `game.rs` files (`quiet_game()` gives a level with only the player), update `docs/gameplay.md`, and run `cargo test --workspace`.
