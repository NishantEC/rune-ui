//! rune-ui registry: switch 0.6.0. Copied into your app by `rune-ui add switch`; yours to change.
//!
//! On or off, at once. The track is a **well** while off, held by a one point **rim** that reaches 3:1 on the page, the card and the
//! floating surface in every theme (WCAG 1.4.11: a control's boundary), and fills with **ink** when on; the thumb is a small floating disc (the
//! **thumb** material off, the ink's words colour on). Radii are concentric. With words the whole line is the control; alone, the switch
//! tops up to the hit size. The flip lands in the frame it was pressed.
//!
//! ```ignore
//! Switch::new("sync", "Sync in the background", s.sync).on_toggle(|s: &mut App| s.sync = !s.sync).build(t)
//! ```

use rune::{Color as Hue, El, el, row};
use rune_ui_style::{contrast, mix, over};

use super::base::{Delta, Material, Press, Recipe, Shape, State, Theme, hit_area, paint, paint_state, press, resolve, states, words};

const TRACK: (f32, f32) = (36.0, 22.0);
const PAD: f32 = 3.0;

/// The least contrast a control's boundary needs against what it sits on (WCAG 1.4.11), and a little over, so rounding never loses it.
const BOUNDARY: f32 = 3.0;
const MARGIN: f32 = 0.1;

/// What a switch sits on: the page, a card, the floating surface and the muted wash (a translucent ink, laid over the page).
fn surfaces(t: &Theme) -> [(&'static str, Hue); 4] {
    [("page", t.c.page.bg), ("card", t.c.surface.bg), ("floating", t.c.floating.bg), ("muted", over(t.c.page.bg, t.c.muted.bg))]
}

/// The off track's rim: the quietest opaque mix of the theme's ink into its page that reaches 3:1 against every surface a switch sits on
/// (page, card, floating, and the muted wash), so the track reads as a track in light and dark without a loud fill.
pub fn off_rim(t: &Theme) -> Hue {
    let surfaces = surfaces(t).map(|(_, c)| c);
    let ok = |c: Hue| surfaces.iter().all(|s| contrast(c, *s) >= BOUNDARY + MARGIN);
    let ink = t.c.page.fg;
    (0..=100).map(|i| mix(t.c.page.bg, ink, i as f32 / 100.0)).find(|c| ok(*c)).unwrap_or(ink)
}

pub struct Switch<S: 'static> {
    key: String,
    label: String,
    on: bool,
    show_label: bool,
    help: Option<String>,
    disabled: bool,
    pinned: Option<State>,
    press: Option<Press<S>>,
}

impl<S: 'static> Switch<S> {
    /// `label` shows at the line's start and is the switch's name.
    pub fn new(key: impl Into<String>, label: impl Into<String>, on: bool) -> Switch<S> {
        Switch { key: key.into(), label: label.into(), on, show_label: false, help: None, disabled: false, pinned: None, press: None }
    }

    /// Words at its left; the switch sits at the end of the line.
    pub fn show_label(mut self) -> Self {
        self.show_label = true;
        self
    }

    pub fn help(mut self, h: impl Into<String>) -> Self {
        self.help = Some(h.into());
        self.show_label = true;
        self
    }

    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }

    pub fn state(mut self, s: State) -> Self {
        self.pinned = Some(s);
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(press(f));
        self
    }

    fn track(&self, t: &Theme) -> El {
        let d = TRACK.1 - 2.0 * PAD;
        let disc = el().size(d, d).radius(d / 2.0);
        let thumb = if self.on { paint(disc, &Recipe::new().fill(t.c.primary.fg).shadows(&t.elevation.xs)) } else { paint(disc, &t.mat.thumb.base) }.a11y_hidden();
        let m = if self.on { &t.mat.ink } else { &t.mat.well };
        let mut r = resolve(m, Default::default()).shadow_none();
        if !self.on {
            r = r.inner_rim(off_rim(t));
        }
        let track = paint(row().size(TRACK.0, TRACK.1).padding(PAD).center_y().radius(TRACK.1 / 2.0), &r).child(thumb).a11y_hidden();
        if self.on { track.justify_end() } else { track.justify_start() }
    }

    pub fn build(self, t: &Theme) -> El {
        let live = !self.disabled;
        let st = states(self.pinned, self.disabled, false);
        let mut e = row().key(self.key.clone()).role("switch").label(self.label.clone()).checked(self.on).focusable(live).center_y().radius(t.radius.md).round_as(t);
        if let Some(h) = &self.help {
            e = e.description(h.clone());
        }
        let track = self.track(t);
        e = if self.show_label { e.w_full().min_h(t.control.md).px(t.space.at(1.0)).mx(-t.space.at(1.0)).gap(t.space.at(3.0)).child(words(t, &self.label, self.help.as_deref())).child(rune::spacer()).child(track) } else { e.child(track) };
        // A line washes like a row; a bare switch only rings. Neither sinks: the thumb moving is the answer.
        let line = if self.show_label { t.mat.row.clone() } else { Material::new(Recipe::new()).on(State::FocusVisible, t.mat.ghost.focus.clone()).on(State::Disabled, Delta::new().opacity(t.control.disabled)) };
        e = paint_state(e, &line, st);
        if !live {
            e = e.disabled(true);
        }
        let press = self.press.filter(|_| live);
        if let Some(f) = press.clone() {
            e = e.on_press(move |s: &mut S| f(s));
        }
        if self.show_label { e } else { hit_area(&self.key, e, t.control.slop(TRACK.0), t.control.slop(TRACK.1), press) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The off track's boundary reaches 3:1 on every surface a switch sits on, in every bundled theme, light and dark; and it stays
    /// quiet: a rim, never past 7:1 (a loud outline).
    #[test]
    fn the_off_track_reaches_3_to_1_on_every_surface_in_every_theme() {
        let mut checked = 0;
        for (name, _) in rune_ui_themes::ALL {
            for dark in [false, true] {
                let t = rune_ui_themes::by_name(name, dark).expect("a bundled theme");
                let rim = off_rim(&t);
                for (surface, on) in surfaces(&t) {
                    let ratio = contrast(rim, on);
                    assert!(ratio >= BOUNDARY, "{name} dark={dark}: the off rim on the {surface} is {ratio:.2}:1");
                    assert!(ratio <= 7.0, "{name} dark={dark}: the off rim on the {surface} is loud, {ratio:.2}:1");
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, rune_ui_themes::ALL.len() * 2 * 4);
    }
}
