//! Keyboard input → [`GameAction`] translation for macroquad.
//!
//! Movement keys support hold-to-repeat, matching terminal behaviour:
//!   • first press fires immediately  
//!   • after 200 ms the key starts repeating at 60 ms intervals  
//! All other keys fire once per press (no OS-repeat bleed-through).

use macroquad::prelude::*;
use std::collections::HashSet;
use rogue_engine::action::GameAction;

/// Delay before auto-repeat starts (seconds).
const INITIAL_DELAY: f64 = 0.20;
/// Time between repeated actions while key is held (seconds).
const REPEAT_INTERVAL: f64 = 0.06;

/// Keys that auto-repeat while held.
const REPEATABLE: &[KeyCode] = &[
    KeyCode::Left,  KeyCode::Right, KeyCode::Up,   KeyCode::Down,
    KeyCode::H,     KeyCode::J,     KeyCode::K,    KeyCode::L,
    KeyCode::Y,     KeyCode::U,     KeyCode::B,    KeyCode::N,
    KeyCode::Kp4,   KeyCode::Kp6,   KeyCode::Kp8,  KeyCode::Kp2,
    KeyCode::Kp7,   KeyCode::Kp9,   KeyCode::Kp1,  KeyCode::Kp3,
    KeyCode::Period, KeyCode::Tab,
    // Searching usually takes several turns.
    #[cfg(not(target_arch = "wasm32"))]
    KeyCode::S,
];

/// Keys that auto-repeat in menus: only the ones that scroll.
const MENU_REPEATABLE: &[KeyCode] = &[
    KeyCode::Up, KeyCode::Down, KeyCode::Kp8, KeyCode::Kp2, KeyCode::PageUp, KeyCode::PageDown,
];

/// Persistent per-frame input state.
pub struct InputState {
    held:          Option<KeyCode>,
    held_since:    f64,
    last_fired_at: f64,
    /// Whether the last poll was for a menu; held keys do not carry over.
    in_menu:       bool,
}

impl InputState {
    pub fn new() -> Self {
        Self { held: None, held_since: 0.0, last_fired_at: 0.0, in_menu: true }
    }

    /// Call once per frame; returns at most one action. `in_menu` says whether
    /// keys mean menu input (letters, scrolling) or dungeon commands.
    pub fn poll(&mut self, in_menu: bool) -> Option<GameAction> {
        let now   = get_time();
        let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);

        if in_menu != self.in_menu {
            self.in_menu = in_menu;
            self.held = None;
        }
        let map_key = if in_menu { map_menu_key } else { map_key };
        let repeatable = if in_menu { MENU_REPEATABLE } else { REPEATABLE };

        // ── Initial press of a repeatable key ──────────────────────────────
        // is_key_pressed() fires exactly once per physical key-down, even
        // when the OS is sending repeat events — no bleed-through.
        for &key in repeatable {
            if is_key_pressed(key) {
                self.held          = Some(key);
                self.held_since    = now;
                self.last_fired_at = now;
                return map_key(key, shift);
            }
        }

        // ── Auto-repeat while held ─────────────────────────────────────────
        if let Some(key) = self.held {
            if is_key_down(key) {
                // Don't auto-repeat shifted variants (e.g. Shift+. = descend).
                if !shift {
                    let elapsed    = now - self.held_since;
                    let since_last = now - self.last_fired_at;
                    if elapsed > INITIAL_DELAY && since_last > REPEAT_INTERVAL {
                        self.last_fired_at = now;
                        return map_key(key, false);
                    }
                }
            } else {
                self.held = None;
            }
        }

        // ── One-shot keys (menus, actions, letters) ────────────────────────
        if let Some(key) = one_shot_key(&get_keys_pressed()) {
            if !repeatable.contains(&key) {
                return map_key(key, shift);
            }
            // Repeatable keys are handled above; skip any OS repeat events.
        }

        None
    }
}

/// The key to act on this frame. macroquad's `get_last_key_pressed` returns any
/// one of the frame's keys, which can be a Shift that does nothing by itself.
fn one_shot_key(pressed: &HashSet<KeyCode>) -> Option<KeyCode> {
    pressed
        .iter()
        .copied()
        .find(|key| !matches!(key, KeyCode::LeftShift | KeyCode::RightShift))
}

fn map_key(key: KeyCode, shift: bool) -> Option<GameAction> {
    match key {
        // Movement
        KeyCode::Left  | KeyCode::H | KeyCode::Kp4 => Some(GameAction::Move(-1,  0)),
        KeyCode::Right | KeyCode::L | KeyCode::Kp6 => Some(GameAction::Move( 1,  0)),
        KeyCode::Up    | KeyCode::K | KeyCode::Kp8 => Some(GameAction::Move( 0, -1)),
        KeyCode::Down  | KeyCode::J | KeyCode::Kp2 => Some(GameAction::Move( 0,  1)),
        KeyCode::Y | KeyCode::Kp7 => Some(GameAction::Move(-1, -1)),
        KeyCode::U | KeyCode::Kp9 => Some(GameAction::Move( 1, -1)),
        KeyCode::B | KeyCode::Kp1 => Some(GameAction::Move(-1,  1)),
        KeyCode::N | KeyCode::Kp3 => Some(GameAction::Move( 1,  1)),
        // Actions
        KeyCode::Period => {
            if shift { Some(GameAction::Descend) } else { Some(GameAction::Wait) }
        }
        KeyCode::G => Some(GameAction::Pickup),
        KeyCode::Q => Some(GameAction::Quaff),
        KeyCode::Z => Some(GameAction::Zap),
        KeyCode::E => Some(GameAction::Eat),
        KeyCode::R => {
            if shift { Some(GameAction::RemoveRing) } else { Some(GameAction::Read) }
        }
        KeyCode::P => Some(GameAction::PutOnRing),
        KeyCode::S => {
            if shift { Some(GameAction::Scores) } else { Some(GameAction::Search) }
        }
        KeyCode::T  => Some(GameAction::Throw),
        KeyCode::Tab => Some(GameAction::Explore),
        KeyCode::I  => Some(GameAction::Inventory),
        KeyCode::M  => Some(GameAction::MessageLog),
        KeyCode::A  => Some(GameAction::Autopilot),
        KeyCode::Slash => {
            if shift { Some(GameAction::Help) } else { Some(GameAction::ThemeSwitch) }
        }
        KeyCode::Escape    => Some(GameAction::Quit),
        KeyCode::Enter | KeyCode::KpEnter => Some(GameAction::Confirm),
        _ => None,
    }
}

/// Keys on any screen other than the dungeon: letters are themselves.
fn map_menu_key(key: KeyCode, shift: bool) -> Option<GameAction> {
    match key {
        KeyCode::Up | KeyCode::Kp8 | KeyCode::PageUp => Some(GameAction::ScrollUp),
        KeyCode::Down | KeyCode::Kp2 | KeyCode::PageDown => Some(GameAction::ScrollDown),
        KeyCode::Enter | KeyCode::KpEnter => Some(GameAction::Confirm),
        KeyCode::Escape => Some(GameAction::Quit),
        KeyCode::Slash if !shift => Some(GameAction::ThemeSwitch),
        KeyCode::LeftShift | KeyCode::RightShift
        | KeyCode::LeftControl | KeyCode::RightControl
        | KeyCode::LeftAlt | KeyCode::RightAlt
        | KeyCode::LeftSuper | KeyCode::RightSuper => None,
        c if is_letter(c) => Some(GameAction::Char(key_to_char(c))),
        // Has no meaning in a menu, but closes the "press any key" screens.
        _ => Some(GameAction::Wait),
    }
}

fn is_letter(key: KeyCode) -> bool {
    matches!(key,
        KeyCode::A | KeyCode::B | KeyCode::C | KeyCode::D | KeyCode::E |
        KeyCode::F | KeyCode::G | KeyCode::H | KeyCode::I | KeyCode::J |
        KeyCode::K | KeyCode::L | KeyCode::M | KeyCode::N | KeyCode::O |
        KeyCode::P | KeyCode::Q | KeyCode::R | KeyCode::S | KeyCode::T |
        KeyCode::U | KeyCode::V | KeyCode::W | KeyCode::X | KeyCode::Y |
        KeyCode::Z
    )
}

fn key_to_char(key: KeyCode) -> char {
    match key {
        KeyCode::A => 'a', KeyCode::B => 'b', KeyCode::C => 'c',
        KeyCode::D => 'd', KeyCode::E => 'e', KeyCode::F => 'f',
        KeyCode::G => 'g', KeyCode::H => 'h', KeyCode::I => 'i',
        KeyCode::J => 'j', KeyCode::K => 'k', KeyCode::L => 'l',
        KeyCode::M => 'm', KeyCode::N => 'n', KeyCode::O => 'o',
        KeyCode::P => 'p', KeyCode::Q => 'q', KeyCode::R => 'r',
        KeyCode::S => 's', KeyCode::T => 't', KeyCode::U => 'u',
        KeyCode::V => 'v', KeyCode::W => 'w', KeyCode::X => 'x',
        KeyCode::Y => 'y', KeyCode::Z => 'z',
        _ => '?',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A touch button presses Shift and its key in the same frame
    #[test]
    fn shift_is_never_taken_as_the_key_pressed() {
        for _ in 0..100 {
            let pressed = [KeyCode::LeftShift, KeyCode::Slash].into_iter().collect();
            assert_eq!(one_shot_key(&pressed), Some(KeyCode::Slash));
        }
    }

    #[test]
    fn question_mark_opens_help_and_slash_changes_colors() {
        assert_eq!(map_key(KeyCode::Slash, true), Some(GameAction::Help));
        assert_eq!(map_key(KeyCode::Slash, false), Some(GameAction::ThemeSwitch));
    }

    #[test]
    fn letters_are_letters_in_menus() {
        for (key, c) in [(KeyCode::A, 'a'), (KeyCode::G, 'g'), (KeyCode::S, 's'), (KeyCode::Y, 'y')] {
            assert_eq!(map_menu_key(key, false), Some(GameAction::Char(c)));
        }
        assert_eq!(map_menu_key(KeyCode::Up, false), Some(GameAction::ScrollUp));
        assert_eq!(map_menu_key(KeyCode::Space, false), Some(GameAction::Wait));
        assert_eq!(map_menu_key(KeyCode::LeftShift, true), None);
    }
}
