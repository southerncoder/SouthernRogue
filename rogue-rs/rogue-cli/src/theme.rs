//! Visual color themes for the Rogue terminal renderer.
//!
//! The **classic** theme uses the original multi-color palette.  The
//! **amber** and **green** themes mimic vintage CRT phosphor monitors by
//! converting every color to a single tinted hue while preserving relative
//! luminance, so gameplay cues (bright vs. dim tiles, remembered vs. visible)
//! remain legible.  The **boxy** theme uses CP437 box-drawing characters for
//! room walls, middle-dot floors, and light-shade passage tiles — matching
//! the PC/IBM-style screenshot from the legacy Retro Rogue Collection.  The
//! **cyberpunk** theme recolors walls, floors and passages in neon.

use bracket_lib::prelude::RGB;
use rogue_core::map::TileKind;

/// Whether to use standard ASCII glyphs or CP437 box-drawing glyphs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlyphStyle {
    /// Standard Rogue glyphs: `@`, `#`, `.`, `+`, `>`, etc.
    Ascii,
    /// CP437 box-drawing for walls, `·` floors, `░` passages, `☺` player.
    Boxy,
    /// Pixel-art tile sprites loaded from `rogue_tiles.png`.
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
///
/// Construct one of the named themes with [`Theme::classic`], [`Theme::amber`],
/// [`Theme::green`], [`Theme::boxy`], or look up by name with [`Theme::from_name`].
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// `None` → classic multi-colour mode.
    /// `Some(tint)` → monochrome: every color is mapped to `luminance * tint`.
    tint: Option<(u8, u8, u8)>,
    /// Replaces the wall, floor and passage colors when set.
    palette: Option<MapPalette>,
    /// Controls tile and player glyph selection.
    pub glyph_style: GlyphStyle,
}

impl Theme {
    /// Original multi-color palette.
    pub fn classic() -> Self {
        Self { tint: None, palette: None, glyph_style: GlyphStyle::Ascii }
    }

    /// Amber phosphor CRT — everything tinted warm amber.
    pub fn amber() -> Self {
        Self { tint: Some((255, 180, 60)), palette: None, glyph_style: GlyphStyle::Ascii }
    }

    /// Green phosphor CRT — everything tinted green.
    pub fn green() -> Self {
        Self { tint: Some((80, 255, 80)), palette: None, glyph_style: GlyphStyle::Ascii }
    }

    /// Neon walls and passages over a dark floor.
    pub fn cyberpunk() -> Self {
        Self { tint: None, palette: Some(CYBERPUNK), glyph_style: GlyphStyle::Ascii }
    }

    /// The gold, bronze and ruby of the SouthernRogue token (default).
    pub fn southern() -> Self {
        Self { tint: None, palette: Some(SOUTHERN), glyph_style: GlyphStyle::Ascii }
    }

    /// PC/IBM style: CP437 box-drawing walls, green dot floors, gray passages.
    pub fn boxy() -> Self {
        Self { tint: None, palette: None, glyph_style: GlyphStyle::Boxy }
    }

    /// Pixel-art tile sprites from the legacy Retro Rogue Collection tileset.
    pub fn tiled() -> Self {
        Self { tint: None, palette: None, glyph_style: GlyphStyle::Tiled }
    }

    /// Look up a theme by name (case-insensitive); unknown names fall back to classic.
    pub fn from_name(name: &str) -> Self {
        match name.to_ascii_lowercase().as_str() {
            "amber"  => Self::amber(),
            "green"  => Self::green(),
            "cyberpunk" => Self::cyberpunk(),
            "southern" => Self::southern(),
            "boxy"   => Self::boxy(),
            "tiled"  => Self::tiled(),
            "classic" => Self::classic(),
            _        => Self::southern(),
        }
    }

    /// Convert a raw `(r, g, b)` color to an `RGB` value, applying the tint if set.
    ///
    /// In monochrome mode the perceived luminance of the input is preserved so
    /// that bright / dim distinctions remain visible.
    pub fn apply(&self, c: (u8, u8, u8)) -> RGB {
        match self.tint {
            None => RGB::from_u8(c.0, c.1, c.2),
            Some(tint) => {
                let l = (0.299 * c.0 as f32 + 0.587 * c.1 as f32 + 0.114 * c.2 as f32) / 255.0;
                RGB::from_u8(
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

    /// Returns `true` when CP437 box-drawing glyphs should be used.
    pub fn use_boxy(&self) -> bool {
        self.glyph_style == GlyphStyle::Boxy
    }

    /// Returns `true` when pixel-art tile sprites should be used.
    pub fn use_tiled(&self) -> bool {
        self.glyph_style == GlyphStyle::Tiled
    }

    /// Background / clear color (always black).
    pub fn bg(&self) -> RGB { RGB::from_u8(0, 0, 0) }

    /// Normal foreground text.
    pub fn fg(&self) -> RGB { self.apply((255, 255, 255)) }

    /// Header / accent highlight (yellow in classic mode).
    pub fn header(&self) -> RGB { self.apply(self.palette.map_or(HEADER, |p| p.header)) }

    /// Dimmed / secondary text (gray in classic mode).
    pub fn dim_ui(&self) -> RGB { self.apply((190, 190, 190)) }

    /// Cyan accent (used for special info lines in classic mode).
    pub fn accent(&self) -> RGB { self.apply(self.palette.map_or(ACCENT, |p| p.accent)) }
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
}
