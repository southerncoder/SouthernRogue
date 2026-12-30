//! macroquad frontend for rogue-engine — runs natively and in the browser via WASM.
//!
//! Run native:      `cargo run --release --bin southern-rogue -- [--theme <name>] [--demo]`
//! Build WASM:      `cargo build --release -p rogue-web --target wasm32-unknown-unknown` (copy `southern-rogue.wasm` to `web/rogue-web.wasm`)
//! Serve (any):     serve `rogue-web/web/` with a static-file server and open index.html

use macroquad::prelude::*;
use rogue_engine::game::Game;

#[cfg(any(target_arch = "wasm32", test))]
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // tested natively, drawn only in the browser
mod browser;
#[cfg(not(target_arch = "wasm32"))]
mod desktop;
mod keys;

#[cfg(target_arch = "wasm32")]
use browser::{WINDOW_H, WINDOW_W};
#[cfg(not(target_arch = "wasm32"))]
use desktop::{WINDOW_H, WINDOW_W};

// ── WASM entropy provider ────────────────────────────────────────────────────
// getrandom's `custom` feature requires a registered backend.  We seed from
// miniquad's `now()` import (already in the WASM import table) and mix with
// a simple XorShift-64 to fill the buffer.  Not cryptographically secure but
// perfectly adequate for a game's RNG seeding.
#[cfg(target_arch = "wasm32")]
mod wasm_rng {
    use getrandom::{register_custom_getrandom, Error};

    fn fill(buf: &mut [u8]) -> Result<(), Error> {
        extern "C" { fn now() -> f64; }
        let seed = unsafe { (now() * 1_000_000_000.0) as u64 };
        let mut s = seed ^ 0xdeadbeef_cafebabe_u64;
        for chunk in buf.chunks_mut(8) {
            s ^= s << 13; s ^= s >> 7; s ^= s << 17;
            for (i, b) in chunk.iter_mut().enumerate() {
                *b = (s >> (i * 8)) as u8;
            }
        }
        Ok(())
    }

    register_custom_getrandom!(fill);
}
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(target_arch = "wasm32")]
#[macroquad::main(window_conf)]
async fn main() {
    let mut game  = Game::new();
    game.sprite_themes = false; // text only here
    let mut input = keys::InputState::new();
    loop {
        let action = input.poll(game.in_menu());
        let fb = game.tick(action);
        clear_background(BLACK);
        browser::render_framebuffer(fb);
        if fb.wants_quit { break; }
        next_frame().await;
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();
    desktop::apply_options(&mut game, &std::env::args().collect::<Vec<_>>());
    desktop::fit_window_to_display_scale();

    let screen = desktop::Screen::new();
    let mut input = keys::InputState::new();
    let mut clock = desktop::TickClock::default();
    loop {
        let action = input.poll(game.in_menu());
        // A key is handled at once; otherwise the game keeps its own pace.
        if clock.is_due(get_time()) || action.is_some() {
            let fb = game.tick(action);
            screen.render(fb);
            if fb.wants_quit { break; }
        }
        screen.present();
        next_frame().await;
    }
}

pub fn window_conf() -> Conf {
    Conf {
        window_title: "SouthernRogue".to_string(),
        window_width:  WINDOW_W as i32,
        window_height: WINDOW_H as i32,
        icon: Some(miniquad::conf::Icon {
            small:  *include_bytes!("../../assets/icon/icon-16.rgba"),
            medium: *include_bytes!("../../assets/icon/icon-32.rgba"),
            big:    *include_bytes!("../../assets/icon/icon-64.rgba"),
        }),
        // In the browser this would change the size of the canvas.
        high_dpi: cfg!(not(target_arch = "wasm32")),
        ..Default::default()
    }
}
