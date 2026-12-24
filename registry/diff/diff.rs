//! rune-ui registry: diff 0.14.0 Copied into your app by `rune-ui add diff`; yours to change.
//!
//! A unified diff, one file at a time, on the slab: a header line (a chevron, the path cut at its start so the file name stays, and
//! `+n −n` in the success and danger inks) that folds the file open or shut, then its lines in a monospaced face: added lines on the
//! success wash with `+`, removed lines on the danger wash with `−`, context plain, hunk headers faint. The lines scroll sideways, and their right edge fades out
//! (24 points) so a line running past it shows it goes on; the lines end with room for the fade, so the last word is whole at the end.
//! [`parse`] reads `git diff` output into files.
//!
//! **Wrap**: with `wrap(columns)` a line longer than `columns` characters is cut (after a space or a mark when one is near) and
//! carries on in rows of its own, each led by a faint `\u{2192}` in the gutter where the sign is; the lines then need no sideways
//! scroll and no fade, and the text is also set to wrap should the width be less than `columns` thought. The app knows its width
//! and the monospaced face's advance, so it gives the columns ([`columns_for`] helps). Without `wrap` the lines are as before.
//!
//! **Figures**: the header counts the lines it is given; `stats(added, removed)` sets the figures when the lines are not all there (a
//! folded file with no lines yet, a cut one), and `hide_zero(true)` shows only the figures that are not zero. **Selectable**: with
//! `selectable(true)` the words of every line can be selected and copied (one selection across the lines; the `+` and `−` signs are
//! not copied). **Foot**: `foot(el)` puts a row under the lines for what belongs to the file (Copy path, Reveal, "Show all", a note
//! such as "Renamed from old.rs" or "Binary file"); it shows with the open file.
//!
//! **Line numbers** (`line_numbers(true)`, gutters): the old and the new number of each line, side by side, in the faint ink,
//! counted from each hunk header (`@@ -10,7 +10,9 @@`), blank on a removed line's new side and an added line's old side and on a
//! continuation row; [`line_numbers`] gives them as data. **Colour** (`syntax(true)`, or `language("rust")`): the lines are coloured by
//! the same highlighter `CodeBlock` uses (`rune_kit::syntax`), the old side and the new side each read as a whole so a string or comment
//! that runs across lines stays one. **Header** (`sticky_header(true)`): the header is 32 points (`HEADER_HEIGHT`) high, has the slab's
//! fill and stays at the top of the scrolling area while its file's lines pass under it. `change(Change)` puts an icon for what happened
//! to the file (added, deleted, modified, renamed) before the path, in its meaning's ink; `copy_path(f)` adds a Copy path button after the
//! figures (`copied(true)` shows a check; `f` runs after the path is on the clipboard); `on_open_path(f)` makes the path itself a
//! button, so a press on it opens the file while a press anywhere else on the header folds it. With either of those the header is a row
//! of its own buttons, not one button. The Copy path glyph is 14 points and the muted ink (a check in the success ink once copied), and a
//! modified file's icon is the muted ink too, so only added and deleted carry a colour. Syntax colours are pulled toward the page ink until they
//! read at 4.5:1 on the line's own wash (added, removed or plain), and with `wrap` the rows after the first hang by the line's indent and
//! two characters ([`hang_for`]). Folding was always there (the header, Return or Space); so was `wrap`.
//!
//! ```ignore
//! for (i, f) in diff::parse(&patch).iter().enumerate() { page = page.child(Diff::new(format!("d{i}"), f, s.open(i)).on_toggle(..).build(t)) }
//! ```

use std::rc::Rc;

use rune::{Color, El, Icon, Span, Tx, col, el, rich, row, text};
use rune_kit::syntax::{Highlighter, SyntaxTheme};
use rune_ui_style::{Radius, contrast, mix, over, tabular};

use super::agent::{PressTx, mono, return_presses, slab};
use super::base::{Press, Shape, Theme, bar_x, glyph, hit_area, paint, paint_state};
use super::icons;

/// The height of a sticky header, in points.
pub const HEADER_HEIGHT: f32 = 32.0;

/// What happened to a file, for the header's icon.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Added,
    Deleted,
    Modified,
    Renamed,
}

impl Change {
    fn words(self) -> &'static str {
        match self {
            Change::Added => "Added",
            Change::Deleted => "Deleted",
            Change::Modified => "Modified",
            Change::Renamed => "Renamed",
        }
    }

    fn icon(self, t: &Theme) -> (&'static Icon, Color) {
        match self {
            Change::Added => (&icons::FILE_PLUS, t.c.success.fg),
            Change::Deleted => (&icons::FILE_MINUS, t.c.danger.fg),
            Change::Modified => (&icons::FILE_PEN, t.ink_muted()),
            Change::Renamed => (&icons::FILE_SYMLINK, t.ink_muted()),
        }
    }
}

/// The (old, new) number of each line of `file`, counted from its hunk headers; `None` where a line has no number on that side (an added
/// line has no old number), on a hunk header, and on every line before the first header.
pub fn line_numbers(file: &FileDiff) -> Vec<(Option<u32>, Option<u32>)> {
    let (mut old, mut new): (Option<u32>, Option<u32>) = (None, None);
    file.lines
        .iter()
        .map(|(kind, words)| match kind {
            Line::Hunk => {
                (old, new) = hunk_start(words).map_or((None, None), |(a, b)| (Some(a), Some(b)));
                (None, None)
            }
            Line::Context => {
                let at = (old, new);
                old = old.map(|n| n + 1);
                new = new.map(|n| n + 1);
                at
            }
            Line::Removed => {
                let at = (old, None);
                old = old.map(|n| n + 1);
                at
            }
            Line::Added => {
                let at = (None, new);
                new = new.map(|n| n + 1);
                at
            }
        })
        .collect()
}

/// `@@ -10,7 +12,9 @@ fn` gives (10, 12).
fn hunk_start(header: &str) -> Option<(u32, u32)> {
    let rest = header.strip_prefix("@@ -")?;
    let (old, rest) = rest.split_once(' ')?;
    let new = rest.strip_prefix('+')?.split([' ', ',']).next()?;
    Some((old.split(',').next()?.parse().ok()?, new.parse().ok()?))
}

/// The colour spans of each line of `file`, by the highlighter `CodeBlock` uses. The old side (context and removed lines) and the new
/// side (context and added lines) are each highlighted as one text, so what runs across lines stays whole; a context line takes the
/// new side's. Empty for every line when `lang` is not one the highlighter knows.
///
/// Each colour is then pulled toward the page ink until it reads at 4.5:1 on the wash of the line it is on (added, removed or plain):
/// the highlighter's hues are fixed for the page, and on a green or red wash in a light theme they fall to about 3.7:1.
fn colour(t: &Theme, file: &FileDiff, lang: &str) -> Vec<Vec<Span>> {
    let readable = |spans: Vec<Span>, kind: Line| -> Vec<Span> { spans.into_iter().map(|s| Span { color: s.color.map(|c| legible(c, wash(t, kind), t.ink())), ..s }).collect() };
    let side = |keep: &dyn Fn(Line) -> bool| -> String { file.lines.iter().filter(|l| keep(l.0)).map(|l| l.1.as_str()).collect::<Vec<_>>().join("\n") };
    let (old_text, new_text) = (side(&|k| matches!(k, Line::Context | Line::Removed)), side(&|k| matches!(k, Line::Context | Line::Added)));
    let theme = SyntaxTheme::from_kit(t.to_kit());
    let (old_spans, new_spans) = (theme.spans(&Highlighter::builtin().highlight(Some(lang), &old_text), 0), theme.spans(&Highlighter::builtin().highlight(Some(lang), &new_text), 0));
    let (mut old_at, mut new_at) = (0usize, 0usize);
    file.lines
        .iter()
        .map(|(kind, words)| {
            let len = words.len();
            match kind {
                Line::Hunk => Vec::new(),
                Line::Removed => {
                    let r = slice_spans(&old_spans, old_at, old_at + len);
                    old_at += len + 1;
                    readable(r, Line::Removed)
                }
                Line::Added => {
                    let r = slice_spans(&new_spans, new_at, new_at + len);
                    new_at += len + 1;
                    readable(r, Line::Added)
                }
                Line::Context => {
                    let r = slice_spans(&new_spans, new_at, new_at + len);
                    old_at += len + 1;
                    new_at += len + 1;
                    readable(r, Line::Context)
                }
            }
        })
        .collect()
}

/// What a line of this kind is painted on, as one opaque colour: the slab, with the success or danger wash over it for an added or a
/// removed line.
fn wash(t: &Theme, kind: Line) -> Color { // guard: allow (a return type, not a colour literal)
    let under = over(t.c.page.bg, t.c.surface.bg);
    match kind {
        Line::Added => over(under, t.c.success.bg),
        Line::Removed => over(under, t.c.danger.bg),
        _ => under,
    }
}

/// The least contrast a token's colour has against its line's wash.
const MIN_CONTRAST: f32 = 4.5;

/// `c` moved toward `ink` in steps of 4% until it has [`MIN_CONTRAST`] against `fill` (itself if it already has it; `ink` at the end).
fn legible(c: Color, fill: Color, ink: Color) -> Color { // guard: allow (a return type)
    if contrast(c, fill) >= MIN_CONTRAST {
        return c;
    }
    (1..=25).map(|i| mix(c, ink, i as f32 * 0.04)).find(|m| contrast(*m, fill) >= MIN_CONTRAST).unwrap_or(ink)
}

/// The part of `spans` inside bytes `start..end`, moved to start at 0.
fn slice_spans(spans: &[Span], start: usize, end: usize) -> Vec<Span> {
    spans
        .iter()
        .filter(|s| (s.end as usize) > start && (s.start as usize) < end)
        .map(|s| Span { start: ((s.start as usize).max(start) - start) as u32, end: ((s.end as usize).min(end) - start) as u32, ..s.clone() })
        .collect()
}

/// The language the highlighter knows a path by: its extension.
fn language_of(path: &str) -> Option<&str> {
    let name = path.rsplit('/').next()?;
    name.rsplit_once('.').map(|(_, ext)| ext).filter(|e| !e.is_empty())
}

/// What a line of a diff is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Added,
    Removed,
    Context,
    Hunk,
}

/// One file's changes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileDiff {
    pub path: String,
    pub lines: Vec<(Line, String)>,
}

impl FileDiff {
    /// (added, removed).
    pub fn stats(&self) -> (usize, usize) {
        (self.lines.iter().filter(|l| l.0 == Line::Added).count(), self.lines.iter().filter(|l| l.0 == Line::Removed).count())
    }
}

/// Files from a unified diff (`diff --git`, `---`/`+++` headers, `@@` hunks).
pub fn parse(unified: &str) -> Vec<FileDiff> {
    let mut files: Vec<FileDiff> = Vec::new();
    for l in unified.lines() {
        if let Some(p) = l.strip_prefix("+++ ") {
            let p = p.strip_prefix("b/").unwrap_or(p);
            match files.last_mut() {
                Some(f) if f.path.is_empty() || f.lines.is_empty() => f.path = p.to_owned(),
                _ => files.push(FileDiff { path: p.to_owned(), lines: Vec::new() }),
            }
        } else if l.starts_with("--- ") || l.starts_with("diff --git") || l.starts_with("index ") {
            if l.starts_with("diff --git") || files.last().is_none_or(|f| !f.lines.is_empty()) {
                files.push(FileDiff::default());
            }
        } else if let Some(f) = files.last_mut() {
            let (kind, rest) = match l.chars().next() {
                Some('+') => (Line::Added, &l[1..]),
                Some('-') => (Line::Removed, &l[1..]),
                Some('@') => (Line::Hunk, l),
                Some(' ') => (Line::Context, &l[1..]),
                _ => (Line::Context, l),
            };
            f.lines.push((kind, rest.to_owned()));
        }
    }
    files.retain(|f| !f.path.is_empty());
    files
}

/// How many monospaced characters fit in `width` points beside the diff's own padding, sign and fade: a safe (low) count, so a line is
/// cut a little early and never clipped. `size` is the line's text size in points (the face's advance is about 0.62 of it).
pub fn columns_for(width: f32, size: f32) -> usize {
    let inner = width - 2.0 * 12.0 - 10.0 - 8.0 - 8.0;
    ((inner / (size * 0.62)).floor().max(16.0)) as usize
}

/// A line cut into pieces of at most `columns` characters: after a space or a mark when one falls in the last third of the piece, else
/// where the piece is full. An empty line is one empty piece.
pub fn wrap_line(words: &str, columns: usize) -> Vec<String> {
    wrap_hanging(words, columns, 0)
}

/// How far the rows that carry a line on are set in, in characters: the line's own leading white space (a tab is four) and two more,
/// so a continuation reads as part of the line above and not as a sibling at the first column. Never more than a third of `columns`.
pub fn hang_for(words: &str, columns: usize) -> usize {
    let lead: usize = words.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 4 } else { 1 }).sum();
    (lead + 2).min(columns / 3)
}

/// [`wrap_line`] with the rows after the first `hang` characters narrower, for the indent they are drawn with.
pub fn wrap_hanging(words: &str, columns: usize, hang: usize) -> Vec<String> {
    let columns = columns.max(8);
    let hang = hang.min(columns / 2);
    let chars: Vec<char> = words.chars().collect();
    if chars.len() <= columns {
        return vec![words.to_owned()];
    }
    let mut out = Vec::new();
    let mut start = 0;
    loop {
        let width = if start == 0 { columns } else { columns - hang };
        if chars.len() - start <= width {
            break;
        }
        let end = start + width;
        let floor = start + width * 2 / 3;
        let cut = (floor..end).rev().find(|&i| matches!(chars[i - 1], ' ' | ',' | ';' | '/' | '-' | ')' | '(' | '.')).unwrap_or(end);
        out.push(chars[start..cut].iter().collect());
        start = cut;
    }
    out.push(chars[start..].iter().collect());
    out
}

/// The size of the Copy path glyph: smaller than the header's other marks, so the button is the quietest thing on the row.
const COPY_GLYPH: f32 = 14.0;

/// A ghost button the size of an icon button with a smaller glyph in `ink` (the muted ink at rest; the success ink once copied).
fn copy_button<S: 'static>(t: &Theme, key: &str, name: &str, icon: &'static Icon, ink: Color, press: PressTx<S>) -> El {
    let h = t.control.sm;
    let face = row().key(key.to_owned()).role("button").label(name.to_owned()).help(name.to_owned()).focusable(true).size(h, h).center().radius(Radius::fit(t.radius.md, h)).round_as(t);
    let face = paint_state(face, &t.mat.ghost, Default::default()).child(glyph(icon, COPY_GLYPH, ink));
    let go = press.clone();
    let face = face.on_press(move |s: &mut S, tx: &mut Tx| go(s, tx));
    let slop = t.control.slop(h);
    let hit = hit_area::<S>(key, face, slop, slop, None);
    if slop > 0.0 { hit.on_press(move |s: &mut S, tx: &mut Tx| press(s, tx)) } else { hit }
}

/// The header's name for assistive technology: the path, then the figures that are shown.
fn figures_label(path: &str, add: usize, del: usize, hide_zero: bool) -> String {
    let mut parts = vec![path.to_owned()];
    if !(hide_zero && add == 0) {
        parts.push(format!("{add} added"));
    }
    if !(hide_zero && del == 0) {
        parts.push(format!("{del} removed"));
    }
    parts.join(", ")
}

pub struct Diff<'a, S: 'static> {
    key: String,
    file: &'a FileDiff,
    open: bool,
    toggle: Option<Press<S>>,
    stats: Option<(usize, usize)>,
    hide_zero: bool,
    selectable: bool,
    foot: Option<El>,
    wrap: Option<usize>,
    numbers: bool,
    syntax: Option<Option<String>>,
    sticky: bool,
    change: Option<Change>,
    copy_path: Option<Press<S>>,
    copied: bool,
    open_path: Option<Press<S>>,
}

impl<'a, S: 'static> Diff<'a, S> {
    pub fn new(key: impl Into<String>, file: &'a FileDiff, open: bool) -> Diff<'a, S> {
        Diff { key: key.into(), file, open, toggle: None, stats: None, hide_zero: false, selectable: false, foot: None, wrap: None, numbers: false, syntax: None, sticky: false, change: None, copy_path: None, copied: false, open_path: None }
    }

    /// The header's figures, when they are not the count of the lines given (a folded file has none yet; a cut one has fewer).
    pub fn stats(mut self, added: usize, removed: usize) -> Self {
        self.stats = Some((added, removed));
        self
    }

    /// Shows only the figures that are not zero ("+12" alone for a file that only grew).
    pub fn hide_zero(mut self, on: bool) -> Self {
        self.hide_zero = on;
        self
    }

    /// Lets the person select and copy the words of the lines: one selection runs across them, signs left out.
    pub fn selectable(mut self, on: bool) -> Self {
        self.selectable = on;
        self
    }

    /// Wraps lines longer than `columns` characters (see the module docs): continuation rows with a faint `\u{2192}` in the gutter.
    pub fn wrap(mut self, columns: usize) -> Self {
        self.wrap = Some(columns);
        self
    }

    /// Old and new line numbers in a gutter before each line (see the module docs).
    pub fn line_numbers(mut self, on: bool) -> Self {
        self.numbers = on;
        self
    }

    /// Colours the lines by the language of the path's extension (nothing for an extension the highlighter does not know).
    pub fn syntax(mut self, on: bool) -> Self {
        self.syntax = on.then_some(None);
        self
    }

    /// Colours the lines as this language (`"rust"`, `"ts"`; any name `rune_kit::syntax::known` accepts).
    pub fn language(mut self, lang: impl Into<String>) -> Self {
        self.syntax = Some(Some(lang.into()));
        self
    }

    /// A 32 point header with the slab's fill that stays at the top of the scrolling area while the file's lines pass under it.
    pub fn sticky_header(mut self, on: bool) -> Self {
        self.sticky = on;
        self
    }

    /// An icon for what happened to the file, before its path, in its meaning's ink; its word joins the header's name.
    pub fn change(mut self, c: Change) -> Self {
        self.change = Some(c);
        self
    }

    /// A Copy path button after the figures: it puts the path on the clipboard, then runs `f`.
    pub fn copy_path(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.copy_path = Some(Rc::new(f));
        self
    }

    /// Just copied: the Copy path button shows a check.
    pub fn copied(mut self, on: bool) -> Self {
        self.copied = on;
        self
    }

    /// Makes the path a button that runs `f` (open the file); a press elsewhere on the header still folds.
    pub fn on_open_path(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.open_path = Some(Rc::new(f));
        self
    }

    /// A row under the lines of the open file for what belongs to it (Copy path, Reveal, Show all, a note). Keyed `<key>-foot`.
    pub fn foot(mut self, e: El) -> Self {
        self.foot = Some(e);
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.toggle = Some(Rc::new(f));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let (add, del) = self.stats.unwrap_or_else(|| self.file.stats());
        let h = if self.sticky { HEADER_HEIGHT } else { t.control.md };
        let trigger = format!("{}-trigger", self.key);
        let mut name = figures_label(&self.file.path, add, del, self.hide_zero);
        if let Some(c) = self.change {
            name = format!("{}, {name}", c.words());
        }
        let (file_icon, file_ink) = self.change.map_or((&icons::FILE, t.ink_muted()), |c| c.icon(t));
        let chevron = glyph(if self.open { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_RIGHT }, t.control.icon_sm, t.ink_faint());
        let figures = || {
            (
                (!(self.hide_zero && add == 0)).then(|| text(format!("+{add}")).font(tabular(t.ty.sm)).color(t.c.success.fg).a11y_hidden()),
                (!(self.hide_zero && del == 0)).then(|| text(format!("\u{2212}{del}")).font(tabular(t.ty.sm)).color(t.c.danger.fg).a11y_hidden()),
            )
        };
        let fold = self.toggle.clone();
        let extras = self.copy_path.is_some() || self.open_path.is_some();
        let mut head = if !extras {
            // One button: the whole header folds the file.
            let (plus, minus) = figures();
            let mut head = row().key(trigger.clone()).role("button").label(name).expanded(self.open).focusable(true).w_full().h(h).px(t.space.at(3.0)).gap(t.metrics.gap).center_y().radius(t.radius.lg).round_as(t);
            head = paint_state(head, &t.mat.row, Default::default())
                .child(chevron)
                .child(glyph(file_icon, t.control.icon, file_ink))
                .child(text(self.file.path.clone()).font(mono(t, t.ty.sm)).color(t.ink()).truncate_head().min_w(0.0).grow(1.0).a11y_hidden())
                .children(plus)
                .children(minus);
            if let Some(f) = fold.clone() {
                let g = f.clone();
                head = head.on_press(move |s: &mut S| f(s)).on_key(move |s: &mut S, k: &rune::KeyEvent, _: &mut rune::Tx| return_presses(k, || g(s)));
            }
            hit_area(&trigger, head, 0.0, t.control.slop(h), self.toggle.clone())
        } else {
            // A row of its own buttons: fold (the chevron and the icon), the path (opens the file, or folds), the empty room (folds), the
            // figures, Copy path.
            let mut fold_button = row().key(trigger.clone()).role("button").label(name).expanded(self.open).focusable(true).h(h).gap(t.metrics.gap).center_y().radius(t.radius.lg).round_as(t).px(t.space.at(1.0));
            fold_button = paint_state(fold_button, &t.mat.row, Default::default()).child(chevron).child(glyph(file_icon, t.control.icon, file_ink));
            if let Some(f) = fold.clone() {
                let g = f.clone();
                fold_button = fold_button.on_press(move |s: &mut S| f(s)).on_key(move |s: &mut S, k: &rune::KeyEvent, _: &mut rune::Tx| return_presses(k, || g(s)));
            }
            let path_words = text(self.file.path.clone()).font(mono(t, t.ty.sm)).color(t.ink()).truncate_head().min_w(0.0);
            let path = match self.open_path.clone() {
                Some(open) => {
                    let g = open.clone();
                    let mut b = row().key(format!("{}-path", self.key)).role("button").label(format!("Open {}", self.file.path)).help("Open file").focusable(true).h(h).min_w(0.0).shrink().center_y().px(t.space.at(1.0)).radius(t.radius.md).round_as(t);
                    b = paint_state(b, &t.mat.ghost, Default::default()).child(path_words.a11y_hidden());
                    b.on_press(move |s: &mut S| open(s)).on_key(move |s: &mut S, k: &rune::KeyEvent, _: &mut rune::Tx| return_presses(k, || g(s)))
                }
                None => row().min_w(0.0).shrink().child(path_words.a11y_hidden()),
            };
            let mut room = el().key(format!("{}-room", self.key)).grow(1.0).h(h).a11y_hidden();
            if let Some(f) = fold.clone() {
                room = room.on_press(move |s: &mut S| f(s));
            }
            let (plus, minus) = figures();
            let mut bar = row().w_full().h(h).px(t.space.at(2.0)).gap(t.metrics.gap).center_y().child(hit_area::<S>(&trigger, fold_button, 0.0, t.control.slop(h), fold.clone())).child(path).child(room).children(plus).children(minus);
            if let Some(f) = self.copy_path.clone() {
                let words = self.file.path.clone();
                let press: PressTx<S> = Rc::new(move |s: &mut S, tx: &mut Tx| {
                    tx.copy(words.clone());
                    f(s);
                });
                let (name, icon, ink) = if self.copied { ("Copied", &icons::CHECK, t.c.success.fg) } else { ("Copy path", &icons::COPY, t.ink_muted()) };
                bar = bar.child(copy_button(t, &format!("{}-copy-path", self.key), name, icon, ink, press));
            }
            bar
        };
        if self.sticky {
            // Opaque, so the lines pass under it; a hairline while it is stuck.
            head = paint(head, &t.mat.slab.base).sticky_top(0.0).stuck_shadow(rune::Shadow { y: 0.5, color: t.c.line, ..rune::Shadow::default() });
        }
        let mut s = slab(t, self.key.clone()).role("group").label(format!("Changes to {}", self.file.path)).child(head);
        if self.open {
            let style = mono(t, t.ty.sm);
            let wrapped = self.wrap.is_some();
            let numbers = self.numbers.then(|| line_numbers(self.file));
            let digits = numbers.as_ref().map_or(0, |n| n.iter().flat_map(|(a, b)| [*a, *b]).flatten().max().unwrap_or(0).to_string().len().max(2));
            let cell = (digits as f32 * style.size * 0.62).ceil() + 4.0;
            let lang = self.syntax.as_ref().and_then(|l| l.as_deref().or_else(|| language_of(&self.file.path))).map(str::to_owned);
            let colours = lang.as_deref().map(|l| colour(t, self.file, l));
            let mut lines = col().w_full().gap(0.0);
            if !wrapped {
                lines = lines.pr(24.0);
            }
            for (at, (kind, words)) in self.file.lines.iter().enumerate() {
                let (sign, fill, ink) = match kind {
                    Line::Added => ("+", Some(t.c.success.bg), t.ink()),
                    Line::Removed => ("\u{2212}", Some(t.c.danger.bg), t.ink()),
                    Line::Context => (" ", None, t.ink_muted()),
                    Line::Hunk => ("", Some(t.c.muted.bg), t.ink_faint()),
                };
                // A wrapped line leaves room for its gutter: two numbers and a space of characters.
                let pieces = match self.wrap {
                    Some(columns) => {
                        let columns = if numbers.is_some() { columns.saturating_sub(2 * digits + 2).max(16) } else { columns };
                        wrap_hanging(words, columns, hang_for(words, columns))
                    }
                    None => vec![words.clone()],
                };
                // Rows after the first are set in as far as the line's own indent and two characters more.
                let hang_px = self.wrap.map_or(0.0, |c| hang_for(words, if numbers.is_some() { c.saturating_sub(2 * digits + 2).max(16) } else { c }) as f32 * style.size * 0.62);
                let mut byte = 0usize;
                for (n, piece) in pieces.into_iter().enumerate() {
                    let mut r = row().w_full().px(t.space.at(3.0)).gap(t.space.at(2.0));
                    if let Some(f) = fill {
                        r = r.fill(f);
                    }
                    let spans = colours.as_ref().map(|c| slice_spans(&c[at], byte, byte + piece.len())).unwrap_or_default();
                    byte += piece.len();
                    let shown = if piece.is_empty() { " ".to_owned() } else { piece };
                    let mut body = if spans.is_empty() { text(shown).font(style).color(ink) } else { rich(shown, spans).font(style).color(ink) }.selectable(self.selectable);
                    if wrapped {
                        body = body.wrap().min_w(0.0).shrink();
                        if n > 0 && hang_px > 0.0 {
                            body = body.pl(hang_px);
                        }
                    }
                    if let Some(nums) = &numbers {
                        // Old, then new, right-aligned; a continuation row leaves both blank.
                        let (old, new) = if n == 0 { nums[at] } else { (None, None) };
                        for v in [old, new] {
                            r = r.child(row().w(cell).justify_end().a11y_hidden().child(text(v.map_or(String::new(), |v| v.to_string())).font(tabular(style)).color(t.ink_faint())));
                        }
                    }
                    let gutter = if n == 0 { text(sign.to_owned()).font(style).color(ink).w(10.0) } else { text("\u{2192}".to_owned()).font(style).color(t.ink_faint()).w(10.0).a11y_hidden() };
                    r = r.child(gutter).child(body);
                    lines = lines.child(r);
                }
            }
            if !self.file.lines.is_empty() {
                let mut block = col().key(format!("{}-lines", self.key)).w_full().border_sides([1.0, 0.0, 0.0, 0.0], t.c.line).py(t.space.at(2.0)).selection_group(self.selectable);
                if !wrapped {
                    block = block.scroll_x().clip_fade(0.0, 0.0, 24.0, 0.0);
                }
                let block = block.child(lines);
                s = s.child(if wrapped { block } else { bar_x(t, block) });
            }
            if let Some(f) = self.foot {
                s = s.child(row().key(format!("{}-foot", self.key)).w_full().border_sides([1.0, 0.0, 0.0, 0.0], t.c.line).px(t.space.at(3.0)).py(t.space.at(1.5)).gap(t.space.at(2.0)).center_y().child(f));
            }
        }
        s
    }
}

#[cfg(test)]
mod wrap_tests {
    use super::*;

    #[test]
    fn a_short_line_is_one_piece_and_a_long_one_is_cut_after_a_space_near_the_end() {
        assert_eq!(wrap_line("short", 40), ["short"]);
        assert_eq!(wrap_line("", 40), [""]);
        let long = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho sigma tau";
        let pieces = wrap_line(long, 30);
        assert!(pieces.len() >= 3 && pieces.iter().all(|p| p.chars().count() <= 30), "{pieces:?}");
        assert_eq!(pieces.concat(), long, "nothing is lost or added");
    }

    #[test]
    fn a_line_with_no_break_is_cut_where_the_piece_is_full() {
        let pieces = wrap_line(&"x".repeat(200), 80);
        assert_eq!(pieces.iter().map(|p| p.chars().count()).collect::<Vec<_>>(), [80, 80, 40]);
    }

    #[test]
    fn columns_are_a_low_count_for_the_width() {
        assert!(columns_for(480.0, 11.0) < 70 && columns_for(480.0, 11.0) > 40);
        assert_eq!(columns_for(10.0, 11.0), 16, "never fewer than 16");
    }

    #[test]
    fn rows_after_the_first_hang_by_the_lines_indent_and_two() {
        let line = "        .child(Button::new(\"preferences\", \"Preferences\").keys(\"cmd+,\"))";
        let hang = hang_for(line, 40);
        assert_eq!(hang, 10, "eight of indent and two more");
        let rows = wrap_hanging(line, 40, hang);
        assert!(rows.len() >= 2 && rows[0].chars().count() <= 40 && rows[1..].iter().all(|r| r.chars().count() <= 30), "{rows:?}");
        assert_eq!(rows.concat(), line, "nothing is lost or added");
        assert_eq!(hang_for("\tx", 40), 6, "a tab is four");
        assert_eq!(hang_for("x", 40), 2);
        assert_eq!(hang_for("            deep", 12), 4, "never more than a third of the width");
        assert_eq!(wrap_hanging(line, 40, 0), wrap_line(line, 40));
    }
}

#[cfg(test)]
mod contrast_tests {
    use super::*;

    const CODE: &str = "// a comment\nuse std::fmt;\npub fn render(count: u32) -> String {\n    let label = \"preferences\";\n    format!(\"{label}: {}\", count + 42)\n}\n";

    /// Every token of every kind of line, in every theme in both modes, reads at 4.5:1 or better on its own line's wash.
    #[test]
    fn syntax_colours_read_on_added_removed_and_plain_lines() {
        let mut checked = 0;
        for (name, _) in rune_ui_themes::ALL {
            for dark in [false, true] {
                let t = rune_ui_themes::by_name(name, dark).expect("a bundled theme");
                for kind in [Line::Added, Line::Removed, Line::Context] {
                    let file = FileDiff { path: "x.rs".to_owned(), lines: CODE.lines().map(|l| (kind, l.to_owned())).collect() };
                    let fill = wash(&t, kind);
                    for (line, spans) in colour(&t, &file, "rs").iter().enumerate() {
                        for sp in spans {
                            let c = sp.color.expect("a coloured span");
                            let ratio = contrast(c, fill);
                            assert!(ratio >= MIN_CONTRAST - 0.01, "{name} dark={dark} {kind:?} line {line}: {ratio:.2}:1");
                            checked += 1;
                        }
                    }
                }
            }
        }
        assert!(checked > 100, "{checked} spans checked");
    }

    #[test]
    fn a_colour_that_already_reads_is_left_alone_and_a_faint_one_moves_toward_the_ink() {
        let t = rune_ui_themes::theme(false);
        let (fill, ink) = (t.c.page.bg, t.c.page.fg);
        let fine = mix(fill, ink, 0.9);
        assert_eq!(legible(fine, fill, ink), fine);
        let faint = mix(fill, ink, 0.45);
        let moved = legible(faint, fill, ink);
        assert!(contrast(moved, fill) >= MIN_CONTRAST && contrast(faint, fill) < MIN_CONTRAST);
    }
}

#[cfg(test)]
mod number_tests {
    use super::*;

    #[test]
    fn a_hunk_header_gives_where_each_side_starts() {
        assert_eq!(hunk_start("@@ -10,7 +12,9 @@ impl Importer {"), Some((10, 12)));
        assert_eq!(hunk_start("@@ -1 +1 @@"), Some((1, 1)));
        assert_eq!(hunk_start("not a header"), None);
    }

    #[test]
    fn lines_count_up_on_the_side_they_belong_to() {
        let files = parse("--- a/x\n+++ b/x\n@@ -10,3 +10,4 @@\n keep\n-old\n+new\n+more\n tail\n@@ -40,1 +41,1 @@\n-a\n+b\n");
        let n = line_numbers(&files[0]);
        assert_eq!(
            n,
            [(None, None), (Some(10), Some(10)), (Some(11), None), (None, Some(11)), (None, Some(12)), (Some(12), Some(13)), (None, None), (Some(40), None), (None, Some(41))]
        );
    }

    #[test]
    fn lines_before_any_hunk_header_have_no_numbers() {
        let f = FileDiff { path: "x".to_owned(), lines: vec![(Line::Added, "a".to_owned()), (Line::Context, "b".to_owned())] };
        assert_eq!(line_numbers(&f), [(None, None), (None, None)]);
    }

    #[test]
    fn colour_spans_are_cut_to_the_line_they_belong_to() {
        let spans = vec![Span::new(0, 4), Span::new(6, 12)];
        let cut = slice_spans(&spans, 5, 12);
        assert_eq!(cut.iter().map(|s| (s.start, s.end)).collect::<Vec<_>>(), [(1, 7)]);
        assert_eq!(language_of("src/main.rs"), Some("rs"));
        assert_eq!(language_of("Makefile"), None);
    }
}
