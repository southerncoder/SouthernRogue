//! Drawing and startup options for the desktop window: the retro font and the
//! pixel-art sprites, both from one 256x256 sheet of 16x16 cells.

use macroquad::prelude::*;
use rogue_engine::framebuffer::{Cell, FrameBuffer};
use rogue_engine::game::{Game, SCREEN_HEIGHT, SCREEN_WIDTH};
use rogue_engine::theme::Theme;

/// How many pixels each cell occupies before the window scales the picture.
const CELL_W: f32 = 16.0;
const CELL_H: f32 = 16.0;

const WIDTH: f32 = SCREEN_WIDTH as f32 * CELL_W;
const HEIGHT: f32 = SCREEN_HEIGHT as f32 * CELL_H;
/// Empty pixels on every side, so letters do not touch the window's edge.
const MARGIN: f32 = 4.0;

/// The size of the window before display scaling.
pub const WINDOW_W: f32 = WIDTH + 2.0 * MARGIN;
pub const WINDOW_H: f32 = HEIGHT + 2.0 * MARGIN;

/// Cells are in CP437 order, except 128-169, which hold the sprites.
const SHEET: &[u8] = include_bytes!("../../rogue-cli/resources/rogue_tiles.png");
const SHEET_COLUMNS: u16 = 16;

/// Seconds between ticks without a key press. The autopilot's speed depends on it.
const TICK_PERIOD: f64 = 1.0 / 30.0;

/// Apply `--theme <name>` and `--demo`.
pub fn apply_options(game: &mut Game, args: &[String]) {
    if args.iter().any(|a| a == "--demo") {
        game.start_demo();
    }
    if let Some(name) = args.iter().position(|a| a == "--theme").and_then(|i| args.get(i + 1)) {
        game.theme = Theme::from_name(name);
    }
}

/// miniquad opens the window in physical pixels on Windows, which is too small
/// when the display is scaled.
pub fn fit_window_to_display_scale() {
    if cfg!(windows) && screen_dpi_scale() != 1.0 {
        request_new_screen_size(WINDOW_W, WINDOW_H);
    }
}

/// Keeps the game at the same speed whatever the display's refresh rate.
#[derive(Default)]
pub struct TickClock {
    next: f64,
}

impl TickClock {
    pub fn is_due(&mut self, now: f64) -> bool {
        if now < self.next {
            return false;
        }
        // Drop ticks missed while the window was stalled instead of catching up.
        self.next = (self.next + TICK_PERIOD).max(now);
        true
    }
}

/// The game picture at its original size, scaled to the window when shown.
pub struct Screen {
    sheet: Texture2D,
    camera: Camera2D,
    picture: Texture2D,
}

impl Screen {
    pub fn new() -> Self {
        let mut image = Image::from_file_with_format(SHEET, Some(ImageFormat::Png))
            .expect("the embedded tile sheet is a valid PNG");
        clear_dark_pixels(&mut image.bytes);
        let sheet = Texture2D::from_image(&image);
        sheet.set_filter(FilterMode::Nearest);

        let target = render_target(WIDTH as u32, HEIGHT as u32);
        target.texture.set_filter(FilterMode::Nearest);
        let picture = target.texture.clone();
        let mut camera = Camera2D::from_display_rect(Rect::new(0.0, 0.0, WIDTH, HEIGHT));
        camera.render_target = Some(target);
        Self { sheet, camera, picture }
    }

    /// Draw the game's cells into the picture.
    pub fn render(&self, fb: &FrameBuffer) {
        set_camera(&self.camera);
        clear_background(BLACK);
        for (i, cell) in fb.cells.iter().enumerate() {
            if cell.bg != (0, 0, 0) {
                let (x, y) = position(i, fb.width);
                draw_rectangle(x, y, CELL_W, CELL_H, color_of(cell.bg));
            }
        }
        for (i, cell) in fb.cells.iter().enumerate() {
            let index = sheet_index(cell);
            if index != b' ' as u16 {
                let (x, y) = position(i, fb.width);
                draw_texture_ex(&self.sheet, x, y, color_of(cell.fg), DrawTextureParams {
                    source: Some(sheet_rect(index)),
                    ..Default::default()
                });
            }
        }
        set_default_camera();
    }

    /// Show the picture as large as the window allows, keeping its proportions.
    pub fn present(&self) {
        let (w, h) = (screen_width(), screen_height());
        let area = fit(w, h);
        clear_background(BLACK);
        draw_texture_ex(&self.picture, area.x, area.y, WHITE, DrawTextureParams {
            dest_size: Some(area.size()),
            flip_y: true, // render targets are stored upside down
            ..Default::default()
        });
    }
}

fn position(i: usize, width: i32) -> (f32, f32) {
    let i = i as i32;
    ((i % width) as f32 * CELL_W, (i / width) as f32 * CELL_H)
}

/// Where a picture of the game's proportions goes in a `w` x `h` window.
fn fit(w: f32, h: f32) -> Rect {
    let scale = (w / WINDOW_W).min(h / WINDOW_H);
    let (pw, ph) = (WIDTH * scale, HEIGHT * scale);
    Rect::new(((w - pw) / 2.0).floor(), ((h - ph) / 2.0).floor(), pw, ph)
}

fn sheet_rect(index: u16) -> Rect {
    let (column, row) = (index % SHEET_COLUMNS, index / SHEET_COLUMNS);
    Rect::new(column as f32 * CELL_W, row as f32 * CELL_H, CELL_W, CELL_H)
}

fn sheet_index(cell: &Cell) -> u16 {
    cell.cp437.unwrap_or_else(|| char_index(cell.glyph))
}

/// CP437 position of the characters the game writes.
fn char_index(ch: char) -> u16 {
    match ch {
        ' '..='~' => ch as u16,
        '☺' => 1,
        '░' => 176,
        '│' => 179,
        '┤' => 180,
        '┐' => 191,
        '└' => 192,
        '┴' => 193,
        '┬' => 194,
        '├' => 195,
        '─' => 196,
        '┼' => 197,
        '┘' => 217,
        '┌' => 218,
        '·' => 250,
        '—' | '–' => b'-' as u16,
        _ => b'?' as u16,
    }
}

/// Make near-black pixels transparent, so the cell's background shows there.
fn clear_dark_pixels(rgba: &mut [u8]) {
    for pixel in rgba.as_chunks_mut::<4>().0 {
        if pixel[..3].iter().all(|&c| c <= 25) {
            pixel[3] = 0;
        }
    }
}

fn color_of(c: (u8, u8, u8)) -> Color {
    Color::from_rgba(c.0, c.1, c.2, 255)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &str) -> Vec<String> {
        line.split(' ').map(String::from).collect()
    }

    #[test]
    fn options_choose_the_theme_and_start_the_demo() {
        let mut game = Game::new();
        apply_options(&mut game, &args("rogue-web"));
        assert_eq!(game.theme.name(), "southern");
        assert!(game.in_menu(), "waits at the title");

        apply_options(&mut game, &args("rogue-web --demo --theme tiled"));
        assert_eq!(game.theme.name(), "tiled");
        assert!(!game.in_menu(), "the demo is already playing");

        apply_options(&mut game, &args("rogue-web --theme"));
        assert_eq!(game.theme.name(), "tiled", "a missing name changes nothing");
    }

    // A character without its own cell would show as '?', a sprite as a letter
    #[test]
    fn every_screen_uses_characters_the_sheet_has() {
        for theme in ["classic", "amber", "green", "cyberpunk", "southern", "boxy", "tiled"] {
            let mut game = Game::new();
            let check = |fb: &FrameBuffer| {
                for cell in &fb.cells {
                    let index = sheet_index(cell);
                    assert!(index < 256);
                    if cell.cp437.is_none() {
                        assert!(!(128..170).contains(&index), "{:?} is a sprite", cell.glyph);
                        assert!(index != b'?' as u16 || cell.glyph == '?', "{:?} is missing", cell.glyph);
                    }
                }
            };
            check(game.tick(None));
            apply_options(&mut game, &args(&format!("rogue-web --demo --theme {theme}")));
            for _ in 0..600 {
                check(game.tick(None));
            }
        }
    }

    #[test]
    fn sheet_cells_are_found_by_row_and_column() {
        assert_eq!(sheet_rect(b'A' as u16), Rect::new(16.0, 64.0, 16.0, 16.0));
        assert_eq!(sheet_rect(154), Rect::new(160.0, 144.0, 16.0, 16.0));
    }

    #[test]
    fn picture_is_centered_and_keeps_its_proportions() {
        assert_eq!(fit(1288.0, 456.0), Rect::new(4.0, 4.0, 1280.0, 448.0));
        assert_eq!(fit(2576.0, 1000.0), Rect::new(8.0, 52.0, 2560.0, 896.0));
        assert_eq!(fit(1000.0, 228.0), Rect::new(180.0, 2.0, 640.0, 224.0));
    }

    #[test]
    fn ticks_keep_their_pace_at_any_refresh_rate() {
        for hz in [30, 60, 75, 144] {
            let mut clock = TickClock::default();
            let ticks = (0..hz * 10).filter(|i| clock.is_due(*i as f64 / hz as f64)).count();
            assert!((290..=301).contains(&ticks), "{ticks} ticks in 10 s at {hz} Hz");
        }
    }
}
