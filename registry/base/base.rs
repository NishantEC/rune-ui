//! rune-ui registry: base 0.10.0 What every component shares: the press type, size metrics, the 40 point hit area, a glyph, the
//! spinner, the words beside a control, the scroll bar, and `paint` re-exported from the style layer. `rune-ui init` copies it; yours to change.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use rune::present::ScrollChromeDriver;
use rune::{Anim, Color, Drag, El, Icon, Live, LoopSpec, Phase, ScrollPos, Spring, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::{ScrollBar, ScrollBarStyle};
pub use rune_ui_style::{ButtonVariant, Corners, Delta, Material, Parts, Recipe, Size, State, States, Theme, Tint, Tone, paint, paint_state, recipes, resolve};

use super::icons;

/// What a press does, shared so a component can hand it to the drawn control and to its hit area.
pub type Press<S> = Rc<dyn Fn(&mut S)>;

/// A press from a closure.
pub fn press<S: 'static>(f: impl Fn(&mut S) + 'static) -> Press<S> {
    Rc::new(f)
}

/// What a choice does with the index chosen.
pub type Choose<S> = Rc<dyn Fn(&mut S, usize)>;

/// What a choice does with the words or key chosen.
pub type Pick<S> = Rc<dyn Fn(&mut S, &str)>;

/// What a value control does with the new value.
pub type Slide<S> = Rc<dyn Fn(&mut S, f32)>;

/// Size metrics for controls.
pub trait SizeExt {
    fn height(self, t: &Theme) -> f32;
    fn text(self, t: &Theme, weight: f32) -> TextStyle;
    fn icon(self, t: &Theme) -> f32;
    /// Side padding for words; the icon's side gets 2 points less (optical alignment).
    fn pad(self, t: &Theme) -> f32;
    /// The corner radius, kept a rounded rectangle at this height.
    fn radius(self, t: &Theme) -> f32;
}

impl SizeExt for Size {
    fn height(self, t: &Theme) -> f32 {
        match self {
            Size::Sm => t.control.sm,
            Size::Lg => t.control.lg,
            _ => t.control.md,
        }
    }

    fn text(self, t: &Theme, weight: f32) -> TextStyle {
        let base = match self {
            Size::Sm => t.ty.sm,
            Size::Lg => t.ty.md,
            _ => t.ty.base,
        };
        TextStyle { weight, ..base }
    }

    fn icon(self, t: &Theme) -> f32 {
        match self {
            Size::Sm => t.control.icon_sm,
            Size::Lg => t.control.icon_lg,
            _ => t.control.icon,
        }
    }

    fn pad(self, t: &Theme) -> f32 {
        match self {
            Size::Sm => t.metrics.pad_sm,
            Size::Lg => t.metrics.pad_lg,
            _ => t.metrics.pad_md,
        }
    }

    fn radius(self, t: &Theme) -> f32 {
        rune_ui_style::Radius::fit(if self == Size::Lg { t.radius.lg } else { t.radius.md }, self.height(t))
    }
}

/// The theme's corner style on a rounded surface: Apple's continuous curve or a plain arc (`base.corners` in the theme file). Rune
/// draws the fill, border, focus ring (outline) and clip in that shape; drop and inner shadows keep circular corners (indistinguishable
/// at these blurs). Use it with radii from `t.radius` (continuous corners draw that ladder larger, `CONTINUOUS_GAIN`); leave circles,
/// dots, thumbs and pills without it, since a continuous curve turns a circle into a squircle.
pub trait Shape {
    fn round_as(self, t: &Theme) -> El;
}

impl Shape for El {
    fn round_as(self, t: &Theme) -> El {
        if t.corners == Corners::Continuous { self.continuous_corners() } else { self }
    }
}

/// The hit area round a drawn control: a wrapper as much larger as the control is short of the hit size on each axis, pulled back by
/// the same negative margin, so layout keeps the control's own size. Keyed `hit(<key>)`, not focusable and out of the accessibility
/// tree (role `none`: a keyed box with a press would otherwise read as an unnamed button round the named control); the control keeps
/// its key, name, focus ring and press. Neighbours must sit twice `x` apart.
pub fn hit_area<S: 'static>(key: &str, face: El, x: f32, y: f32, on_press: Option<Press<S>>) -> El {
    if x <= 0.0 && y <= 0.0 {
        return face;
    }
    let mut w = row().key(format!("hit({key})")).role("none").mx(-x).my(-y).px(x).py(y).center().child(face);
    if let Some(f) = on_press {
        w = w.on_press(move |s: &mut S| f(s));
    }
    w
}

/// An icon in one colour, hidden from assistive technology (the control it sits in carries the name).
pub fn glyph(i: &'static Icon, size: f32, color: Color) -> El {
    icon(i, size).color(color).a11y_hidden()
}

/// Work in progress: a faint ring with a turning arc. The one thing that loops; Rune stops it under Reduce Motion. Prefer
/// [`spinner_in`], which also holds still when the theme says Reduce Motion (`Theme::reduced_motion`).
pub fn spinner(size: f32, color: Color, label: &str) -> El {
    ring(size, color, label, true)
}

/// [`spinner`] in a theme: under Reduce Motion the arc holds still (a quarter of the ring, still saying busy).
pub fn spinner_in(t: &Theme, size: f32, color: Color, label: &str) -> El {
    ring(size, color, label, !t.reduced_motion)
}

fn ring(size: f32, color: Color, label: &str, turning: bool) -> El {
    let track = icon(&icons::RING, size).absolute(0.0, 0.0).color(color.alpha(0.25));
    let mut arc = icon(&icons::ARC, size).absolute(0.0, 0.0).color(color);
    if turning {
        arc = arc.looping(LoopSpec::rotation(1.0));
    }
    el().size(size, size).role("progressbar").label(label.to_owned()).busy(true).child(track).child(arc)
}

/// Words beside a control: the label in the first ink on one line, an optional hint under it in the second, wrapping past 320 points.
pub fn words(t: &Theme, label: &str, help: Option<&str>) -> El {
    let mut c = col().shrink().gap(1.0).child(text(label.to_owned()).font(t.ty.base).color(t.ink()).truncate().a11y_hidden());
    if let Some(h) = help {
        c = c.child(text(h.to_owned()).font(t.ty.sm).color(t.ink_muted()).wrap().max_w(320.0).a11y_hidden());
    }
    c
}

thread_local! {
    static FINGERS: Cell<bool> = const { Cell::new(cfg!(any(target_os = "ios", target_os = "android"))) };
}

/// Whether fingers are what presses here, as on a phone or a tablet: scroll bars are then thinner, wider to take hold of, and never wait
/// for a pointer to leave. True on those systems by itself; an app that draws a phone's screen elsewhere says so.
pub fn fingers(on: bool) {
    FINGERS.set(on);
}

/// The one look of a scroll bar: a thin pill over the content's end edge. It follows the system's "Show scroll bars": where bars are
/// overlaid it comes while something scrolls, or with the pointer at that edge, and fades again; where they are always shown it stays
/// while there is something to scroll. Under the pointer it widens; it can be dragged, and a press on its track pages.
pub fn bar_style(t: &Theme) -> ScrollBarStyle {
    let [rest, over] = bar_inks(t);
    ScrollBarStyle::from_kit(t.to_kit()).thumb(rest).thumb_hover(over).thumb_press(over).min_thumb(28.0).width(5.0).hover_width(8.0).track_inset(3.0)
}

fn bar_inks(t: &Theme) -> [Color; 2] {
    [t.ink().alpha(0.24), t.ink().alpha(0.46)]
}

/// `viewport`, something that scrolls down, with the scroll bar over its end edge. Call it last: what it returns stands in the layout
/// where the viewport would have stood, and the viewport keeps its key.
#[track_caller]
pub fn bar(t: &Theme, viewport: El) -> El {
    if FINGERS.get() { finger_bars(t, viewport, &[1]) } else { viewport.scroll_bar_styled(bar_style(t)) }
}

/// The same for what scrolls sideways, along its bottom edge.
#[track_caller]
pub fn bar_x(t: &Theme, viewport: El) -> El {
    if FINGERS.get() { finger_bars(t, viewport, &[0]) } else { viewport.scroll_bar_styled(bar_style(t).horizontal()) }
}

/// Both, for what scrolls down and sideways.
#[track_caller]
pub fn bars(t: &Theme, viewport: El) -> El {
    if FINGERS.get() { finger_bars(t, viewport, &[1, 0]) } else { viewport.scroll_bars_xy_styled(bar_style(t), bar_style(t).horizontal()) }
}

/// How long a finger's bar stays after the last scroll or after it was let go.
const STAYS: Duration = Duration::from_millis(900);
/// How wide the part is that a finger takes hold of, and how short it gets.
const HOLD_W: f32 = 24.0;
const HOLD_L: f32 = 44.0;

/// A finger's scroll bar along one axis (0 sideways, 1 down). All of it runs on live values: scrolling never rebuilds the view.
struct FingerBar {
    axis: usize,
    at: Cell<Option<ScrollPos>>,
    held: Cell<bool>,
    /// The part a finger takes hold of, in the viewport, and the pill in it.
    slot: Live<[f32; 4]>,
    pill: Live<[f32; 4]>,
    ink: Live<Color>,
    inks: Cell<[Color; 2]>,
    seen: Live<f32>,
    /// One that is not seen takes no touch.
    takes: Live<f32>,
}

impl FingerBar {
    fn new(axis: usize, inks: [Color; 2]) -> FingerBar {
        FingerBar { axis, at: Cell::new(None), held: Cell::new(false), slot: Live::new([0.0; 4]), pill: Live::new([0.0; 4]), ink: Live::new(inks[0]), inks: Cell::new(inks), seen: Live::new(0.0), takes: Live::new(0.0) }
    }

    /// The thumb's place along the track and its length, and how far it can go.
    fn thumb(&self, at: &ScrollPos) -> Option<(f32, f32, f32)> {
        let (a, ends) = (self.axis, 4.0);
        let (room, more) = (at.drawn[a], at.max[a]);
        let track = room - 2.0 * ends;
        if more < 1.0 || track < HOLD_L {
            return None;
        }
        let long = (track * room / (room + more)).clamp(HOLD_L.min(track * 0.6), track);
        let free = track - long;
        // Past an end the thumb stays at it.
        Some((ends + free * (at.offset[a] / more).clamp(0.0, 1.0), long, free))
    }

    fn put(&self) {
        let Some(at) = self.at.get() else { return };
        let Some((from, long, _)) = self.thumb(&at) else {
            self.seen.snap(0.0);
            self.takes.snap(0.0);
            return;
        };
        let across = at.drawn[1 - self.axis];
        let thick = if self.held.get() { 8.0 } else { 3.0 };
        let inside = HOLD_W - 3.0 - thick;
        if self.axis == 1 {
            self.slot.snap([across - HOLD_W, from, HOLD_W, long]);
            self.pill.set([inside, 0.0, thick, long]);
        } else {
            self.slot.snap([from, across - HOLD_W, long, HOLD_W]);
            self.pill.set([0.0, inside, long, thick]);
        }
        self.ink.set(self.inks.get()[usize::from(self.held.get())]);
    }

    fn show(&self) {
        if self.held.get() {
            self.seen.set(1.0);
            self.takes.set(1.0);
        } else {
            self.seen.pulse(1.0, 0.0, STAYS);
            self.takes.pulse(1.0, 0.0, STAYS);
        }
    }

    fn drag(&self, target: &str, d: &mut Drag, tx: &mut Tx) {
        tx.live_only();
        let Some((at, (from, _, free))) = self.at.get().and_then(|at| Some((at, self.thumb(&at)?))) else { return };
        match d.phase {
            Phase::Down => {
                d.data = from;
                self.held.set(true);
            }
            Phase::Move if free > 0.0 => {
                let moved = if self.axis == 1 { d.dy } else { d.dx };
                let to = ((d.data + moved - 4.0) / free).clamp(0.0, 1.0) * at.max[self.axis];
                if self.axis == 1 { tx.scroll_bar_to(target, at.offset[0], to) } else { tx.scroll_bar_to(target, to, at.offset[1]) }
            }
            Phase::Move => {}
            Phase::Up => self.held.set(false),
        }
        self.put();
        self.show();
    }
}

/// The bars of one viewport hear where it is.
struct Follows(Vec<Rc<FingerBar>>);

impl ScrollChromeDriver for Follows {
    fn on_normal_scroll(&self, at: ScrollPos, scrolled: bool, _: bool, _: f64) {
        for b in &self.0 {
            let was = b.at.replace(Some(at));
            b.put();
            let moved = was.is_some_and(|w| (w.offset[b.axis] - at.offset[b.axis]).abs() > 0.01);
            // Only what a hand moves shows it, and the first sight of something that goes on.
            if at.max[b.axis] >= 1.0 && (was.is_none_or(|w| w.max[b.axis] < 1.0 && !moved) || scrolled && moved) {
                b.show();
            }
        }
    }
}

thread_local! {
    /// The bars by where their viewport stands, so that a view built anew goes on with the same ones.
    static BARS: RefCell<HashMap<String, Rc<FingerBar>>> = RefCell::new(HashMap::new());
}

fn finger_bar(place: &str, axis: usize, inks: [Color; 2]) -> Rc<FingerBar> {
    BARS.with_borrow_mut(|all| {
        // Those nobody draws any more.
        if all.len() > 200 {
            all.retain(|_, b| Rc::strong_count(b) > 1);
        }
        let b = all.entry(format!("{place}#{axis}")).or_insert_with(|| Rc::new(FingerBar::new(axis, inks))).clone();
        if b.inks.replace(inks) != inks {
            b.put();
        }
        b
    })
}

#[track_caller]
fn finger_bars(t: &Theme, viewport: El, axes: &'static [usize]) -> El {
    let (site, inks) = (std::panic::Location::caller(), bar_inks(t));
    let (_, key, outer, viewport) = viewport.wrap_scroll_area((site.file(), site.line(), site.column()));
    let viewport = viewport.bind_path(move |path, patch| {
        let place = path.rsplit_once('/').map_or("", |(p, _)| p);
        patch.native_scroll_chrome(Rc::new(Follows(axes.iter().map(|a| finger_bar(place, *a, inks)).collect())));
    });
    outer.child(viewport).bind_path(move |place, patch| {
        for a in axes {
            let b = finger_bar(place, *a, inks);
            let (held, target) = (b.clone(), rune::child_path(place, &key));
            let pill = el().key("thumb").absolute(0.0, 0.0).live_rect(b.pill.smooth(Spring::new(0.18, 0.0))).radius(4.0).live_fill(b.ink.smooth(Spring::new(0.18, 0.0)));
            let slot = el().key("thumb-slot").absolute(0.0, 0.0).live_rect(&b.slot).live_opacity(b.seen.smooth_with(Spring::new(0.14, 0.0)).rest_with(Spring::new(0.35, 0.0))).child(pill);
            let hold = el().key("thumb-hold").absolute(0.0, 0.0).live_rect(&b.slot).live_opacity(b.takes.smooth_with(Anim::INSTANT).rest_with(Anim::INSTANT)).on_drag_any(move |d, tx| held.drag(&target, d, tx));
            patch.child(el().key(if *a == 1 { "finger-bar" } else { "finger-bar-x" }).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).a11y_hidden().child(slot).child(hold));
        }
    })
}

/// The view's root: `content`, then every overlay (menus, select lists, popovers, dialogs, sheets, toasts, a command palette) over it.
///
/// **Mount exactly one, at the root of the view.** Components that open something push it into a `layer: &mut Vec<El>` instead of
/// laying it out where they are; this is where the layer goes. Overlays here are out of the layout: they draw above every later sibling,
/// escape clipping and scrolling ancestors, stay anchored to their triggers as the page scrolls, flip above a trigger near the window's
/// bottom, and stay inside the window. Anywhere else (inside a scroll view, inside a row) they would be laid out in place and move the
/// content around them.
pub fn overlay_root(content: El, layer: Vec<El>) -> El {
    rune_kit::root(content, layer)
}

/// States from the usual builder flags plus a pinned look.
pub fn states(pinned: Option<State>, disabled: bool, selected: bool) -> States {
    let mut s = States { disabled, selected, ..States::default() };
    if let Some(p) = pinned {
        s.set(p, true);
    }
    s
}
