//! The Document tabs in the live path, in a small app of their own: places, the chip, hover, the close button and the words at rest,
//! scrolling and the button that lists every tab, the width held after a close with the pointer, and Reduce Motion.

use gallery::ui::tabs::{Tabs, TabsState, TabsVariant, document_share};
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, WheelEvent, col, el, row};

const H: f32 = 600.0;

struct App {
    names: Vec<String>,
    at: usize,
    width: f32,
    still: bool,
    /// The strip's parent is as wide as what is in it, not `width`.
    hug: bool,
    tabs: TabsState,
    layer: Vec<El>,
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let mut t = rune_ui_themes::theme(false);
    t.reduced_motion = s.still;
    let mut tabs = Tabs::<App>::new("d", "Open threads").variant(TabsVariant::Document).selected(s.at).overflow(&s.tabs, |s: &mut App| &mut s.tabs);
    for n in &s.names {
        tabs = tabs.tab(n.clone(), None);
    }
    let mut layer = s.layer.clone();
    let strip = tabs
        .actions(row().key("plus").size(28.0, 28.0))
        .on_change(|s: &mut App, i| s.at = i)
        .on_reorder(|s: &mut App, from, to| gallery::ui::reorder::move_item(&mut s.names, from, to))
        .on_close(|s: &mut App, i| {
            s.names.remove(i);
            if s.at > i || s.at >= s.names.len() {
                s.at = s.at.saturating_sub(1);
            }
        })
        .build_in(&t, &mut layer);
    let holder = if s.hug { row().child(col().child(strip)) } else { col().w(s.width).child(strip) };
    el().size(1000.0, H).child(holder).children(layer)
}

fn settle(rt: &mut Runtime<App>) {
    for _ in 0..120 {
        rt.frame(1.0 / 60.0);
    }
}

fn app(n: usize, width: f32, still: bool) -> Runtime<App> {
    let names = (0..n).map(|i| format!("A thread with a long name {i}")).collect();
    let s = App { names, at: 0, width, still, hug: false, tabs: TabsState::default(), layer: Vec::new() };
    let mut rt = Runtime::new(s, view, (1000.0, H), Env { system_dark: false, scale: 1.0 });
    settle(&mut rt);
    rt
}

fn drawn(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("{key} is not drawn")).0
}

fn opacity(rt: &Runtime<App>, key: &str) -> f32 {
    rt.presented(key).unwrap_or_else(|| panic!("{key} is not drawn")).1
}

fn has(rt: &Runtime<App>, key: &str) -> bool {
    rt.elements().into_iter().any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

fn hover(rt: &mut Runtime<App>, x: f32, y: f32) {
    rt.pointer_move(x, y);
    settle(rt);
}

fn click(rt: &mut Runtime<App>, x: f32, y: f32) {
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no {key} to press"));
    click(rt, x, y);
}

fn choose(rt: &mut Runtime<App>, i: usize) {
    rt.update(move |s, _| s.at = i);
    settle(rt);
}

fn places(rt: &Runtime<App>, n: usize) -> Vec<[f32; 2]> {
    (0..n).map(|i| drawn(rt, &format!("d-{i}"))).map(|r| [r[0], r[2]]).collect()
}

/// Whether tab `i` is wholly inside the scrolling part.
fn seen(rt: &Runtime<App>, i: usize) -> bool {
    let (view, tab) = (drawn(rt, "d-scroll"), drawn(rt, &format!("d-{i}")));
    tab[0] >= view[0] - 0.5 && tab[0] + tab[2] <= view[0] + view[2] + 0.5
}

#[test]
fn every_tab_keeps_its_place_whichever_is_chosen_a_foot_apart_and_the_chip_goes_to_it() {
    let mut rt = app(3, 800.0, false);
    let before = places(&rt, 3);
    assert_eq!(before[0][0], 16.0, "the first tab's place");
    assert_eq!(before[1][0], before[0][0] + before[0][1] + 10.0);
    assert_eq!(before[2][0], before[1][0] + before[1][1] + 10.0);
    assert_eq!(drawn(&rt, "d-chip")[0], before[0][0]);
    rt.update(|s, _| s.at = 2);
    for _ in 0..6 {
        rt.frame(1.0 / 60.0);
    }
    let on_the_way = drawn(&rt, "d-chip")[0];
    assert!(on_the_way > before[0][0] + 1.0 && on_the_way < before[2][0] - 1.0, "the chip glides: {on_the_way}");
    settle(&mut rt);
    assert_eq!(drawn(&rt, "d-chip")[0], before[2][0]);
    assert_eq!(places(&rt, 3), before, "no tab moved");
    let last = before[2][0] + before[2][1];
    assert_eq!(drawn(&rt, "plus")[0], last + 10.0, "the + stands right after the last tab");
}

#[test]
fn the_tab_under_the_pointer_shows_the_chips_shape_and_its_close_button() {
    let mut rt = app(3, 800.0, false);
    assert_eq!(opacity(&rt, "d-1-hover"), 0.0);
    assert_eq!(opacity(&rt, "d-1-close"), 0.0);
    assert!(opacity(&rt, "d-0-close") > 0.99, "the chosen tab always has it");
    assert!(!has(&rt, "d-0-hover"), "the chosen tab has the chip instead");
    let tab = drawn(&rt, "d-1");
    hover(&mut rt, tab[0] + 20.0, tab[1] + 10.0);
    assert!(opacity(&rt, "d-1-hover") > 0.99);
    assert!(opacity(&rt, "d-1-close") > 0.99);
    let shape = drawn(&rt, "d-1-hover");
    assert_eq!([shape[0], shape[2], shape[3]], [tab[0] - 10.0, tab[2] + 20.0, 32.0], "as wide as the chip with its feet");
}

#[test]
fn tabs_that_do_not_fit_scroll_and_the_chosen_one_is_brought_into_view_but_a_hand_scroll_stays() {
    let mut rt = app(10, 600.0, false);
    assert!(seen(&rt, 0) && !seen(&rt, 9));
    let (more, plus, scroll) = (drawn(&rt, "d-more"), drawn(&rt, "plus"), drawn(&rt, "d-scroll"));
    assert!(more[0] >= scroll[0] + scroll[2] - 0.5 && plus[0] >= more[0] + more[2] - 0.5 && plus[0] + plus[2] <= 600.5, "{scroll:?} {more:?} {plus:?}");
    choose(&mut rt, 9);
    assert!(seen(&rt, 9), "the chosen tab came into view");
    assert_eq!(drawn(&rt, "d-more"), more, "the button stands still");
    assert_eq!(drawn(&rt, "d-chip")[0], drawn(&rt, "d-9")[0], "the chip scrolls with its tab");
    // Up with a mouse wheel: back towards the start.
    let at = drawn(&rt, "d-9")[0];
    rt.wheel_event(WheelEvent::new(0.0, 300.0).at(scroll[0] + 100.0, scroll[1] + 10.0));
    settle(&mut rt);
    let moved = drawn(&rt, "d-9")[0];
    assert!((moved - at).abs() > 100.0, "a vertical wheel moves the tabs sideways: {at} -> {moved}");
    // Something else rebuilding the strip does not undo it.
    rt.update(|s, _| s.names[1] = "Renamed".into());
    settle(&mut rt);
    assert_eq!(drawn(&rt, "d-9")[0], moved);
}

#[test]
fn the_button_lists_every_tab_with_the_chosen_one_ticked_and_brings_it_back() {
    let mut rt = app(10, 600.0, false);
    assert_eq!(rt.elements().into_iter().find(|e| e.key.as_deref() == Some("d-more")).and_then(|e| e.label).as_deref(), Some("All 10 open tabs"));
    press(&mut rt, "d-more");
    for i in 0..10 {
        assert!(has(&rt, &format!("d-more-{i}")), "row {i}");
    }
    let tree = rt.accessibility_json().to_string();
    assert_eq!((tree.matches("\"checked\"]").count(), tree.matches("\"unchecked\"").count()), (1, 9), "the chosen row alone is ticked");
    press(&mut rt, "d-more-9");
    assert_eq!(rt.state.at, 9);
    assert!(seen(&rt, 9));
    // Choosing the already chosen one, scrolled away by hand, brings it back.
    let scroll = drawn(&rt, "d-scroll");
    rt.wheel_event(WheelEvent::new(0.0, 2000.0).at(scroll[0] + 100.0, scroll[1] + 10.0));
    settle(&mut rt);
    assert!(!seen(&rt, 9));
    press(&mut rt, "d-more");
    press(&mut rt, "d-more-9");
    assert!(seen(&rt, 9));
}

#[test]
fn keys_bring_the_tab_they_reach_into_view() {
    let mut rt = app(10, 600.0, false);
    rt.update(|_, tx| tx.focus("d-0", true));
    settle(&mut rt);
    assert!(seen(&rt, 0));
    for (key, to) in [(Key::End, 9), (Key::Home, 0), (Key::Left, 9)] {
        rt.key(KeyEvent { key, mods: Mods::default() });
        settle(&mut rt);
        assert_eq!(rt.state.at, to);
        assert!(seen(&rt, to), "tab {to}");
    }
}

#[test]
fn after_a_close_with_the_pointer_the_tabs_keep_their_width_until_it_leaves() {
    let mut rt = app(5, 800.0, false);
    let w = drawn(&rt, "d-0")[2];
    assert!(w < 208.0, "narrowed to fit: {w}");
    let x = drawn(&rt, "d-1-close");
    click(&mut rt, x[0] + 10.0, x[1] + 10.0);
    assert_eq!(rt.state.names.len(), 4);
    assert_eq!(drawn(&rt, "d-0")[2], w, "held");
    assert_eq!(drawn(&rt, "d-1-close"), x, "the next close button is under the pointer");
    click(&mut rt, x[0] + 10.0, x[1] + 10.0);
    assert_eq!((rt.state.names.len(), drawn(&rt, "d-0")[2]), (3, w), "and again");
    hover(&mut rt, 500.0, 300.0);
    assert!(drawn(&rt, "d-0")[2] > w, "widened once the pointer left");
}

#[test]
fn a_close_from_the_keys_holds_nothing() {
    let mut rt = app(5, 800.0, false);
    let w = drawn(&rt, "d-0")[2];
    let tab = drawn(&rt, "d-1");
    hover(&mut rt, tab[0] + 20.0, tab[1] + 10.0);
    rt.update(|_, tx| tx.focus("d-1", true));
    settle(&mut rt);
    rt.key(KeyEvent { key: Key::Delete, mods: Mods::default() });
    settle(&mut rt);
    assert_eq!(rt.state.names.len(), 4);
    assert!(drawn(&rt, "d-0")[2] > w);
}

#[test]
fn under_reduce_motion_the_chip_and_the_hover_shape_move_at_once() {
    let mut rt = app(3, 800.0, true);
    let to = drawn(&rt, "d-2")[0];
    rt.update(|s, _| s.at = 2);
    rt.frame(1.0 / 60.0);
    assert_eq!(drawn(&rt, "d-chip")[0], to);
    let tab = drawn(&rt, "d-1");
    rt.pointer_move(tab[0] + 20.0, tab[1] + 10.0);
    rt.frame(1.0 / 60.0);
    assert!(opacity(&rt, "d-1-hover") > 0.99);
}

#[test]
fn a_dragged_tab_moves_and_every_tab_is_in_its_place_as_soon_as_it_is_let_go() {
    let mut rt = app(3, 800.0, false);
    let before = places(&rt, 3);
    let from = drawn(&rt, "d-0");
    let (x, y) = (from[0] + 40.0, from[1] + 12.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    for i in 1..=10 {
        rt.pointer_move(x + 46.0 * i as f32, y);
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(x + 460.0, y);
    rt.frame(1.0 / 60.0);
    assert!(rt.state.names[2].ends_with('0'), "{:?}", rt.state.names);
    assert_eq!(places(&rt, 3), before, "no tab slides back to its place");
}

#[test]
fn the_tabs_beside_a_dragged_one_slide_aside() {
    let mut rt = app(3, 800.0, false);
    let (first, second) = (drawn(&rt, "d-0"), drawn(&rt, "d-1"));
    let (x, y) = (first[0] + 40.0, first[1] + 12.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_move(x + 10.0, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_move(x + 220.0, y);
    rt.frame(1.0 / 60.0);
    let went = second[0] - drawn(&rt, "d-1")[0];
    assert!(went < 100.0, "on its way: {went}");
    for _ in 0..20 {
        rt.frame(1.0 / 60.0);
    }
    assert!((second[0] - drawn(&rt, "d-1")[0] - 218.0).abs() < 1.0);
}

#[test]
fn in_a_parent_as_wide_as_its_content_the_tabs_stay_at_their_widest() {
    let mut rt = app(3, 800.0, false);
    rt.update(|s, _| s.hug = true);
    settle(&mut rt);
    settle(&mut rt);
    assert_eq!(drawn(&rt, "d-0")[2], 208.0);
}

#[test]
fn the_share_of_a_strip() {
    let fit = document_share(3, 800.0, true, 128.0, 208.0, None);
    assert_eq!((fit.tab, fit.scrolls()), (208.0, false));
    assert_eq!(fit.left(1) - fit.left(0), 218.0);
    let narrowed = document_share(5, 800.0, true, 128.0, 208.0, None);
    assert!(narrowed.tab < 208.0 && narrowed.tab > 128.0 && !narrowed.scrolls());
    assert!(document_share(10, 600.0, true, 128.0, 208.0, None).scrolls());
    assert_eq!(document_share(3, 800.0, true, 128.0, 208.0, Some(150.0)).tab, 150.0, "held");
    assert_eq!(document_share(3, 0.0, true, 128.0, 208.0, None).tab, 208.0, "not measured");
}
