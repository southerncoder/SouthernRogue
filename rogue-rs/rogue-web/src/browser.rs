//! Drawing for the browser: macroquad's built-in font, 10x16 pixels per cell.

use macroquad::prelude::*;
use rogue_engine::framebuffer::FrameBuffer;
use rogue_engine::game::{SCREEN_HEIGHT, SCREEN_WIDTH};

/// How many screen pixels each cell occupies.
const CELL_W: f32 = 10.0;
const CELL_H: f32 = 16.0;

pub const WINDOW_W: f32 = SCREEN_WIDTH as f32 * CELL_W;
pub const WINDOW_H: f32 = SCREEN_HEIGHT as f32 * CELL_H;

/// Blit the framebuffer to the macroquad canvas using the default font.
/// All backgrounds go down first, so a row never paints over the tails of
/// letters in the row above it.
pub fn render_framebuffer(fb: &FrameBuffer) {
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
                        printable(ch).to_string(),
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
