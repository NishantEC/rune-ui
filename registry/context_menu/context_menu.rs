//! rune-ui registry: context_menu 0.7.0. Copied into your app by `rune-ui add context_menu`; yours to change. Needs: popup.
//!
//! A menu where the pointer pressed with the secondary button: rune-ui's popup with role `menu`, opening at that point, flipping to stay
//! in the window, closing on Escape, Tab, a press outside or a choice, focus going back to the area. Store the point from
//! `El::on_secondary_press` in your state and clear it in `on_close`.
//!
//! ```ignore
//! ContextMenu::new("file-menu", area, s.menu_at).item(ContextMenuItem::new("Rename")).on_close(|s: &mut App| s.menu_at = None).build(t, &mut layer)
//! ```

use rune::{El, PointerPress, Side, row};

use super::base::{Press, Theme, press};
use super::popup::{Entry, Popup, Row, Mount, SetBeside, mount, point_anchor};

/// A menu row (see `popup::Row`).
pub type ContextMenuItem<S> = Row<S>;

pub struct ContextMenu<S: 'static> {
    key: String,
    area: El,
    point: Option<PointerPress>,
    entries: Vec<Entry<S>>,
    max_h: Option<f32>,
    dense: bool,
    close: Option<Press<S>>,
    beside: Option<(Option<String>, SetBeside<S>)>,
}

impl<S: 'static> ContextMenu<S> {
    /// A context menu over `area`, open at `point` (closed while it is none).
    pub fn new(key: impl Into<String>, area: El, point: Option<PointerPress>) -> ContextMenu<S> {
        ContextMenu { key: key.into(), area, point, entries: Vec::new(), max_h: None, dense: false, close: None, beside: None }
    }

    pub fn item(mut self, i: ContextMenuItem<S>) -> Self {
        self.entries.push(Entry::Row(i));
        self
    }

    pub fn danger_item(mut self, i: ContextMenuItem<S>) -> Self {
        self.entries.push(Entry::Separator);
        self.entries.push(Entry::Row(i.danger(true)));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    pub fn label(mut self, words: impl Into<String>) -> Self {
        self.entries.push(Entry::Label(words.into()));
        self
    }

    /// A cap on the open list's height, in points. Left out, the list is as tall as its rows and the window's room is the only limit
    /// (it opens on the side with more room and scrolls inside past that).
    pub fn max_height(mut self, h: f32) -> Self {
        self.max_h = Some(h);
        self
    }

    /// Rows of 26 points and words one step down, whatever the window's density: for a menu over a dense part of a window, a sidebar.
    pub fn dense(mut self, on: bool) -> Self {
        self.dense = on;
        self
    }

    /// Items open lists of their own (`Row::rows`): the key of the one that is open, and what keeps another (`popup::Popup::beside`).
    pub fn beside(mut self, open: Option<String>, set: impl Fn(&mut S, Option<String>) + 'static) -> Self {
        self.beside = Some((open, std::rc::Rc::new(set)));
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.close = Some(press(f));
        self
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let area_key = format!("{}-area", self.key);
        let area = row().key(area_key.clone()).focusable(true).label("Context menu area").child(self.area);
        if let Some(p) = self.point {
            let close = self.close.unwrap_or_else(|| press(|_: &mut S| {}));
            let anchor = format!("{}-point", self.key);
            layer.push(point_anchor(&anchor, p.x, p.y));
            let mut popup = Popup::<S>::new(self.key.clone(), "menu", "Context menu");
            popup.min_w = 200.0;
            popup.max_h = self.max_h;
            popup.dense = self.dense;
            popup.beside = self.beside;
            popup.entries = self.entries;
            let surface = popup.surface(t, close.clone());
            mount(t, layer, surface, Mount { key: &self.key, anchor: &anchor, side: Side::Bottom, return_to: &area_key }, close);
        }
        area
    }
}
