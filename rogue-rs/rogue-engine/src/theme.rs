//! Visual color themes for the Rogue renderer.
//!
//! This module is a platform-neutral copy of the one in `rogue-cli` — the only
//! difference is that all color values are plain `(u8, u8, u8)` tuples rather
//! than bracket-lib `RGB` values so that the engine can compile for any target.

use rogue_core::map::TileKind;

/// Whether to use standard ASCII glyphs or CP437 box-drawing glyphs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlyphStyle {
    /// Standard Rogue glyphs: `@`, `#`, `.`, `+`, `>`, etc.
    Ascii,
    /// CP437 box-drawing for walls, `·` floors, `░` passages, `☺` player.
    Boxy,
    /// Pixel-art tile sprites (requires a custom tileset font).
    Tiled,
}

/// Title and highlight text colors of themes without their own.
const HEADER: (u8, u8, u8) = (255, 220, 0);
const ACCENT: (u8, u8, u8) = (0, 230, 230);

/// Map and highlight colors that replace the usual ones in a multi-color theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MapPalette {
    wall: (u8, u8, u8),
    floor: (u8, u8, u8),
    passage: (u8, u8, u8),
    header: (u8, u8, u8),
    accent: (u8, u8, u8),
}

/// Neon pink walls, bright blue passages, and a floor that stays in the background.
const CYBERPUNK: MapPalette = MapPalette {
    wall: (255, 0, 255),
    floor: (130, 95, 165),
    passage: (0, 255, 255),
    header: HEADER,
    accent: ACCENT,
};

/// The colors of the SouthernRogue token: gold walls, bronze floors and ruby passages.
const SOUTHERN: MapPalette = MapPalette {
    wall: (215, 160, 60),
    floor: (175, 130, 90),
    passage: (230, 65, 80),
    header: (240, 185, 75),
    accent: (240, 80, 90),
};

/// A rendering color theme.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    tint: Option<(u8, u8, u8)>,
    palette: Option<MapPalette>,
    pub glyph_style: GlyphStyle,
}

impl Theme {
    pub fn classic()  -> Self { Self { tint: None, palette: None, glyph_style: GlyphStyle::Ascii } }
    pub fn amber()    -> Self { Self { tint: Some((255, 180, 60)), palette: None, glyph_style: GlyphStyle::Ascii } }
    pub fn green()    -> Self { Self { tint: Some((80, 255, 80)), palette: None,  glyph_style: GlyphStyle::Ascii } }
    pub fn cyberpunk() -> Self { Self { tint: None, palette: Some(CYBERPUNK), glyph_style: GlyphStyle::Ascii } }
    pub fn southern() -> Self { Self { tint: None, palette: Some(SOUTHERN), glyph_style: GlyphStyle::Ascii } }
    pub fn boxy()     -> Self { Self { tint: None, palette: None, glyph_style: GlyphStyle::Boxy } }
    pub fn tiled()    -> Self { Self { tint: None, palette: None, glyph_style: GlyphStyle::Tiled } }

    pub fn from_name(name: &str) -> Self {
        match name.to_ascii_lowercase().as_str() {
            "amber"   => Self::amber(),
            "green"   => Self::green(),
            "cyberpunk" => Self::cyberpunk(),
            "southern" => Self::southern(),
            "boxy"  => Self::boxy(),
            "tiled" => Self::tiled(),
            "classic" => Self::classic(),
            _       => Self::southern(),
        }
    }

    /// Convert a raw `(r, g, b)` color applying the tint if set.
    pub fn apply(&self, c: (u8, u8, u8)) -> (u8, u8, u8) {
        match self.tint {
            None => c,
            Some(tint) => {
                let l = (0.299 * c.0 as f32 + 0.587 * c.1 as f32 + 0.114 * c.2 as f32) / 255.0;
                (
                    (l * tint.0 as f32) as u8,
                    (l * tint.1 as f32) as u8,
                    (l * tint.2 as f32) as u8,
                )
            }
        }
    }

    /// The untinted color for a map tile: the theme's own, or else `default`.
    pub fn map_color(&self, tile: TileKind, default: (u8, u8, u8)) -> (u8, u8, u8) {
        match (self.palette, tile) {
            (Some(p), TileKind::Wall | TileKind::SecretDoor | TileKind::Door) => p.wall,
            (Some(p), TileKind::Floor) => p.floor,
            (Some(p), TileKind::Passage) => p.passage,
            _ => default,
        }
    }

    pub fn use_boxy(&self) -> bool  { self.glyph_style == GlyphStyle::Boxy }
    pub fn use_tiled(&self) -> bool { self.glyph_style == GlyphStyle::Tiled }

    pub fn bg(&self)     -> (u8, u8, u8) { (0, 0, 0) }
    pub fn fg(&self)     -> (u8, u8, u8) { self.apply((255, 255, 255)) }
    pub fn header(&self) -> (u8, u8, u8) { self.apply(self.palette.map_or(HEADER, |p| p.header)) }
    pub fn dim_ui(&self) -> (u8, u8, u8) { self.apply((190, 190, 190)) }
    pub fn accent(&self) -> (u8, u8, u8) { self.apply(self.palette.map_or(ACCENT, |p| p.accent)) }

    /// Get a readable name for a theme.
    pub fn name(&self) -> &'static str {
        if let Some(tint) = self.tint {
            match tint {
                (255, 180, 60) => "amber",
                (80, 255, 80)  => "green",
                _              => "unknown",
            }
        } else if self.palette == Some(CYBERPUNK) {
            "cyberpunk"
        } else if self.palette == Some(SOUTHERN) {
            "southern"
        } else {
            match self.glyph_style {
                GlyphStyle::Ascii  => "classic",
                GlyphStyle::Boxy   => "boxy",
                GlyphStyle::Tiled  => "tiled",
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cyberpunk_colors_the_map_and_other_themes_keep_theirs() {
        let plain = (1, 2, 3);
        let neon = Theme::from_name("cyberpunk");
        assert_eq!(neon.map_color(TileKind::Wall, plain), (255, 0, 255));
        assert_eq!(neon.map_color(TileKind::Passage, plain), (0, 255, 255));
        // A secret door must look exactly like the wall around it.
        assert_eq!(neon.map_color(TileKind::SecretDoor, plain), neon.map_color(TileKind::Wall, plain));
        assert_eq!(neon.map_color(TileKind::StairsDown, plain), plain);
        assert_eq!(Theme::classic().map_color(TileKind::Wall, plain), plain);
    }

    #[test]
    fn southern_has_its_own_map_and_highlight_colors() {
        let southern = Theme::from_name("southern");
        assert_eq!(southern.map_color(TileKind::Wall, (1, 2, 3)), (215, 160, 60));
        assert_eq!(southern.header(), southern.apply((240, 185, 75)));
        assert_eq!(southern.accent(), southern.apply((240, 80, 90)));
        assert_eq!(Theme::classic().header(), Theme::classic().apply((255, 220, 0)));
        assert_eq!(Theme::cyberpunk().accent(), Theme::classic().accent());
    }

    #[test]
    fn theme_names_round_trip() {
        for name in ["classic", "amber", "green", "cyberpunk", "southern", "boxy", "tiled"] {
            assert_eq!(Theme::from_name(name).name(), name);
        }
    }
}
