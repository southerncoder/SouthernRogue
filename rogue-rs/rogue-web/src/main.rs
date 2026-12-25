//! macroquad frontend for rogue-engine — runs natively and in the browser via WASM.
//!
//! Build native:    `cargo run -p rogue-web`
//! Build WASM:      `cargo build -p rogue-web --target wasm32-unknown-unknown`
//! Serve (any):     serve `rogue-web/web/` with a static-file server and open index.html

use macroquad::prelude::*;
use rogue_engine::framebuffer::FrameBuffer;
use rogue_engine::game::{Game, SCREEN_HEIGHT, SCREEN_WIDTH};

mod keys;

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

/// How many screen pixels each cell occupies.
const CELL_W: f32 = 10.0;
const CELL_H: f32 = 16.0;

#[macroquad::main(window_conf)]
async fn main() {
    let mut game  = Game::new();
    game.sprite_themes = false; // text only here
    let mut input = keys::InputState::new();
    loop {
        let action = input.poll(game.in_menu());
        let fb = game.tick(action);
        clear_background(BLACK);
        render_framebuffer(fb);
        if fb.wants_quit { break; }
        next_frame().await;
    }
}

/// Blit the framebuffer to the macroquad canvas using the default font.
/// All backgrounds go down first, so a row never paints over the tails of
/// letters in the row above it.
fn render_framebuffer(fb: &FrameBuffer) {
    let position = |x: i32, y: i32| (x as f32 * CELL_W, y as f32 * CELL_H);
    for y in 0..fb.height {
        for x in 0..fb.width {
            let (sx, sy) = position(x, y);
            let cell = &fb.cells[(y * fb.width + x) as usize];
            draw_rectangle(sx, sy, CELL_W, CELL_H, color_of(cell.bg));
        }
    }
    for y in 0..fb.height {
        for x in 0..fb.width {
            let (sx, sy) = position(x, y);
            let cell = &fb.cells[(y * fb.width + x) as usize];
            let ch = match cell.cp437 {
                Some(code) => cp437_to_char(code),
                None       => cell.glyph,
            };
            if ch == ' ' {
                continue;
            }
            match box_arms(ch) {
                Some(arms) => draw_arms(arms, sx, sy, color_of(cell.fg)),
                None => {
                    draw_text(
                        &printable(ch).to_string(),
                        sx,
                        sy + CELL_H - 4.0, // leaves room for tails on the bottom row
                        CELL_H,
                        color_of(cell.fg),
                    );
                }
            }
        }
    }
}

/// Which way each box-drawing character reaches: left, right, up, down.
fn box_arms(ch: char) -> Option<[bool; 4]> {
    match ch {
        '─' => Some([true, true, false, false]),
        '│' => Some([false, false, true, true]),
        '┌' => Some([false, true, false, true]),
        '┐' => Some([true, false, false, true]),
        '└' => Some([false, true, true, false]),
        '┘' => Some([true, false, true, false]),
        '├' => Some([false, true, true, true]),
        '┤' => Some([true, false, true, true]),
        '┬' => Some([true, true, false, true]),
        '┴' => Some([true, true, true, false]),
        '┼' => Some([true, true, true, true]),
        _ => None,
    }
}

fn draw_arms([left, right, up, down]: [bool; 4], sx: f32, sy: f32, color: Color) {
    let (cx, cy) = (sx + CELL_W / 2.0, sy + CELL_H / 2.0);
    if left  { draw_rectangle(sx, cy, CELL_W / 2.0 + 1.0, 1.0, color); }
    if right { draw_rectangle(cx, cy, CELL_W / 2.0, 1.0, color); }
    if up    { draw_rectangle(cx, sy, 1.0, CELL_H / 2.0 + 1.0, color); }
    if down  { draw_rectangle(cx, cy, 1.0, CELL_H / 2.0, color); }
}

/// Stand-ins for characters the built-in font lacks.
fn printable(ch: char) -> char {
    match ch {
        '—' | '–' => '-',
        '☺' => '@',
        '░' => '#',
        _ => ch,
    }
}

fn color_of(c: (u8, u8, u8)) -> Color {
    Color::from_rgba(c.0, c.1, c.2, 255)
}

/// Minimal CP437 → Unicode mapping for the glyphs we actually emit.
/// Full ASCII 0-127 is identity; we only need a handful of extended chars.
fn cp437_to_char(cp: u16) -> char {
    // Standard ASCII range — CP437 is identity for 0x20-0x7E.
    if cp < 128 {
        return cp as u8 as char;
    }
    // For sprite indices 128+ (tiled theme) we show a placeholder because
    // macroquad renders text with a Unicode font rather than a CP437 bitmap.
    '?'
}

/// Compute the total pixel size needed for the window.
pub fn window_conf() -> Conf {
    Conf {
        window_title: "SouthernRogue".to_string(),
        window_width:  (SCREEN_WIDTH  as f32 * CELL_W) as i32,
        window_height: (SCREEN_HEIGHT as f32 * CELL_H) as i32,
        icon: Some(miniquad::conf::Icon {
            small:  *include_bytes!("../../assets/icon/icon-16.rgba"),
            medium: *include_bytes!("../../assets/icon/icon-32.rgba"),
            big:    *include_bytes!("../../assets/icon/icon-64.rgba"),
        }),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The built-in font has no box-drawing characters, so the frontend draws them
    #[test]
    fn border_characters_are_drawn_as_lines() {
        //                              left   right  up     down
        assert_eq!(box_arms('─'), Some([true, true, false, false]));
        assert_eq!(box_arms('│'), Some([false, false, true, true]));
        assert_eq!(box_arms('┌'), Some([false, true, false, true]));
        assert_eq!(box_arms('┐'), Some([true, false, false, true]));
        assert_eq!(box_arms('└'), Some([false, true, true, false]));
        assert_eq!(box_arms('┘'), Some([true, false, true, false]));
        assert_eq!(box_arms('├'), Some([false, true, true, true]));
        assert_eq!(box_arms('┤'), Some([true, false, true, true]));
        assert_eq!(box_arms('┬'), Some([true, true, false, true]));
        assert_eq!(box_arms('┴'), Some([true, true, true, false]));
        assert_eq!(box_arms('┼'), Some([true, true, true, true]));
        assert_eq!(box_arms('#'), None);
    }

    #[test]
    fn characters_missing_from_the_font_have_stand_ins() {
        assert_eq!(printable('—'), '-');
        assert_eq!(printable('☺'), '@');
        assert_eq!(printable('░'), '#');
        assert_eq!(printable('@'), '@');
    }
}
