//! rune-ui registry: tabs 0.13.0. Copied into your app by `rune-ui add tabs`; yours to change. Needs: popup.
//!
//! Views of one place. **Line**: words over a hairline, the chosen tab in the first ink with a 2 point ink line under it. **Contained**:
//! a well track holding the chosen tab raised (like a toggle group). **Pane**: the Line look made compact for the header of a side pane
//! (one control-height row, smaller words, no hairline: the pane draws its own edge). A tab may lead with an icon and end with a count.
//!
//! **Keys.** The chosen tab is the strip's one Tab stop (roving). Left and Right move to the next and previous tab and wrap, Home and
//! End go to the ends. With *automatic* activation (the default) moving also chooses; with *manual* activation (`Activation::Manual`)
//! moving only moves focus, and Return or Space chooses. Roles: `tablist`, each `tab` says whether it is selected, and the panel is a
//! `tabpanel` labelled by the chosen tab.
//!
//! **Closable.** `on_close` gives every tab a close button (named "Close <tab>", shown on the chosen tab and while the pointer or focus
//! is on a tab) and makes Cmd+W on a focused tab close it. `permanent()` keeps the last tab you added from closing.
//!
//! **Document**: the open threads of a workspace, as an editor's or a browser's tab strip. The strip is a notch deeper than the page and
//! the chosen tab is a raised chip fused to the page below it (the same fill, rounded top corners, curled feet, the strip's hairline
//! broken under it); the others are muted words. Every tab keeps its place whichever is chosen: they stand a foot's width (10) apart,
//! and the chip is one element that glides to the tab chosen (340 ms, `cubic-bezier(0.22, 1, 0.36, 1)`). Under the pointer the chip's
//! own shape shows, faint (0.42 of its colour in light, 0.55 in dark; in over 120 ms, out over 200 ms). Under Reduce Motion
//! everything moves at once.
//!
//! A tab is `min_tab`..`max_tab` wide (128..208), with a leading mark (`leading`), a title and a 20 point slot that shows the
//! `trailing` (an unread dot) at rest and the close button on the chosen tab and while the pointer or focus is on the tab. A closable
//! tab with no `trailing` lends the slot to its words at rest; words that are cut fade out. `keep` tabs show their `trailing` (a pin)
//! always and have no close button (the app keeps them first).
//!
//! The strip needs a [`TabsState`] (`overflow`) and `build_in`: it measures itself. Tabs that do not fit at `min_tab` scroll sideways
//! (a mouse wheel too), fading where more is hidden; the chosen tab is brought into view when it is chosen, and scrolling by hand is
//! left as it is. A button with the count of all the tabs then stands at the end, its menu listing every one with the chosen one
//! ticked. `actions` (a "+") stands right after the last tab, and at the end when they scroll. After a close with the pointer the
//! tabs keep their width until the pointer leaves the strip, so the next close button comes under the pointer.
//!
//! `on_context` hears a right press (and the Menu key) with a window point for a menu; `on_middle` a middle click; `on_reorder` a drag
//! sideways (4 points to start; Escape cancels; the others slide aside in 150 ms) or Alt+Left and Alt+Right
//! (`reorder::drop_index_widths`). Delete and Cmd+W close the focused tab. `surface` is the chip's fill (the page's), `strip_fill` the
//! strip's.
//!
//! **Overflow** (Line and Pane). Give the tabs a [`TabsState`] (`overflow`) and build with `build_in`: the strip measures itself and its tabs, the
//! tabs that do not fit move into a "More tabs" menu (the chosen tab always stays in the strip), and the menu's rows choose or close
//! them. Without it the tabs share the row and cut their words.
//!
//! ```ignore
//! Tabs::new("project", "Project views").tab("Overview", None).permanent().tab("Activity", Some(3)).selected(s.tab)
//!     .on_change(|s: &mut App, i| s.tab = i).on_close(|s: &mut App, i| s.close_tab(i)).build(t)
//! ```

use std::rc::Rc;

use rune::{Anim, Color, Curve, Easing, El, Icon, Key, KeyEvent, Live, Phase, Side, Tx, canvas, col, el, row, text};
use rune_ui_style::{Delta, Radius, tabular};

use super::base::{Choose, Press, Shape, State, States, Theme, glyph, hit_area, paint, paint_state, press};
use super::icons;
use super::popup::{Entry, Mount, Popup, Row, mount};
use super::reorder;

/// The looks.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsVariant {
    #[default]
    Line,
    Contained,
    /// The Line look, compact, for a side pane's header.
    Pane,
    /// A strip of open documents: the chosen tab a chip fused to the page under it (see the module's words).
    Document,
}

/// How a tab is chosen from the keys.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Activation {
    /// Moving to a tab chooses it.
    #[default]
    Automatic,
    /// Moving only moves focus; Return or Space chooses.
    Manual,
}

/// What the tabs measured, and whether the More menu is open. Keep one per strip in the app's state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TabsState {
    /// The strip's own width (0 before it was laid out: every tab shows).
    pub width: f32,
    /// Each tab's width by index (0 until it was drawn).
    pub widths: Vec<f32>,
    pub more_open: bool,
    /// Document: the strip's left edge, each tab's left edge, and a tab being dragged (its place, how far it moved).
    pub origin: f32,
    pub lefts: Vec<f32>,
    pub drag: Option<(usize, f32)>,
    /// Document: whether the pointer is over the strip.
    pub over: bool,
    /// Document: after a close with the pointer, the width the tabs keep and how many there were then; gone when the pointer leaves.
    pub hold: Option<(f32, usize)>,
    /// Document: a dragged tab has just been let go, so the others take their places at once.
    pub dropped: bool,
    /// Document: how far the tabs are scrolled.
    pub scrolled: Scrolled,
}

/// How far a strip is scrolled. It is written while a frame is drawn, without rebuilding the view; clones share it.
#[derive(Clone)]
pub struct Scrolled(Live<f32>);

impl Scrolled {
    pub fn get(&self) -> f32 {
        self.0.get()
    }

    fn set(&self, x: f32) {
        self.0.set(x);
    }
}

impl Default for Scrolled {
    fn default() -> Scrolled {
        Scrolled(Live::new(0.0))
    }
}

impl std::fmt::Debug for Scrolled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.get().fmt(f)
    }
}

impl PartialEq for Scrolled {
    fn eq(&self, other: &Scrolled) -> bool {
        self.get() == other.get()
    }
}

/// Which of the tabs (by index) stay in a strip `avail` points wide: as many from the start as fit with `gap` between and room for
/// a More button of `more` when any are left out, and the chosen tab always, taking the place of the last that fits.
pub fn fitting(widths: &[f32], avail: f32, gap: f32, more: f32, selected: usize) -> Vec<usize> {
    let n = widths.len();
    if avail <= 0.0 || n == 0 {
        return (0..n).collect();
    }
    let total: f32 = widths.iter().sum::<f32>() + gap * (n as f32 - 1.0);
    if total <= avail + 0.5 {
        return (0..n).collect();
    }
    let room = avail - more - gap;
    let mut shown: Vec<usize> = Vec::new();
    let mut used = 0.0;
    for (i, w) in widths.iter().enumerate() {
        let next = used + w + if shown.is_empty() { 0.0 } else { gap };
        if next > room + 0.5 {
            break;
        }
        used = next;
        shown.push(i);
    }
    let sel = selected.min(n - 1);
    if !shown.contains(&sel) {
        // The chosen tab takes the last place; if even that does not fit with the one before it, it stands alone.
        let w = widths[sel];
        while !shown.is_empty() && shown.iter().map(|&i| widths[i]).sum::<f32>() + gap * shown.len() as f32 + w > room + 0.5 {
            shown.pop();
        }
        shown.push(sel);
    }
    shown
}

/// How the strip reaches its [`TabsState`] in the app's state.
type StateAccess<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut TabsState>;

struct Tab {
    label: String,
    icon: Option<&'static Icon>,
    count: Option<usize>,
    permanent: bool,
    leading: Option<El>,
    trailing: Option<El>,
    keep: bool,
    name: Option<String>,
    hint: Option<String>,
}

type Context<S> = Rc<dyn Fn(&mut S, usize, f32, f32)>;
type Moved<S> = Rc<dyn Fn(&mut S, usize, usize)>;
type Many<S> = Rc<dyn Fn(&mut S, Vec<usize>)>;

pub struct Tabs<S: 'static> {
    key: String,
    name: String,
    tabs: Vec<Tab>,
    selected: usize,
    variant: TabsVariant,
    activation: Activation,
    pinned: Option<(usize, State)>,
    content: Option<El>,
    change: Option<Choose<S>>,
    close: Option<Choose<S>>,
    overflow: Option<(TabsState, StateAccess<S>)>,
    context: Option<Context<S>>,
    middle: Option<Choose<S>>,
    moved: Option<Moved<S>>,
    close_hidden: Option<Many<S>>,
    min_tab: f32,
    max_tab: f32,
    actions: Option<El>,
    surface: Option<Color>,
    strip_fill: Option<Color>,
    bare: bool,
    more_name: Option<String>,
}

/// The key of tab `i`.
pub fn tab_key(key: &str, i: usize) -> String {
    format!("{key}-{i}")
}

impl<S: 'static> Tabs<S> {
    pub fn new(key: impl Into<String>, name: impl Into<String>) -> Tabs<S> {
        Tabs { key: key.into(), name: name.into(), tabs: Vec::new(), selected: 0, variant: TabsVariant::Line, activation: Activation::Automatic, pinned: None, content: None, change: None, close: None, overflow: None, context: None, middle: None, moved: None, close_hidden: None, min_tab: 128.0, max_tab: 208.0, actions: None, surface: None, strip_fill: None, bare: false, more_name: None }
    }

    /// A tab and an optional count after its words.
    pub fn tab(mut self, label: impl Into<String>, count: Option<usize>) -> Self {
        self.tabs.push(Tab { label: label.into(), icon: None, count, permanent: false, leading: None, trailing: None, keep: false, name: None, hint: None });
        self
    }

    /// An icon before the last tab's words.
    pub fn icon(mut self, i: &'static Icon) -> Self {
        if let Some(t) = self.tabs.last_mut() {
            t.icon = Some(i);
        }
        self
    }

    /// The last tab you added cannot be closed (an overview): no close button, and Cmd+W leaves it.
    pub fn permanent(mut self) -> Self {
        if let Some(t) = self.tabs.last_mut() {
            t.permanent = true;
        }
        self
    }

    // ---- Document ---------------------------------------------------------------------------------------------------------------

    /// Document: what leads tab `i` (a status mark, 12 points).
    pub fn leading(mut self, i: usize, e: El) -> Self {
        if let Some(t) = self.tabs.get_mut(i) {
            t.leading = Some(e);
        }
        self
    }

    /// Document: what tab `i` shows in its 20 point slot at rest (an unread dot; a kept tab's pin, always).
    pub fn trailing(mut self, i: usize, e: El) -> Self {
        if let Some(t) = self.tabs.get_mut(i) {
            t.trailing = Some(e);
        }
        self
    }

    /// Document: tab `i` is kept open: no close button (its `trailing` shows always); Cmd+W still closes it.
    pub fn keep(mut self, i: usize) -> Self {
        if let Some(t) = self.tabs.get_mut(i) {
            t.keep = true;
        }
        self
    }

    /// Document: what assistive technology hears for tab `i` when it is more than its words ("Fix login, working").
    pub fn named(mut self, i: usize, name: impl Into<String>) -> Self {
        if let Some(t) = self.tabs.get_mut(i) {
            t.name = Some(name.into());
        }
        self
    }

    /// Document: the tab's tooltip.
    pub fn hint(mut self, i: usize, text: impl Into<String>) -> Self {
        if let Some(t) = self.tabs.get_mut(i) {
            t.hint = Some(text.into());
        }
        self
    }

    /// Document: a right press on a tab (or the Menu key on a focused one), with the point in window points for a menu's anchor.
    pub fn on_context(mut self, f: impl Fn(&mut S, usize, f32, f32) + 'static) -> Self {
        self.context = Some(Rc::new(f));
        self
    }

    /// Document: a middle click on a tab (a browser closes it).
    pub fn on_middle(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.middle = Some(Rc::new(f));
        self
    }

    /// Document: a tab dragged sideways or moved with Alt and the arrows: where it was and where it goes (you move it in your list).
    pub fn on_reorder(mut self, f: impl Fn(&mut S, usize, usize) + 'static) -> Self {
        self.moved = Some(Rc::new(f));
        self
    }

    /// Document: "Close all hidden" in the overflow menu hears the places of the tabs that cannot be seen whole (never the chosen one or a
    /// kept one).
    pub fn on_close_hidden(mut self, f: impl Fn(&mut S, Vec<usize>) + 'static) -> Self {
        self.close_hidden = Some(Rc::new(f));
        self
    }

    /// Document: the narrowest and widest a tab may be (128 and 208).
    pub fn min_tab(mut self, w: f32) -> Self {
        self.min_tab = w;
        self
    }

    pub fn max_tab(mut self, w: f32) -> Self {
        self.max_tab = w;
        self
    }

    /// Document: what follows the last tab (a 28 point "+"), and stands at the end when the tabs scroll.
    pub fn actions(mut self, e: El) -> Self {
        self.actions = Some(e);
        self
    }

    /// Document: the chip's fill, which is the page's under it (default: the theme's surface).
    pub fn surface(mut self, c: Color) -> Self {
        self.surface = Some(c);
        self
    }

    /// Document: the strip's own fill (default: a notch deeper than the surface).
    pub fn strip_fill(mut self, c: Color) -> Self {
        self.strip_fill = Some(c);
        self
    }

    /// Document: no fill and no rule under the strip, for a strip that stands in a window's title bar above the page it opens onto
    /// (the chip still has the page's fill, so it joins the page below).
    pub fn bare(mut self, on: bool) -> Self {
        self.bare = on;
        self
    }

    /// Document: the name of the button that lists the tabs when they scroll; `{}` is the count of all of them ("All {} open threads").
    pub fn more_name(mut self, n: impl Into<String>) -> Self {
        self.more_name = Some(n.into());
        self
    }

    pub fn selected(mut self, i: usize) -> Self {
        self.selected = i;
        self
    }

    pub fn variant(mut self, v: TabsVariant) -> Self {
        self.variant = v;
        self
    }

    /// Whether moving with the arrows chooses (the default) or only moves focus.
    pub fn activation(mut self, a: Activation) -> Self {
        self.activation = a;
        self
    }

    pub fn state(mut self, i: usize, s: State) -> Self {
        self.pinned = Some((i, s));
        self
    }

    /// What the chosen tab shows, under the tabs.
    pub fn content(mut self, c: El) -> Self {
        self.content = Some(c);
        self
    }

    pub fn on_change(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }

    /// Every tab (except a `permanent` one) gets a close button, and Cmd+W closes the focused one. You remove the tab and fix the
    /// chosen index.
    pub fn on_close(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.close = Some(Rc::new(f));
        self
    }

    /// Fold the tabs that do not fit into a More menu. `build_in` mounts the menu.
    pub fn overflow(mut self, state: &TabsState, access: impl for<'a> Fn(&'a mut S) -> &'a mut TabsState + 'static) -> Self {
        self.overflow = Some((state.clone(), Rc::new(access)));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        self.build_in(t, &mut Vec::new())
    }

    pub fn build_in(self, t: &Theme, layer: &mut Vec<El>) -> El {
        if self.variant == TabsVariant::Document {
            return self.build_document(t, layer);
        }
        let variant = self.variant;
        let line = variant != TabsVariant::Contained;
        let pane = variant == TabsVariant::Pane;
        let h = if pane { t.control.sm } else { t.control.md };
        let n = self.tabs.len();
        let k = self.key.clone();
        let gap = if line { t.metrics.inset - 4.0 } else { 2.0 };
        let more_w = t.control.md;
        let widths: Vec<f32> = (0..n).map(|i| {
            let m = self.overflow.as_ref().and_then(|(st, _)| st.widths.get(i).copied()).unwrap_or(0.0);
            if m > 0.0 { m } else { t.control.md + self.tabs[i].label.chars().count() as f32 * t.ty.base.size * 0.55 }
        }).collect();
        let shown: Vec<usize> = match (&self.overflow, line) {
            (Some((st, _)), true) => fitting(&widths, st.width, gap, more_w, self.selected),
            _ => (0..n).collect(),
        };
        let mut strip = row().key(k.clone()).role("tablist").label(self.name.clone());
        strip = if line {
            let mut s = strip.w_full().min_w(0.0).gap(gap).center_y();
            if !pane {
                s = s.border_sides([0.0, 0.0, 1.0, 0.0], t.c.line);
            }
            s
        } else {
            paint(strip.h(h).padding(3.0).gap(2.0).center_y().radius(t.radius.md).round_as(t), &t.mat.well.base)
        };
        let chosen = t.mat.raised.clone().on(State::Pressed, Delta::new());
        let close_all = self.close.clone();
        let change = self.change.clone();
        let activation = self.activation;
        let selected = self.selected;
        let mut hidden: Vec<Hidden> = Vec::new();
        for (i, tab) in self.tabs.into_iter().enumerate() {
            if !shown.contains(&i) {
                hidden.push((i, tab.label, tab.icon));
                continue;
            }
            let on = i == selected;
            let mut st = States::default();
            if let Some((at, s)) = self.pinned
                && at == i
            {
                st.set(s, true);
            }
            let size = if pane { t.ty.sm } else { t.ty.base };
            let ink = if on { t.ink() } else { t.ink_muted() };
            let mut face = row().gap(t.space.at(1.5)).center_y();
            if let Some(ic) = tab.icon {
                face = face.child(glyph(ic, t.control.icon, ink));
            }
            let w = if pane { t.ty.semibold } else { t.ty.medium };
            face = face.child(text(tab.label.clone()).font(rune_ui_style::weight(size, if on { w } else { t.ty.regular })).color(ink).truncate().min_w(0.0).a11y_hidden());
            if let Some(c) = tab.count {
                face = face.child(text(c.to_string()).font(tabular(t.ty.xs)).color(t.ink_faint()).a11y_hidden());
            }
            let closable = close_all.is_some() && !tab.permanent;
            if closable && let Some(f) = close_all.clone() {
                face = face.child(close_button(t, &k, i, &tab.label, on || st.hover || st.focus_visible, f));
            }
            let measure = self.overflow.as_ref().map(|(_, a)| a.clone());
            let mut cell = if line {
                let px = t.space.at(1.5);
                let mut face = paint_state(face.h(h).px(px).radius(t.radius.sm).round_as(t), &t.mat.row, States { focus_visible: false, ..st });
                if closable {
                    face = face.hover_group();
                }
                let bar = el().w_full().h(2.0).radius(1.0).fill(if on { t.c.primary.bg } else { Color::TRANSPARENT }).a11y_hidden();
                let mut c = col().gap(t.space.at(0.5)).min_w(0.0).child(face).child(bar);
                if st.focus_visible {
                    c = paint(c, &t.mat.ghost.state(State::FocusVisible));
                }
                c.focus_ring(t.control.ring, t.control.ring_offset, t.c.ring)
            } else {
                paint_state(face.h(h - 6.0).px(t.space.at(2.5)).radius(Radius::inner(t.radius.md, 3.0)).round_as(t), if on { &chosen } else { &t.mat.row }, st)
            };
            cell = cell.key(tab_key(&k, i)).role("tab").label(tab.label.clone()).focus_selected(on).focusable(true).tab_index(if on { 0 } else { -1 });
            if self.content.is_some() && on {
                cell = cell.controls(format!("{k}-panel"));
            }
            if let Some(a) = measure {
                cell = cell.on_layout(move |s: &mut S, r: [f32; 4]| {
                    let st = a(s);
                    if st.widths.len() < n {
                        st.widths.resize(n, 0.0);
                    }
                    if (st.widths[i] - r[2]).abs() > 0.5 {
                        st.widths[i] = r[2];
                    }
                });
            }
            if let Some(f) = change.clone() {
                let g = f.clone();
                cell = cell.on_press(move |s: &mut S| g(s, i));
            }
            let choose = change.clone();
            let close = if closable { close_all.clone() } else { None };
            let (shown, k2) = (shown.clone(), k.clone());
            cell = cell.on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                if ev.mods.cmd && !ev.mods.alt && matches!(&ev.key, Key::Text(w) if w.eq_ignore_ascii_case("w")) {
                    return match &close {
                        Some(c) => {
                            c(s, i);
                            true
                        }
                        None => false,
                    };
                }
                if ev.mods.cmd || ev.mods.alt || ev.mods.ctrl {
                    return false;
                }
                let at = shown.iter().position(|&x| x == i).unwrap_or(0);
                let m = shown.len();
                let to = match ev.key {
                    Key::Right => shown[(at + 1) % m],
                    Key::Left => shown[(at + m - 1) % m],
                    Key::Home => shown[0],
                    Key::End => shown[m - 1],
                    Key::Enter if activation == Activation::Manual => {
                        if let Some(f) = &choose {
                            f(s, i);
                        }
                        return true;
                    }
                    Key::Text(ref w) if w == " " && activation == Activation::Manual => {
                        if let Some(f) = &choose {
                            f(s, i);
                        }
                        return true;
                    }
                    _ => return false,
                };
                if activation == Activation::Automatic
                    && let Some(f) = &choose
                {
                    f(s, to);
                }
                tx.focus(tab_key(&k2, to), true);
                true
            });
            strip = strip.child(cell);
        }
        if !hidden.is_empty()
            && let Some((state, access)) = self.overflow.clone()
        {
            strip = strip.child(more_menu(t, &k, &hidden, state.more_open, access, change, layer));
        }
        let strip = match self.overflow {
            Some((_, access)) if line => strip.on_layout(move |s: &mut S, r: [f32; 4]| {
                let st = access(s);
                if (st.width - r[2]).abs() > 0.5 {
                    st.width = r[2];
                }
            }),
            _ => strip,
        };
        match self.content {
            Some(c) => {
                let panel = col().key(format!("{k}-panel")).role("tabpanel").labelled_by(tab_key(&k, selected)).w_full().child(c);
                col().w_full().gap(t.space.at(4.0)).child(strip).child(panel)
            }
            None => strip,
        }
    }
}

const STRIP_H: f32 = 36.0;
const CHIP_H: f32 = 32.0;
const TAB_H: f32 = 28.0;
/// A Document tab's curled feet, its top corners, and so the gap between tabs.
const FOOT: f32 = 10.0;
const CHIP_R: f32 = 10.0;
const GAP: f32 = FOOT;
/// From the strip's edge to the first tab.
const PAD: f32 = 16.0;
const SLOT: f32 = 20.0;
/// Between a tab's mark, words and slot.
const PARTS: f32 = 6.0;
const ACTIONS_W: f32 = 30.0;
const MORE_W: f32 = 48.0;
/// The tabs fade over this much where more of them are hidden; the chosen one is brought in clear of it.
const FADE: f32 = 28.0;
/// How much of the chip's colour the tab under the pointer takes, light and dark.
const FAINT: (f32, f32) = (0.42, 0.55);

/// How many tabs of `min_tab` would be wholly in a Document strip of `width` points, the chosen one among them.
#[deprecated(note = "a Document strip scrolls and no longer leaves tabs out; see `document_share`")]
pub fn document_shown(n: usize, selected: usize, width: f32, min_tab: f32, actions: bool) -> Vec<usize> {
    let avail = width - PAD - if actions { ACTIONS_W } else { 0.0 };
    fitting(&vec![min_tab; n], avail, GAP, MORE_W, selected)
}

/// How a Document strip shares its width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DocumentFit {
    /// How wide each tab is.
    pub tab: f32,
    /// What the tabs take together, with the room for the first and last feet.
    pub all: f32,
    /// The room they show in: `all`, or less, and then they scroll.
    pub view: f32,
}

impl DocumentFit {
    pub fn scrolls(&self) -> bool {
        self.view < self.all
    }

    /// The left edge of tab `i` among the tabs, before any scrolling.
    pub fn left(&self, i: usize) -> f32 {
        FOOT + i as f32 * (self.tab + GAP)
    }
}

/// How `n` tabs share a Document strip `width` points wide: `min`..`max` each and none wider than `hold`. When they do not fit at
/// their narrowest they scroll, in what the button listing them leaves. A strip not yet measured (width 0) gives each `max`.
pub fn document_share(n: usize, width: f32, actions: bool, min: f32, max: f32, hold: Option<f32>) -> DocumentFit {
    let all = |w: f32| 2.0 * FOOT + n as f32 * (w + GAP) - GAP;
    let max = max.max(min);
    if width <= 0.0 || n == 0 {
        return DocumentFit { tab: max, all: all(max), view: all(max) };
    }
    let room = width - 2.0 * (PAD - FOOT) - if actions { ACTIONS_W } else { 0.0 };
    if all(min) > room + 0.5 {
        return DocumentFit { tab: min, all: all(min), view: (room - MORE_W).max(min) };
    }
    let tab = ((room - 2.0 * FOOT + GAP) / n as f32 - GAP + 0.01).floor().clamp(min, max).min(hold.unwrap_or(max));
    DocumentFit { tab, all: all(tab), view: all(tab) }
}

fn document_ease(t: &Theme, secs: f32) -> Anim {
    if t.reduced_motion { Anim::INSTANT } else { Curve::tween(secs, Easing::cubic(0.22, 1.0, 0.36, 1.0)).into() }
}

/// One curled foot: a square of `FOOT` points whose corner touches the chip's foot, filled like the chip.
fn curl(left: bool, color: Color) -> El {
    let c = FOOT;
    let d = if left { format!("M{c} 0 L{c} {c} L0 {c} A{c} {c} 0 0 0 {c} 0 Z") } else { format!("M0 0 L0 {c} L{c} {c} A{c} {c} 0 0 1 0 0 Z") };
    canvas(rune::Shape::new().fill_svg(&d, color)).size(c, c).a11y_hidden()
}

/// The chip's shape over a tab `w` wide, for the one under the pointer: one outline, so a see-through colour is not doubled where the
/// feet meet the body.
fn ghost(w: f32, color: Color) -> El {
    let (f, r, h) = (FOOT, CHIP_R, CHIP_H);
    let (left, right, foot, wide) = (f, f + w, h - f, w + 2.0 * f);
    let d = format!("M0 {h} A{f} {f} 0 0 0 {left} {foot} L{left} {r} A{r} {r} 0 0 1 {} 0 L{} 0 A{r} {r} 0 0 1 {right} {r} L{right} {foot} A{f} {f} 0 0 0 {wide} {h} Z", left + r, right - r);
    canvas(rune::Shape::new().fill_svg(&d, color)).absolute(-f, 0.0).size(wide, h).a11y_hidden()
}

/// The same shape for a tab whose width is not known (a strip with no [`TabsState`]): the body stretches with the tab and the feet
/// stand beside it, so no two parts overlap.
fn loose_ghost(color: Color) -> El {
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .corners([CHIP_R, CHIP_R, 0.0, 0.0])
        .fill(color)
        .child(curl(true, color).pin(Some(-FOOT), None, None, Some(0.0)))
        .child(curl(false, color).pin(None, None, Some(-FOOT), Some(0.0)))
        .a11y_hidden()
}

/// A Document tab's words. With `spare`, they also use that much room after them at rest and give it up under the pointer (to the
/// close button). One version takes the other's place at once: fading, they would be printed over each other.
fn words(t: &Theme, label: &str, on: bool, ink: Color, spare: f32) -> El {
    let line = || text(label.to_owned()).font(rune_ui_style::weight(t.ty.sm, if on { t.ty.medium } else { t.ty.regular })).color(ink).truncate_fade_width(1.2).a11y_hidden();
    if spare <= 0.0 {
        return line().min_w(0.0).grow(1.0);
    }
    let swap = |e: El, rest: f32, hovered: f32| e.group_opacity(rest, hovered).hover_motion(Anim::INSTANT, Anim::INSTANT);
    let short = swap(line().min_w(0.0).grow(1.0), 0.0, 1.0);
    let long = swap(line().pin(Some(0.0), Some(0.0), Some(-spare), Some(0.0)), 1.0, 0.0);
    row().min_w(0.0).grow(1.0).child(short).child(long).a11y_hidden()
}

/// A mouse wheel, or two fingers up and down, moves the tabs sideways: there is nothing above or below them.
fn wheel(tx: &mut Tx, key: &str, at: f32, e: rune::WheelEvent) -> bool {
    if e.dx.abs() >= e.dy.abs() {
        return false;
    }
    tx.scroll_to_x(key.to_owned(), (at - e.dy).max(0.0));
    true
}

/// The key of the mark at tab `i`'s place: tabs are moved there by offset, so this is what is scrolled into view.
fn place_key(key: &str, i: usize) -> String {
    format!("{key}-at-{i}")
}

impl<S: 'static> Tabs<S> {
    fn build_document(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let n = self.tabs.len();
        let k = self.key.clone();
        let selected = self.selected.min(n.saturating_sub(1));
        let surface = self.surface.unwrap_or(t.c.surface.bg);
        let fill = self.strip_fill.unwrap_or_else(|| if t.dark { rune_ui_style::mix(surface, t.c.page.bg, 0.5) } else { rune_ui_style::mix(surface, t.ink(), 0.04) });
        let (state, access) = match self.overflow.clone() {
            Some((st, a)) => (st, Some(a)),
            None => (TabsState::default(), None),
        };
        // Until the strip is measured the tabs share the row; after, each is moved to its own place.
        let placed = access.is_some() && state.width > 0.0 && n > 0;
        let (min_tab, max_tab) = (self.min_tab, self.max_tab);
        let hold = state.hold.filter(|(_, was)| n < *was).map(|(w, _)| w);
        let fit = document_share(n, state.width, self.actions.is_some(), min_tab, max_tab, hold);
        let w = fit.tab;
        let scrolls = placed && fit.scrolls();
        let dragging = state.drag.filter(|(from, dx)| dx.abs() >= 4.0 && *from < n);
        let widths = vec![w; n];
        let target = dragging.map(|(from, dx)| (from, reorder::drop_index_widths(from, dx, &widths, GAP)));
        // How a tab gets to another place: aside for a dragged one, at once when it has just been let go, else with the chip.
        let steps = if dragging.is_some() {
            document_ease(t, 0.15)
        } else if state.dropped {
            Anim::INSTANT
        } else {
            document_ease(t, 0.34)
        };
        let scroll_key = format!("{k}-scroll");

        let change = self.change.clone();
        let close_all = self.close.clone();
        // A close by the pointer holds the tabs' width.
        let holding = |close: Choose<S>| -> Choose<S> {
            match access.clone() {
                Some(a) => std::rc::Rc::new(move |s: &mut S, i: usize| {
                    let st = a(s);
                    if st.over {
                        st.hold = Some((w, n));
                    }
                    close(s, i);
                }),
                None => close,
            }
        };
        let close_pointer = close_all.clone().map(&holding);
        let middle = self.middle.clone().map(&holding).or_else(|| close_pointer.clone());
        let context = self.context.clone();
        let moved = self.moved.clone();
        let activation = self.activation;
        let mut listed: Vec<(usize, String, Option<El>)> = Vec::new();
        let mut hidden: Vec<usize> = Vec::new();
        let mut cells: Vec<El> = Vec::new();
        // A tab drawn as under the pointer (`state`), for a picture of it.
        let pinned = self.pinned.and_then(|(at, s)| (s == State::Hover).then_some(at));
        for (i, tab) in self.tabs.into_iter().enumerate() {
            let on = i == selected;
            let lit = pinned == Some(i);
            if scrolls {
                listed.push((i, tab.label.clone(), tab.leading.clone()));
                let x = fit.left(i) - state.scrolled.get();
                if !on && !tab.keep && (x < -0.5 || x + w > fit.view + 0.5) {
                    hidden.push(i);
                }
            }
            let ink = if on { t.ink() } else { t.ink_muted() };
            let name = tab.name.clone().unwrap_or_else(|| tab.label.clone());
            let mut cell = row().key(tab_key(&k, i)).role("tab").label(name.clone()).focus_selected(on).focusable(true).tab_index(if on { 0 } else { -1 }).position_in_set(i + 1, n);
            cell = cell.h(CHIP_H).pb(CHIP_H - TAB_H).pl(10.0).pr(PARTS).gap(PARTS).center_y().radius(t.radius.md).round_as(t).focus_ring(t.control.ring, -t.control.ring, t.c.ring);
            cell = if placed { cell.w(w).absolute(0.0, 0.0).frame_motion(steps) } else { cell.w(max_tab).min_w(min_tab).max_w(max_tab).shrink() };
            cell = cell.hover_group();
            cell = if t.reduced_motion { cell.hover_motion(Anim::INSTANT, Anim::INSTANT) } else { cell.hover_motion(Curve::tween(0.12, Easing::EASE_OUT), Curve::tween(0.2, Easing::EASE_OUT)) };
            if on && !placed {
                cell = cell.corners([CHIP_R, CHIP_R, 0.0, 0.0]).fill(surface);
            }
            if !on && dragging.is_none() {
                let color = surface.alpha(if t.dark { FAINT.1 } else { FAINT.0 });
                let shape = if placed { ghost(w, color) } else { loose_ghost(color) };
                let shape = shape.key(format!("{}-hover", tab_key(&k, i))).group_opacity(if lit { 1.0 } else { 0.0 }, 1.0);
                cell = cell.child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).child(shape).a11y_hidden());
            }
            if let Some(h) = &tab.hint
                && !on
            {
                cell = cell.help(h.clone());
            }
            if let Some(l) = tab.leading {
                cell = cell.child(el().size(12.0, 12.0).a11y_hidden().child(l));
            }
            // A kept tab shows its trailing (a pin) always and has no x.
            let closable = close_all.is_some() && !tab.keep;
            let trailing = tab.trailing.filter(|_| tab.keep || (!on && !lit));
            // At rest a tab's words use the close button's room, when nothing else is in it.
            let spare = if closable && !on && !lit && trailing.is_none() { SLOT + PARTS } else { 0.0 };
            cell = cell.child(words(t, &tab.label, on, ink, spare));
            if closable || trailing.is_some() {
                let mut slot = el().key(format!("{}-slot", tab_key(&k, i))).size(SLOT, SLOT).a11y_hidden();
                if let Some(tr) = trailing {
                    let tr = el().absolute(0.0, 0.0).size(SLOT, SLOT).child(row().size(SLOT, SLOT).center().child(tr));
                    slot = slot.child(if closable { tr.group_opacity(1.0, 0.0) } else { tr });
                }
                if closable && let Some(f) = close_pointer.clone() {
                    let mut x = close_x(t, &k, i, &name, f);
                    if !on && !lit {
                        x = x.group_opacity(0.0, 1.0);
                    }
                    slot = slot.child(x);
                }
                cell = cell.child(slot);
            }
            if let Some(a) = access.clone() {
                cell = cell.on_layout(move |s: &mut S, r: [f32; 4]| {
                    let st = a(s);
                    if st.widths.len() < n {
                        st.widths.resize(n, 0.0);
                    }
                    if st.lefts.len() < n {
                        st.lefts.resize(n, 0.0);
                    }
                    if (st.widths[i] - r[2]).abs() > 0.5 {
                        st.widths[i] = r[2];
                    }
                    if (st.lefts[i] - r[0]).abs() > 0.5 {
                        st.lefts[i] = r[0];
                    }
                });
            }
            if let Some(f) = change.clone() {
                cell = cell.on_press(move |s: &mut S| f(s, i));
            }
            if let Some(f) = context.clone() {
                cell = cell.on_secondary_press(move |s: &mut S, p: rune::PointerPress, _: &mut Tx| f(s, i, p.x, p.y));
            }
            if let Some(f) = middle.clone() {
                cell = cell.on_middle_press(move |s: &mut S, _: &mut Tx| f(s, i));
            }
            // Dragging: the tab follows the pointer on its own place, the others slide aside; Up asks for the move.
            if let (Some(f), Some(a)) = (moved.clone(), access.clone()) {
                let drop_widths = widths.clone();
                cell = cell.on_drag(move |s: &mut S, d: &mut rune::Drag, tx: &mut Tx| {
                    let st = a(s);
                    match d.phase {
                        Phase::Down => st.dropped = false,
                        Phase::Move => {
                            if !d.cancelled() && (d.dx.abs() >= 4.0 || st.drag.is_some()) {
                                st.drag = Some((i, d.dx));
                                // A drag changes things at once unless it asks: the others slide aside (the dragged one has no motion).
                                tx.animated();
                            }
                        }
                        Phase::Up => {
                            let was = st.drag.take();
                            if !d.cancelled() && was.is_some() {
                                st.dropped = true;
                                let to = reorder::drop_index_widths(i, d.dx, &drop_widths, GAP);
                                if to != i {
                                    f(s, i, to);
                                }
                            }
                        }
                    }
                });
            }
            let mut x = if placed { fit.left(i) } else { 0.0 };
            let mut motion = steps;
            let carried = matches!(target, Some((from, _)) if from == i);
            if let (Some((_, dx)), Some((from, to))) = (dragging, target) {
                if carried {
                    x += dx;
                    motion = Anim::INSTANT;
                } else if from < i && i <= to {
                    x -= w + GAP;
                } else if to <= i && i < from {
                    x += w + GAP;
                }
                // The chosen tab has no chip while a tab is dragged: it wears the fill.
                if on && !carried && placed {
                    cell = cell.corners([CHIP_R, CHIP_R, 0.0, 0.0]).fill(surface);
                }
            }
            if placed || dragging.is_some() {
                cell = cell.offset(x, 0.0).offset_motion(motion);
            }
            if carried {
                cell = paint(cell.raise(), &rune_ui_style::Recipe::new().fill(surface).shadows(&t.elevation.md));
            }
            let (k2, scroll2, close, choose, moved2) = (k.clone(), scroll_key.clone(), close_all.clone(), change.clone(), moved.clone());
            cell = cell.on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                let w = matches!(&ev.key, Key::Text(w) if w.eq_ignore_ascii_case("w"));
                if (ev.mods.cmd && !ev.mods.alt && w) || (!ev.mods.cmd && !ev.mods.alt && !ev.mods.ctrl && matches!(ev.key, Key::Delete | Key::Backspace)) {
                    return match &close {
                        Some(c) => {
                            c(s, i);
                            true
                        }
                        None => false,
                    };
                }
                let go = |tx: &mut Tx, to: usize| {
                    tx.focus(tab_key(&k2, to), true);
                    tx.scroll_into_view_in(scroll2.clone(), place_key(&k2, to));
                };
                if let Some(f) = &moved2
                    && let Some(to) = reorder::key_target_x(ev, i, n)
                {
                    f(s, i, to);
                    go(tx, to);
                    return true;
                }
                if ev.mods.cmd || ev.mods.alt || ev.mods.ctrl {
                    return false;
                }
                let to = match ev.key {
                    Key::Right => (i + 1) % n,
                    Key::Left => (i + n - 1) % n,
                    Key::Home => 0,
                    Key::End => n - 1,
                    Key::Enter | Key::Text(_) if activation == Activation::Manual && (matches!(ev.key, Key::Enter) || matches!(&ev.key, Key::Text(w) if w == " ")) => {
                        if let Some(f) = &choose {
                            f(s, i);
                        }
                        return true;
                    }
                    _ => return false,
                };
                if activation == Activation::Automatic
                    && let Some(f) = &choose
                {
                    f(s, to);
                }
                go(tx, to);
                true
            });
            cells.push(cell);
        }

        let mut strip = row().key(k.clone()).role("tablist").label(self.name.clone()).w_full().h(STRIP_H).min_w(0.0).pt(4.0).items_start();
        // The strip asks for the room its tabs would take at their widest, whatever they are given: asking for what it last gave them, it
        // would close up on itself in a parent that is as wide as its content.
        let actions_w = if self.actions.is_some() { ACTIONS_W } else { 0.0 };
        let wanted = document_share(n, 0.0, false, min_tab, max_tab, None).all + actions_w;
        let mut band = row().key(format!("{k}-band")).w(wanted).h(CHIP_H).min_w(0.0).shrink().items_start();
        strip = if placed { strip.px(PAD - FOOT) } else { strip.px(PAD).gap(GAP) };
        if !self.bare {
            strip = strip.fill(fill).border_sides([0.0, 0.0, 1.0, 0.0], t.c.line);
        }
        if placed {
            let mut lane = el().key(format!("{k}-lane")).size(fit.all, CHIP_H);
            if dragging.is_none() {
                let chip = el()
                    .key(format!("{k}-chip"))
                    .absolute(0.0, 0.0)
                    .size(w, CHIP_H)
                    .corners([CHIP_R, CHIP_R, 0.0, 0.0])
                    .fill(surface)
                    .offset(fit.left(selected), 0.0)
                    .offset_motion(document_ease(t, 0.34))
                    .frame_motion(steps)
                    .a11y_hidden()
                    .child(curl(true, surface).absolute(-FOOT, CHIP_H - FOOT))
                    .child(curl(false, surface).absolute(w, CHIP_H - FOOT));
                lane = lane.child(chip);
            }
            lane = lane.children(cells);
            if scrolls {
                lane = lane.children((0..n).map(|i| el().key(place_key(&k, i)).absolute(fit.left(i), 0.0).size(w, 1.0).a11y_hidden()));
                // Another tab chosen, or this one elsewhere: it comes into view. Scrolling by hand mounts nothing, so it is left as it is.
                let here = format!("{k}-here-{selected}-{n}-{}", fit.view as i32);
                let (scope, place) = (scroll_key.clone(), place_key(&k, selected));
                lane = lane.child(el().key(here).absolute(0.0, 0.0).size(0.0, 0.0).a11y_hidden().on_mount(move |_: &mut S, tx: &mut Tx| tx.scroll_into_view_in(scope.clone(), place.clone())));
            }
            let mut view = row().key(scroll_key.clone()).w(fit.view).h(CHIP_H).min_w(0.0).shrink().frame_motion(steps);
            if scrolls {
                let (seen, at, key) = (state.scrolled.clone(), state.scrolled.clone(), scroll_key.clone());
                view = view
                    .scroll_x()
                    .scroll_edge_fade(FADE)
                    .scroll_margin(FADE)
                    .on_scroll_offset(move |p: rune::ScrollPos| seen.set(p.offset[0]))
                    .on_wheel(move |_: &mut S, e: rune::WheelEvent, tx: &mut Tx| wheel(tx, &key, at.get(), e));
            }
            band = band.child(view.child(lane));
        } else {
            strip = strip.children(cells);
        }
        if scrolls && let Some(access) = access.clone() {
            let name = self.more_name.clone().unwrap_or_else(|| "All {} open tabs".to_owned());
            let here = (scroll_key.clone(), k.clone());
            let close_hidden = self.close_hidden.clone().filter(|_| !hidden.is_empty());
            let more = doc_more(t, &k, More { tabs: listed, selected, hidden, open: state.more_open, access, change: change.clone(), close_hidden, name, here }, layer);
            band = band.child(row().key(format!("{k}-end")).w(MORE_W).h(TAB_H).center().frame_motion(steps).child(more));
        }
        let actions = self.actions.map(|a| row().key(format!("{k}-actions")).h(TAB_H).center_y().frame_motion(steps).child(a));
        if placed {
            if let Some(a) = actions {
                band = band.child(a);
            }
            strip = strip.child(band);
        } else if let Some(a) = actions {
            strip = strip.child(a);
        }
        if let Some(a) = access {
            let a2 = a.clone();
            strip = strip
                .on_layout(move |s: &mut S, r: [f32; 4]| {
                    let st = a(s);
                    if (st.width - r[2]).abs() > 0.5 {
                        st.width = r[2];
                    }
                    if (st.origin - r[0]).abs() > 0.5 {
                        st.origin = r[0];
                    }
                })
                .on_hover_change(move |s: &mut S, over: bool, _: &mut Tx| {
                    let st = a2(s);
                    st.over = over;
                    if !over {
                        st.hold = None;
                        st.dropped = false;
                    }
                });
        }
        match self.content {
            Some(c) => {
                let panel = col().key(format!("{k}-panel")).role("tabpanel").labelled_by(tab_key(&k, selected)).w_full().child(c);
                col().w_full().child(strip).child(panel)
            }
            None => strip,
        }
    }
}

/// A Document tab's close button: 20 points, a faint close mark, named "Close <tab>", out of the Tab order.
fn close_x<S: 'static>(t: &Theme, key: &str, i: usize, label: &str, close: Choose<S>) -> El {
    let ckey = format!("{}-close", tab_key(key, i));
    let f: Press<S> = press(move |s: &mut S| close(s, i));
    let g = f.clone();
    let mut b = row().key(ckey.clone()).role("button").label(format!("Close {label}")).help(format!("Close {label}")).focusable(true).tab_index(-1).size(SLOT, SLOT).center().radius(6.0).round_as(t);
    b = paint_state(b, &t.mat.ghost, States::default()).child(glyph(&icons::CLOSE, t.control.icon_sm, t.ink_muted()));
    hit_area(&ckey, b.on_press(move |s: &mut S| g(s)), 3.0, 0.0, Some(f))
}

/// What the button listing a Document strip's tabs is built from.
struct More<S: 'static> {
    tabs: Vec<(usize, String, Option<El>)>,
    selected: usize,
    /// Those not seen whole, for "Close all hidden".
    hidden: Vec<usize>,
    open: bool,
    access: StateAccess<S>,
    change: Option<Choose<S>>,
    close_hidden: Option<Many<S>>,
    name: String,
    /// The strip's scrolling part and its key, to bring a chosen tab into view.
    here: (String, String),
}

/// The button at the end of a Document strip that scrolls (a chevron and the count of tabs) and its menu: a row for each, the chosen
/// one ticked, then "Close all hidden".
fn doc_more<S: 'static>(t: &Theme, key: &str, m: More<S>, layer: &mut Vec<El>) -> El {
    let More { tabs, selected, hidden, open, access, change, close_hidden, name, here } = m;
    let more = format!("{key}-more");
    let acc = access.clone();
    let toggle = press(move |s: &mut S| {
        let st = acc(s);
        st.more_open = !st.more_open;
    });
    let n = tabs.len();
    let label = name.replace("{}", &n.to_string());
    let mut face = row().key(more.clone()).role("button").label(label.clone()).help(label).expanded(open).focusable(true).h(TAB_H).px(8.0).gap(2.0).center().radius(t.radius.md).round_as(t);
    face = paint_state(face, &t.mat.ghost, States { selected: open, ..States::default() })
        .child(glyph(&icons::CHEVRON_DOWN, t.control.icon_sm, t.ink_muted()))
        .child(text(n.to_string()).font(tabular(t.ty.xs)).color(t.ink_muted()).a11y_hidden());
    let f = toggle.clone();
    face = face.on_press(move |s: &mut S| f(s));
    let anchor = row().key(format!("{more}-anchor")).child(face);
    if open {
        let acc = access.clone();
        let shut = press(move |s: &mut S| acc(s).more_open = false);
        let mut popup = Popup::<S>::new(more.clone(), "menu", "Open threads");
        for (i, label, lead) in tabs {
            let mut r = Row::new(label).key(format!("{more}-{i}")).checked(i == selected);
            if let Some(l) = lead {
                r = r.image(l);
            }
            if let Some(f) = change.clone() {
                let acc = access.clone();
                r = r.on_select(move |s: &mut S| {
                    acc(s).more_open = false;
                    f(s, i);
                });
                // Also when it was the chosen one already and had been scrolled away.
                let (scope, place) = (here.0.clone(), place_key(&here.1, i));
                r = r.on_select_tx(move |_: &mut S, tx: &mut Tx| tx.scroll_into_view_in(scope.clone(), place.clone()));
            }
            popup.entries.push(Entry::Row(r));
        }
        if let Some(f) = close_hidden {
            let acc = access.clone();
            popup.entries.push(Entry::Row(Row::new("Close all hidden").key(format!("{more}-close-hidden")).on_select(move |s: &mut S| {
                acc(s).more_open = false;
                f(s, hidden.clone());
            })));
        }
        let surface = popup.surface(t, shut.clone());
        let at = format!("{more}-anchor");
        mount(t, layer, surface, Mount { key: &more, anchor: &at, side: Side::Bottom, return_to: &more }, shut);
    }
    anchor
}

/// A tab's close button: its own 18 point target, a faint close mark, named "Close <tab>". Out of the Tab order (Cmd+W on the tab
/// closes it from the keys); drawn only while the tab is chosen or under the pointer or focus.
fn close_button<S: 'static>(t: &Theme, key: &str, i: usize, label: &str, shown: bool, close: Choose<S>) -> El {
    let ckey = format!("{}-close", tab_key(key, i));
    let f: Press<S> = press(move |s: &mut S| close(s, i));
    let g = f.clone();
    let mut b = row().key(ckey.clone()).role("button").label(format!("Close {label}")).help(format!("Close {label}")).focusable(true).tab_index(-1).size(18.0, 18.0).center().radius(t.radius.sm).round_as(t);
    b = paint_state(b, &t.mat.ghost, States::default()).child(glyph(&icons::CLOSE, t.control.icon_sm, t.ink_muted()));
    if !shown {
        b = b.group_opacity(0.0, 1.0);
    }
    let b = b.on_press(move |s: &mut S| g(s));
    hit_area(&ckey, b, 3.0, 0.0, Some(f))
}

type Hidden = (usize, String, Option<&'static Icon>);

/// The "More tabs" button at the strip's end and, while open, its menu: a row per hidden tab that chooses it.
fn more_menu<S: 'static>(t: &Theme, key: &str, hidden: &[Hidden], open: bool, access: StateAccess<S>, change: Option<Choose<S>>, layer: &mut Vec<El>) -> El {
    let more = format!("{key}-more");
    let h = t.control.md;
    let acc = access.clone();
    let toggle = press(move |s: &mut S| {
        let st = acc(s);
        st.more_open = !st.more_open;
    });
    let mut face = row().key(more.clone()).role("button").label(format!("More tabs, {} hidden", hidden.len())).help("More tabs").expanded(open).focusable(true).size(h, h).center().radius(Radius::fit(t.radius.md, h)).round_as(t);
    face = paint_state(face, &t.mat.ghost, States { selected: open, ..States::default() }).child(glyph(&icons::CHEVRONS_RIGHT, t.control.icon, t.ink_muted()));
    let f = toggle.clone();
    face = face.on_press(move |s: &mut S| f(s));
    let slop = t.control.slop(h);
    let anchor = row().key(format!("{more}-anchor")).child(hit_area(&more, face, slop.min(t.space.at(0.5)), slop, Some(toggle)));
    if open {
        let acc = access.clone();
        let shut = press(move |s: &mut S| acc(s).more_open = false);
        let mut popup = Popup::<S>::new(more.clone(), "menu", "More tabs");
        for (i, label, icon) in hidden {
            let mut r = Row::new(label.clone()).key(format!("{more}-{i}"));
            if let Some(ic) = icon {
                r = r.icon(ic);
            }
            if let Some(f) = change.clone() {
                let (i, acc) = (*i, access.clone());
                r = r.on_select(move |s: &mut S| {
                    acc(s).more_open = false;
                    f(s, i);
                });
            }
            popup.entries.push(Entry::Row(r));
        }
        let surface = popup.surface(t, shut.clone());
        let at = format!("{more}-anchor");
        mount(t, layer, surface, Mount { key: &more, anchor: &at, side: Side::Bottom, return_to: &more }, shut);
    }
    anchor
}
