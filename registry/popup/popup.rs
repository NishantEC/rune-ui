//! rune-ui registry: popup 0.15.0 The floating list that Select, DropdownMenu and ContextMenu open (and Combobox's rows): drawn by
//! rune-ui on Rune's core behaviour, not rune-kit's list. `rune-ui add` brings it with them.
//!
//! * **Placement**: anchored under its trigger with a 4 point gap, sharing the trigger's left edge and at least its width; it is as
//!   tall as its rows (no fixed cap; `max_h` is only for a cap the caller chose), flips above when there is more room there, and is
//!   never taller than the window leaves it, scrolling inside past that (`El::anchored_fit`).
//! * **Look**: the floating material at the large radius; rows inset 4 points from its edge at the concentric radius; the highlight is
//!   a filled row that follows both the pointer and the keys (`El::focus_highlight`); the current choice has a check and is focused
//!   (so scrolled into view) on open; disabled rows are faint and skipped; sections have labels and separators; shortcuts sit right;
//!   destructive rows are tinted. Every row says its place (`2 of 5`), a listbox's current option says it is selected, and the open
//!   surface is named after the list. A row can lead with a picture or element of your own (`Row::image`) in place of its icon; its
//!   shortcut is drawn in the theme's keycap style (`Theme::keycap`).
//! * **Keys**: Up and Down move and wrap, Home and End jump (`El::focus_group` on a listbox or menu), Return and Space choose, a typed
//!   letter jumps to the next row starting with it, Escape closes (`El::modal`) and Tab closes, focus going back to the trigger
//!   (`El::focus_return`). A press outside closes it (`rune_kit::scrim`); one on a separator or a disabled row does nothing.
//! * **A list beside a row** (`Row::rows` with `Popup::beside`): the row ends in a chevron. Resting on it, a press, Right, Return or
//!   Space opens its rows at its side (the other side when there is no room), one at a time and one level deep; Left or Escape goes
//!   back to the row and leaves the list open. The way there may cross other rows: while the pointer goes on towards the list (the
//!   triangle from where it was to the list's near corners) they leave it open, however slow the hand; one that stops there gets the
//!   other row after a moment.
//! * **The same in place** (`Popup::in_place`, for a finger): a press on the row slides its rows into the list's place, under a row
//!   that leads back; Left and Escape lead back too.
//! * **Motion** (the values are in `Motion`): in from `pop_scale` and transparent, growing from the trigger's side, over `POP_MS`
//!   milliseconds, out in `EXIT_RATIO` of it; when the theme says Reduce Motion (`Theme::reduced_motion`) a plain fade of one `tick`.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use rune::{Align, El, Icon, Key, KeyEvent, Side, Transition, Tx, Vec2, col, el, row, text};
use rune_kit::headless::{MenuAimConfig, MenuAimTracker};
use rune_ui_style::{Motion, Radius, weight};

use super::base::{Press, Shape, Theme, bar, glyph, paint, press};
use super::icons;

/// What choosing a row does when it needs the window's transaction (the clipboard, a file shown in the file manager).
pub type PressTx<S> = Rc<dyn Fn(&mut S, &mut Tx)>;
/// Keeps which row has its list open.
pub type SetBeside<S> = Rc<dyn Fn(&mut S, Option<String>)>;

/// The row whose list is open, what it is called, its rows, and what keeps which is open.
type OpenRows<S> = (String, String, Vec<Entry<S>>, SetBeside<S>);

/// How long the pointer rests on a row before its list opens, or before the open one of another row closes.
pub const REST: Duration = Duration::from_millis(160);
/// On its way to a list beside it the pointer may stand still this long before another row takes over.
const PATIENCE: Duration = Duration::from_millis(450);
/// And may be on its way this long in all: no hand is slower.
const LONGEST_WAY: Duration = Duration::from_secs(60);
/// The triangle's corners stand this far beyond those of the list.
const SLACK: f32 = 12.0;

/// Where the lists are and how the pointer moves among them: one for a window.
struct Aim(MenuAimTracker);

fn aim() -> Rc<RefCell<Aim>> {
    rune::runtime_slot(|| Aim(MenuAimTracker::with_config(MenuAimConfig::new().rest_timeout(PATIENCE).max_stall(LONGEST_WAY).corner_tolerance(SLACK))), None)
}

/// Tells [`Aim`] where the list keyed `list` stands and how the pointer moves in it. `from` is the list it opened beside.
fn aimed(e: El, aim: &Rc<RefCell<Aim>>, list: &str, from: Option<&str>) -> El {
    let (stands, moves) = (aim.clone(), aim.clone());
    let (at, key, from) = (list.to_owned(), list.to_owned(), from.map(str::to_owned));
    e.on_layout_any(move |rect, tx| {
        stands.borrow_mut().0.record_layout(&at, rect);
        tx.live_only();
    })
    .on_pointer_move_any(move |p, tx| {
        moves.borrow_mut().0.record_pointer_move(&key, from.as_deref(), [p.window_x, p.window_y], tx.clock());
        tx.live_only();
    })
}

/// One row.
pub struct Row<S: 'static> {
    pub key: Option<String>,
    pub label: String,
    pub icon: Option<&'static Icon>,
    /// A leading picture or element in place of the icon (a portrait, a swatch, a file icon): built at the size you want, centred
    /// in the icon's column, hidden from assistive technology (the row's label names it).
    pub image: Option<Box<El>>,
    pub shortcut: Option<String>,
    pub description: Option<String>,
    /// What the row does, as a tooltip and to assistive technology; not drawn (the row stays one line).
    pub hint: Option<String>,
    /// Quiet words at the row's right, before the check (a value, a count, a cost); drawn, not a key.
    pub trailing: Option<String>,
    pub checked: Option<bool>,
    pub disabled: bool,
    pub danger: bool,
    pub press: Option<Press<S>>,
    /// Runs after `press`.
    pub press_tx: Option<PressTx<S>>,
    /// The rows it opens beside it, in place of choosing.
    pub rows: Option<Vec<Entry<S>>>,
}

impl<S: 'static> Row<S> {
    pub fn new(label: impl Into<String>) -> Row<S> {
        Row { key: None, label: label.into(), icon: None, image: None, shortcut: None, description: None, hint: None, trailing: None, checked: None, disabled: false, danger: false, press: None, press_tx: None, rows: None }
    }

    /// Its own key (otherwise `<list>-item<N>`).
    pub fn key(mut self, k: impl Into<String>) -> Self {
        self.key = Some(k.into());
        self
    }

    pub fn icon(mut self, i: &'static Icon) -> Self {
        self.icon = Some(i);
        self
    }

    /// A leading picture or element (a portrait, a colour swatch) in place of an icon. It sits in a column as wide as an icon's,
    /// or as wide as it is when larger, and the row grows to hold it.
    pub fn image(mut self, e: El) -> Self {
        self.image = Some(Box::new(e));
        self
    }

    /// The keys that do the same, at the row's right.
    pub fn shortcut(mut self, k: impl Into<String>) -> Self {
        self.shortcut = Some(k.into());
        self
    }

    /// A quiet second line.
    pub fn description(mut self, d: impl Into<String>) -> Self {
        self.description = Some(d.into());
        self
    }

    /// What the row does, said on hover and to assistive technology, without a second line: for compact menus whose rows are one
    /// line each.
    pub fn hint(mut self, h: impl Into<String>) -> Self {
        self.hint = Some(h.into());
        self
    }

    /// Quiet words at the right, before the check: a value or a cost, never keys (use `shortcut` for keys).
    pub fn trailing(mut self, w: impl Into<String>) -> Self {
        self.trailing = Some(w.into());
        self
    }

    /// A check at the right while on (a menu's checkbox item, a list's current choice).
    pub fn checked(mut self, on: bool) -> Self {
        self.checked = Some(on);
        self
    }

    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }

    /// Tinted: for what cannot be taken back.
    pub fn danger(mut self, on: bool) -> Self {
        self.danger = on;
        self
    }

    /// What choosing it does (the list closes after).
    pub fn on_select(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(press(f));
        self
    }

    /// [`Row::on_select`] with the window's transaction.
    pub fn on_select_tx(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.press_tx = Some(Rc::new(f));
        self
    }

    /// Opens these rows beside it. The list it stands in needs [`Popup::beside`], and the row a key of its own ([`Row::key`]).
    pub fn rows(mut self, rows: Vec<Entry<S>>) -> Self {
        self.rows = Some(rows);
        self
    }
}

/// A row, a separator, or a section label.
pub enum Entry<S: 'static> {
    Row(Row<S>),
    Separator,
    Label(String),
}

/// The list's inner padding: rows sit this far in, at the list radius minus it.
pub const INSET: f32 = 4.0;

/// The widest a list gets for its rows' words; longer ones are cut.
const WIDEST: f32 = 360.0;
/// How far the rows that take a list's place slide in from.
const SLIDE: f32 = 24.0;

/// Paints a row: `highlight` pins the highlight (a combobox's keyboard row, a picture); live rows highlight under the pointer and keys.
pub fn paint_row<S: 'static>(t: &Theme, r: &Row<S>, key: String, highlight: Option<bool>) -> El {
    let radius = Radius::inner(t.radius.lg, INSET);
    let ink = if r.disabled { t.ink_faint() } else if r.danger { t.c.danger.fg } else { t.ink() };
    let wash = if r.danger { t.c.danger.bg } else { t.c.selected };
    let mut e = row().key(key).label(r.label.clone()).min_h(t.metrics.row).px(t.metrics.pad_md - INSET).gap(t.metrics.gap).center_y().radius(radius).round_as(t);
    e = match highlight {
        Some(true) => e.fill(wash),
        Some(false) => e.hover(wash),
        None if !r.disabled => e.focus_highlight(wash),
        None => e,
    };
    // What leads takes the room its words ask for, up to the list's width, and the rest stands at the far end.
    let mut lead = row().shrink().gap(t.metrics.gap).center_y();
    if let Some(img) = &r.image {
        lead = lead.child(row().min_w(t.control.icon).center().a11y_hidden().child((**img).clone()));
    } else if let Some(i) = r.icon {
        lead = lead.child(glyph(i, t.control.icon, if r.disabled || r.danger { ink } else { t.ink_muted() }));
    }
    let mut words = col().shrink().gap(1.0).child(text(r.label.clone()).font(t.ty.base).color(ink).truncate().a11y_hidden());
    if let Some(d) = &r.description {
        words = words.child(text(d.clone()).font(t.ty.sm).color(t.ink_faint()).truncate().a11y_hidden());
        e = e.py(t.space.at(1.5)).description(d.clone());
    }
    if let Some(h) = r.hint.as_ref().filter(|_| r.description.is_none()) {
        e = e.description(h.clone()).help(h.clone());
    }
    let mut end = Vec::new();
    if let Some(w) = &r.trailing {
        end.push(text(w.clone()).font(t.ty.sm).color(t.ink_faint()).a11y_hidden());
    }
    if let Some(k) = &r.shortcut {
        end.push(text(k.clone()).font(weight(t.keycap, t.ty.regular)).color(t.ink_faint()).a11y_hidden());
        e = e.shortcut_hint(k.clone());
    }
    match r.checked {
        Some(true) => end.push(glyph(&icons::CHECK, t.control.icon, ink)),
        Some(false) => end.push(el().size(t.control.icon, t.control.icon)),
        None => {}
    }
    if r.rows.is_some() {
        end.push(glyph(&icons::CHEVRON_RIGHT, t.control.icon, t.ink_faint()));
    }
    e = e.justify_between().child(lead.child(words));
    if !end.is_empty() {
        e = e.child(row().gap(t.metrics.gap).center_y().children(end));
    }
    if r.disabled {
        e = e.disabled(true);
    }
    e
}

/// A floating list.
pub struct Popup<S: 'static> {
    pub key: String,
    /// `"listbox"` (rows are options) or `"menu"` (rows are menu items).
    pub role: &'static str,
    pub name: String,
    pub entries: Vec<Entry<S>>,
    pub min_w: f32,
    /// A cap you chose. `None` (the default): as tall as its rows, limited only by the room the window leaves on the side it opens
    /// (`El::anchored_fit` flips it to the side with more room and scrolls inside past that).
    pub max_h: Option<f32>,
    /// Rows of 26 points and words one step down, whatever the window's density (`Theme::dense`): for a list over a dense part of a window.
    pub dense: bool,
    /// The key of the row whose list is open beside it, and what keeps that ([`Popup::beside`]).
    pub beside: Option<(Option<String>, SetBeside<S>)>,
    /// A row's list takes this list's place instead of opening beside it: for a finger, which has no room at the side and no pointer
    /// that rests. It needs [`Popup::beside`] as well.
    pub in_place: bool,
}

impl<S: 'static> Popup<S> {
    pub fn new(key: impl Into<String>, role: &'static str, name: impl Into<String>) -> Popup<S> {
        Popup { key: key.into(), role, name: name.into(), entries: Vec::new(), min_w: 160.0, max_h: None, dense: false, beside: None, in_place: false }
    }

    /// Rows here open lists of their own ([`Row::rows`]): `open` is the key of the row whose list shows, and `set` keeps another (none:
    /// it closes). Keep it where the list's own openness is kept, so both are gone together.
    pub fn beside(mut self, open: Option<String>, set: impl Fn(&mut S, Option<String>) + 'static) -> Self {
        self.beside = Some((open, Rc::new(set)));
        self
    }

    /// The surface alone (`close` runs after a row is chosen and on Tab).
    pub fn surface(self, t: &Theme, close: Press<S>) -> El {
        let dense = self.dense.then(|| t.dense());
        // The lists beside its rows are drawn with it too.
        let t = dense.as_ref().unwrap_or(t);
        let option = self.role == "listbox";
        let (in_place, mut entries, mut beside) = (self.in_place, self.entries, self.beside);
        // The row whose list has taken this one's place, its words, and what keeps that.
        let mut within: Option<(String, String, SetBeside<S>)> = None;
        if in_place
            && let Some((Some(open), set)) = &beside
            && let Some(at) = entries.iter().position(|e| matches!(e, Entry::Row(r) if r.rows.is_some() && !r.disabled && r.key.as_ref() == Some(open)))
            && let Entry::Row(r) = entries.swap_remove(at)
        {
            within = Some((open.clone(), r.label, set.clone()));
            entries = r.rows.unwrap_or_default();
            // One level deep, as beside.
            beside = None;
        }
        let mut rows = col().key("rows").w_full().gap(1.0);
        let mut targets: Vec<(String, String)> = Vec::new();
        let mut i = 0;
        // Each row's place among the rows (labels and separators do not count), for assistive technology.
        let total = entries.iter().filter(|e| matches!(e, Entry::Row(_))).count();
        let mut place = 0;
        let mut open_rows: Option<OpenRows<S>> = None;
        // Lists beside rows: the triangle's state, and the key of the one that is open.
        let aim = beside.as_ref().filter(|_| !in_place).map(|(open, _)| (aim(), open.as_ref().map(|row| format!("{row}-rows"))));
        if let Some((aim, open)) = &aim {
            aim.borrow_mut().0.sync_open_submenu(&self.key, open.as_deref());
        }
        if let Some((row_key, name, set)) = &within {
            let (to, set) = (row_key.clone(), set.clone());
            let back = paint_row(t, &Row::<S>::new(name.clone()).icon(&icons::CHEVRON_LEFT), format!("{row_key}-back"), None)
                .role("menuitem")
                .label("Back")
                .description(name.clone())
                .focusable(true)
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    set(s, None);
                    tx.focus_when_shown(to.clone(), false);
                });
            rows = rows.child(back).child(el().key("back-rule").h(1.0).my(INSET).mx(-INSET).fill(t.c.line).a11y_hidden());
        }
        for entry in entries {
            i += 1;
            match entry {
                Entry::Separator => rows = rows.child(el().key(format!("sep{i}")).h(1.0).my(INSET).mx(-INSET).fill(t.c.line).a11y_hidden()),
                Entry::Label(l) => rows = rows.child(row().key(format!("label{i}")).h(t.metrics.row - 8.0).px(t.metrics.pad_md - INSET).center_y().child(text(l).font(weight(t.ty.xs, t.ty.medium)).color(t.ink_faint()))),
                Entry::Row(mut r) => {
                    let key = r.key.clone().unwrap_or_else(|| format!("{}-item{i}", self.key));
                    let current = r.checked == Some(true);
                    place += 1;
                    let beside = beside.clone();
                    let mine = beside.as_ref().filter(|_| r.rows.is_some() && !r.disabled);
                    let open = mine.is_some_and(|(o, _)| o.as_deref() == Some(key.as_str()));
                    let mut e = paint_row(t, &r, key.clone(), None).role(if option { "option" } else if r.checked.is_some() { "menuitemcheckbox" } else { "menuitem" }).position_in_set(place, total);
                    if let Some(c) = r.checked {
                        e = e.checked(c);
                    }
                    if !r.disabled {
                        targets.push((key.clone(), r.label.to_lowercase()));
                        e = e.focusable(true).focus_selected(current);
                        if current {
                            e = e.autofocus();
                        }
                        e = match mine {
                            Some((_, set)) if in_place => opens_within(e, &key, set.clone()),
                            Some((_, set)) => opens(e, &key, open, set.clone(), t),
                            None => {
                                let (close, f, g) = (close.clone(), r.press.clone(), r.press_tx.clone());
                                e.on_press(move |s: &mut S, tx: &mut Tx| {
                                    if let Some(f) = &f {
                                        f(s);
                                    }
                                    if let Some(g) = &g {
                                        g(s, tx);
                                    }
                                    close(s);
                                })
                            }
                        };
                    }
                    if let Some((_, set)) = beside.as_ref().filter(|_| !in_place) {
                        // Every row hears the pointer rest: its own list opens, or another's closes.
                        let (rest, to) = (set.clone(), mine.is_some().then(|| key.clone()));
                        let (aim, list, own) = (aim.clone(), self.key.clone(), format!("{key}-rows"));
                        e = e.hover_delays(REST, Duration::ZERO).on_hover_change(move |s: &mut S, inside, tx: &mut Tx| {
                            if !inside {
                                return tx.live_only();
                            }
                            // On the way into another row's list, this row waits.
                            if let Some((aim, Some(open))) = &aim
                                && *open != own
                                && let Some(wait) = aim.borrow_mut().0.remaining_grace(&list, open, tx.clock())
                            {
                                tx.defer_hover_enter(wait);
                                return tx.live_only();
                            }
                            rest(s, to.clone());
                        });
                        if open && let Some(rows) = r.rows.take() {
                            open_rows = Some((key, r.label.clone(), rows, set.clone()));
                        }
                    }
                    rows = rows.child(e);
                }
            }
        }
        let list = col().key(format!("{}-list", self.key)).role(self.role).label(self.name.clone()).focus_group().w_full().shrink().min_h(0.0).child(bar(t, rune_kit::popover::fit_scroll(rows)));
        let list = match self.max_h {
            Some(h) => list.max_h(h),
            None => list,
        };
        let list = match &within {
            // A key of their own, so the rows that take the list's place come in as new and the ones that leave go out over them.
            Some((row, ..)) => t.presence(list.key(format!("{}-in-{row}", self.key)), Transition::offset(SLIDE, 0.0), Motion::POP_MS),
            None => list,
        };
        // What holds them stays for both, and nothing slides past it.
        let list = if in_place { col().key(format!("{}-slide", self.key)).w_full().shrink().min_h(0.0).clip_rounded(Radius::inner(t.radius.lg, INSET)).child(list) } else { list };
        let back = within.map(|(row, _, set)| (row, set));
        let keys = close.clone();
        // `shrink` also zeroes the least width, so the trigger's width goes after it.
        let surface = col().key(format!("{}-content", self.key)).label(self.name.clone()).shrink().min_h(0.0).min_w(self.min_w).max_w(self.min_w.max(WIDEST)).padding(INSET).radius(t.radius.lg).round_as(t);
        // A press on what is not a choice (a separator, a disabled row, the edge) does nothing: it is not outside. It lies under the rows,
        // since a surface with a press of its own would be one button to assistive technology.
        let ground = el().key("ground").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).a11y_hidden().cursor(rune::Cursor::Default).on_press(|_: &mut S| {});
        let mut surface = paint(surface, &t.mat.floating.base).child(ground).child(list);
        if let Some((aim, _)) = &aim {
            surface = aimed(surface, aim, &self.key, None);
        }
        if let Some((row, name, rows, set)) = open_rows {
            surface = surface.child(beside_list(t, &row, name, rows, set, &self.key, close.clone()));
        }
        surface.on_key(move |s: &mut S, k: &KeyEvent, tx: &mut Tx| match &k.key {
            Key::Left | Key::Escape if back.is_some() => {
                if let Some((row, set)) = &back {
                    set(s, None);
                    tx.focus_when_shown(row.clone(), true);
                }
                true
            }
            Key::Tab => {
                keys(s);
                true
            }
            // Typeahead: the next row (after the focused one) whose words start with the letter typed.
            Key::Text(ch) if !k.mods.cmd && !k.mods.ctrl && ch.chars().count() == 1 => {
                let ch = ch.to_lowercase();
                let at = tx.focused().and_then(|f| targets.iter().position(|(key, _)| key == f)).map_or(0, |p| p + 1);
                let n = targets.len();
                match (0..n).map(|d| &targets[(at + d) % n.max(1)]).find(|(_, l)| l.starts_with(&ch)) {
                    Some((key, _)) => {
                        tx.focus(key.clone(), true);
                        true
                    }
                    None => false,
                }
            }
            _ => false,
        })
    }
}

/// A row that opens a list: a press opens it, and Right, Return and Space also go into it.
fn opens<S: 'static>(e: El, key: &str, open: bool, set: SetBeside<S>, t: &Theme) -> El {
    let (own, list, keys) = (key.to_owned(), format!("{key}-rows-list"), set.clone());
    let e = e.expanded(open).has_popup(rune::HasPopup::Menu);
    // The row stays lit while the pointer is in its list.
    let e = if open { e.fill(t.c.selected) } else { e };
    let to = own.clone();
    e.on_press(move |s: &mut S| set(s, Some(to.clone()))).on_key(move |s: &mut S, k: &KeyEvent, tx: &mut Tx| {
        let plain = !k.mods.cmd && !k.mods.ctrl && !k.mods.alt;
        if !plain || !(matches!(k.key, Key::Right | Key::Enter) || k.key == Key::Text(" ".into())) {
            return false;
        }
        keys(s, Some(own.clone()));
        tx.focus_when_shown(list.clone(), true);
        true
    })
}

/// The same where the list takes this one's place: the focus goes to the row that leads back.
fn opens_within<S: 'static>(e: El, key: &str, set: SetBeside<S>) -> El {
    let (to, first, keys) = (key.to_owned(), format!("{key}-back"), set.clone());
    let (own, back) = (to.clone(), first.clone());
    e.has_popup(rune::HasPopup::Menu)
        .on_press(move |s: &mut S, tx: &mut Tx| {
            set(s, Some(to.clone()));
            tx.focus_when_shown(first.clone(), false);
        })
        .on_key(move |s: &mut S, k: &KeyEvent, tx: &mut Tx| {
            if k.mods.cmd || k.mods.ctrl || k.mods.alt || k.key != Key::Right {
                return false;
            }
            keys(s, Some(own.clone()));
            tx.focus_when_shown(back.clone(), true);
            true
        })
}

/// The list open beside the row keyed `row`. It is part of the list's own surface, so both close together.
fn beside_list<S: 'static>(t: &Theme, row: &str, name: String, rows: Vec<Entry<S>>, set: SetBeside<S>, from: &str, close: Press<S>) -> El {
    let mut popup = Popup::<S>::new(format!("{row}-rows"), "menu", name);
    popup.entries = rows;
    let back = row.to_owned();
    let surface = aimed(popup.surface(t, close), &aim(), &format!("{row}-rows"), Some(from));
    // Around the surface, whose own keys (typing a letter, Tab) go first.
    let holder = col().key(format!("{row}-rows")).shrink().min_h(0.0).child(surface).on_key(move |s: &mut S, k: &KeyEvent, tx: &mut Tx| {
        if !matches!(k.key, Key::Left | Key::Escape) {
            return false;
        }
        set(s, None);
        tx.focus(back.clone(), true);
        true
    });
    // Its first row is level with the row it came from. It may be wider than the list it opens from: what is laid out in a surface has that
    // surface's width to fill, and the margin adds to it what the widest list needs.
    let holder = holder.anchored_fit(row, Side::Right, Align::Start, INSET + 2.0).offset(0.0, -INSET).mr(-WIDEST);
    t.presence(holder, Transition::scale_anchor(t.motion.pop_scale, Vec2 { x: 0.0, y: 0.0 }), Motion::POP_MS)
}

/// Where a floating surface goes and what it gives focus back to: the arguments of [`mount`].
pub struct Mount<'a> {
    /// The surface's key (its scrim is keyed `<key>-scrim`).
    pub key: &'a str,
    /// The element it opens beside.
    pub anchor: &'a str,
    pub side: Side,
    /// What takes focus when it closes.
    pub return_to: &'a str,
}

/// Mounts `surface` into `layer` beside the element keyed `at.anchor` (on `at.side`, aligned to its start), with the scrim that closes
/// it on a press outside, a modal that closes it on Escape, focus going back to `at.return_to`, and the open and close motion.
pub fn mount<S: 'static>(t: &Theme, layer: &mut Vec<El>, surface: El, at: Mount, close: Press<S>) {
    let outside = close.clone();
    let modal = surface.focus_return(at.return_to).modal(true, move |s: &mut S| close(s));
    layer.push(rune_kit::scrim(format!("{}-scrim", at.key), move |s: &mut S| outside(s)));
    let from = Vec2 { x: 0.0, y: if at.side == Side::Top { 1.0 } else { 0.0 } };
    let gap = t.space.at(1.0);
    let placed = modal.anchored_fit(at.anchor, at.side, Align::Start, gap);
    layer.push(t.presence(placed, Transition::scale_anchor(t.motion.pop_scale, from), Motion::POP_MS));
}

/// A one-point anchor at a window point (a context menu opens where the pointer pressed); mount it before the surface.
pub fn point_anchor(key: &str, x: f32, y: f32) -> El {
    el().key(key.to_owned()).absolute(x, y).size(1.0, 1.0).a11y_hidden()
}

/// The shared handler type, for components building rows from strings.
pub type Choose<S> = Rc<dyn Fn(&mut S, &str)>;
