//! rune-ui registry: tooltip 0.6.2. Copied into your app by `rune-ui add tooltip`; yours to change.
//!
//! A short label in ink on hover or keyboard focus. Behaviour is Rune's own help tooltip (`El::help`: the delay, the skip-delay between
//! neighbours, placement, the fade, accessibility); the look is ours, installed once per frame with `cx.help_look(tooltip::look(t))`.
//! `Tooltip::panel` draws one in place (galleries).
//!
//! **Timing and motion**: it opens after the pointer has rested a moment (`OPEN_DELAY`, longer than an aim and a click); shortly after one hides (`REOPEN_WINDOW`), the
//! next opens at once (`REOPEN_WINDOW`); it sits 4 points from its element (`OFFSET`) and 5 from the window's edge (`MARGIN`); it fades in
//! in `POP_MS` and out quicker, growing from `pop_scale` out of the edge that faces its element (the theme's `Motion`; Rune draws none under
//! Reduce Motion). The look is still the ink; `look_on(t, Side::Top)` opens above the element, where `look(t)` keeps
//! Rune's default of below.
//!
//! ```ignore
//! cx.help_look(tooltip::look(t));
//! Tooltip::new("Save").keys("⌘S").wrap(button)
//! ```

use rune::{El, HelpLook, Shadow, Side, row, text};
use rune_ui_style::Motion;

use super::base::{Shape, Theme, paint};

/// Seconds the pointer rests on an element before its tooltip opens.
pub const OPEN_DELAY: f64 = 0.5;
/// Seconds after a tooltip hides in which the next element's opens at once.
pub const REOPEN_WINDOW: f64 = 0.3;
/// Points between the element and its tooltip.
pub const OFFSET: f32 = 6.0;
/// Points the tooltip keeps inside the window's edge.
pub const MARGIN: f32 = 8.0;

/// The app's tooltip look from the theme: the ink, its words colour, a small radius, the floating shadows, and the delays, offset
/// and fade named below. It opens where Rune puts it, below its element (and flips when there is no room).
pub fn look(t: &Theme) -> HelpLook {
    let shadows: Vec<Shadow> = t.elevation.sm.clone();
    HelpLook::system(t.dark)
        .fill(t.c.primary.bg)
        .ink(t.c.primary.fg)
        .radius(t.radius.sm + 1.0)
        .padding(t.space.at(2.0), t.space.at(1.25))
        .font(t.ty.sm)
        .max_width(Some(280.0))
        .shadows(shadows)
        .gap(OFFSET)
        .margin(MARGIN)
        .delay(OPEN_DELAY)
        .skip_delay(REOPEN_WINDOW)
        .fade(f64::from(Motion::POP_MS) / 1000.0, f64::from(Motion::POP_MS * Motion::EXIT_RATIO) / 1000.0, t.motion.pop_scale)
}

/// `look`, opening on `side` of its element by default (`Side::Top` opens above, where the pointer is not).
pub fn look_on(t: &Theme, side: Side) -> HelpLook {
    look(t).side(side)
}

pub struct Tooltip {
    words: String,
    keys: Option<String>,
}

impl Tooltip {
    pub fn new(words: impl Into<String>) -> Tooltip {
        Tooltip { words: words.into(), keys: None }
    }

    /// The shortcut that does the same thing, shown after the words.
    pub fn keys(mut self, k: impl Into<String>) -> Self {
        self.keys = Some(k.into());
        self
    }

    /// `trigger` with this tooltip.
    pub fn wrap(self, trigger: El) -> El {
        let words = match self.keys {
            Some(k) => format!("{}  {k}", self.words),
            None => self.words,
        };
        trigger.help(words)
    }

    /// One drawn in place.
    pub fn panel(self, t: &Theme, key: impl Into<String>) -> El {
        let mut r = paint(row().key(key.into()).role("tooltip").label(self.words.clone()).h(26.0).px(t.space.at(2.0)).gap(t.space.at(2.0)).center_y().radius(t.radius.sm + 1.0).round_as(t), &rune_ui_style::Recipe::new().fill(t.c.primary.bg).shadows(&t.elevation.sm));
        r = r.child(text(self.words).font(t.ty.sm).color(t.c.primary.fg).a11y_hidden());
        if let Some(k) = self.keys {
            r = r.child(text(k).font(rune_ui_style::tabular(t.ty.sm)).color(t.c.primary.fg.alpha(0.7)).a11y_hidden());
        }
        r
    }
}
