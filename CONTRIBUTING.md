# Contributing to SouthernRogue

Bug reports, ideas and pull requests are welcome.

## Report a bug or suggest an idea

[Open an issue](https://github.com/southerncoder/SouthernRogue/issues). For a bug, say what you did, what happened, and whether you were playing on the desktop or in a browser. For a security problem, follow [SECURITY.md](SECURITY.md) instead.

## Make a change

You need a recent stable [Rust toolchain](https://rustup.rs/). Work from `rogue-rs/`:

```bash
cd rogue-rs
cargo run --release --bin southern-rogue
cargo test --workspace
cargo clippy --workspace
```

Before you open a pull request:

- Run the tests and clippy.
- Make gameplay changes in both `rogue-engine/src/game.rs` and `rogue-cli/src/game.rs`. The desktop game has its own copy.
- Keep to the rules of Unix Rogue 5.4.2, or say why you changed them.
- Add a test for a bug you fix.
- Say if you used an AI coding agent. That is fine here, but check its work yourself.

New levels are a good first change: a level is a drawing in a text file. See [level authoring](rogue-rs/docs/level-authoring.md). Make sure the player can reach the stairs and everything placed on the level.

[Architecture](rogue-rs/docs/architecture.md) explains how the code fits together.

## License

By contributing, you agree that your work is shared under the [GNU General Public License v3](LICENSE). Only add art, code or fonts that you have the right to share, and list their source in [credits and licenses](rogue-rs/docs/credits-and-licenses.md).
