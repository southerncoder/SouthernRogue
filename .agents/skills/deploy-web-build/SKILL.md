---
name: deploy-web-build
description: Build the browser (WASM) version of rogue-rs and place it in the web folder. Use when asked for a web build, or after engine or asset changes that should reach the browser.
---

# Build for the Web

Run from `rogue-rs/`, in Bash.

1. Build. The flag is needed on recent Rust versions (seen on 1.98), because `mq_js_bundle.js` supplies the missing functions at runtime:
   ```bash
   RUSTFLAGS="-C link-arg=--allow-undefined" cargo build --release -p rogue-web --target wasm32-unknown-unknown
   ```
   In PowerShell, set `$env:RUSTFLAGS = "-C link-arg=--allow-undefined"` first. If the target is missing, run `rustup target add wasm32-unknown-unknown`.
2. Copy, only if the build succeeded:
   ```bash
   cp target/wasm32-unknown-unknown/release/southern-rogue.wasm rogue-web/web/rogue-web.wasm
   ```
3. In `rogue-web/web/index.html`, change the `?v=` value on **`rogue-web.wasm`** to the current time as `YYYYMMDDHHMM`. Change the one on `mq_js_bundle.js` only if that file changed.
4. Serve it and check that the game starts, takes keys, and logs no script errors:
   ```bash
   python -m http.server 8081 --directory rogue-web/web/
   ```

The copied `.wasm` is gitignored, so committing does not publish it. This skill only prepares `rogue-web/web/`; uploading it to a host is a separate step. Upload `licenses.txt` too, and update it when dependencies change.
