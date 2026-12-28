//! A menu is as tall as its rows and never runs off the window: in the live path (real presses, pointer moves and keys), a long
//! DropdownMenu opened in a tall window shows every row; in a small one it is limited by the room on the side it opens, flips above
//! near the bottom, and the keys scroll the highlighted row into view in both directions. A cap the caller sets still holds.

use gallery::ui::popup::{Entry, Mount, Popup, Row};
use gallery::{App, apply_scene, set_headless, ui, view};
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, Side, col, el};
use rune_ui_style::Theme;

const W: f32 = 1320.0;

fn runtime(h: f32) -> Runtime<App> {
    set_headless(false);
    let mut s = App::default();
    apply_scene(&mut s, "item-dropdown_menu");
    let mut rt = Runtime::new(s, view, (W, h), Env { system_dark: false, scale: 1.0 });
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
}

fn drawn(rt: &Runtime<App>, key: &str) -> Option<[f32; 4]> {
    rt.presented(key).map(|p| p.0)
}

fn press(rt: &mut Runtime<App>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no {key} to press"));
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn key(rt: &mut Runtime<App>, k: Key) {
    rt.key(KeyEvent { key: k, mods: Mods::default() });
    settle(rt);
}

fn focused(rt: &Runtime<App>) -> Option<String> {
    rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key)
}

/// The row is fully inside the menu's list and inside the window.
fn in_view(rt: &Runtime<App>, row: &str, menu: [f32; 4], h: f32) {
    let r = drawn(rt, row).unwrap_or_else(|| panic!("{row} is not drawn"));
    assert!(r[1] >= menu[1] - 0.5 && r[1] + r[3] <= menu[1] + menu[3] + 0.5, "{row} {r:?} is not inside the menu {menu:?}");
    assert!(r[1] >= 0.0 && r[1] + r[3] <= h, "{row} {r:?} is off the window");
}

fn scroll_page_to(rt: &mut Runtime<App>, trigger: &str, y: f32, h: f32) {
    let start = drawn(rt, trigger).expect("trigger")[1];
    rt.wheel(W / 2.0, h / 2.0, y - start);
    settle(rt);
}

#[test]
fn a_long_menu_in_a_tall_window_shows_every_row() {
    let h = 1500.0;
    let mut rt = runtime(h);
    press(&mut rt, "dropdown-long-open");
    let m = drawn(&rt, "dropdown-long-content").expect("the menu is open");
    assert!(m[3] > 400.0, "a menu of nineteen rows is taller than the old 320 point cap: {m:?}");
    assert!(m[1] + m[3] <= h, "and inside the window: {m:?}");
    // "Remove thread…", the last row, is whole on screen without scrolling.
    in_view(&rt, "dropdown-long-remove", m, h);
}

#[test]
fn in_a_small_window_the_menu_is_limited_by_the_room_below_and_the_keys_scroll_both_ways() {
    let h = 380.0;
    let mut rt = runtime(h);
    scroll_page_to(&mut rt, "dropdown-long-open", 60.0, h);
    press(&mut rt, "dropdown-long-open");
    let (t, m) = (drawn(&rt, "dropdown-long-open").unwrap(), drawn(&rt, "dropdown-long-content").expect("open"));
    assert!(m[1] >= t[1] + t[3] && m[1] + m[3] <= h + 0.5, "it hangs under its trigger and stays in the window: {m:?} vs {t:?}");
    assert!(m[3] > 150.0, "and uses the room there is: {m:?}");
    // The first row is shown; the last is past the fold until the keys reach it.
    in_view(&rt, "dropdown-long-row0", m, h);
    key(&mut rt, Key::Down);
    key(&mut rt, Key::End);
    assert_eq!(focused(&rt).as_deref(), Some("dropdown-long-remove"), "End goes to the last row");
    let m = drawn(&rt, "dropdown-long-content").unwrap();
    in_view(&rt, "dropdown-long-remove", m, h);
    key(&mut rt, Key::Home);
    assert_eq!(focused(&rt).as_deref(), Some("dropdown-long-row0"));
    in_view(&rt, "dropdown-long-row0", m, h);
    // Up from the first row wraps to the last and scrolls it into view again, then Up walks back through the rows.
    key(&mut rt, Key::Up);
    assert_eq!(focused(&rt).as_deref(), Some("dropdown-long-remove"));
    in_view(&rt, "dropdown-long-remove", m, h);
    for _ in 0..4 {
        key(&mut rt, Key::Up);
    }
    let f = focused(&rt).expect("a row is focused");
    in_view(&rt, &f, m, h);
}

#[test]
fn a_menu_opened_near_the_bottom_goes_above_its_trigger_and_stays_in_the_window() {
    let h = 420.0;
    let mut rt = runtime(h);
    scroll_page_to(&mut rt, "dropdown-long-low-open", h - 60.0, h);
    press(&mut rt, "dropdown-long-low-open");
    let (t, m) = (drawn(&rt, "dropdown-long-low-open").unwrap(), drawn(&rt, "dropdown-long-low-content").expect("open"));
    assert!(m[1] >= 0.0 && m[1] + m[3] <= h + 0.5, "inside the window: {m:?}");
    assert!(m[1] + m[3] <= t[1] + 0.5, "above its trigger, which it does not cover: {m:?} vs {t:?}");
    assert!(m[3] > t[1] - 120.0, "using the room above: {m:?}");
    key(&mut rt, Key::End);
    assert_eq!(focused(&rt).as_deref(), Some("dropdown-long-low-remove"));
    in_view(&rt, "dropdown-long-low-remove", drawn(&rt, "dropdown-long-low-content").unwrap(), h);
}

#[test]
fn a_cap_the_caller_sets_with_max_height_still_holds() {
    let h = 1500.0;
    let mut rt = runtime(h);
    press(&mut rt, "dropdown-long-capped-open");
    let m = drawn(&rt, "dropdown-long-capped-content").expect("open");
    assert!(m[3] <= 200.0 + 8.5, "capped at 200 plus the menu's padding: {m:?}");
    key(&mut rt, Key::End);
    assert_eq!(focused(&rt).as_deref(), Some("dropdown-long-capped-remove"));
    in_view(&rt, "dropdown-long-capped-remove", drawn(&rt, "dropdown-long-capped-content").unwrap(), h);
}

#[test]
fn a_row_opens_a_list_beside_it_for_the_pointer_and_for_the_keys() {
    let mut rt = runtime(900.0);
    let list = "dropdown-deep-move-rows-content";
    press(&mut rt, "dropdown-deep-open");
    // Resting on the row opens its list; crossing another row on the way there does not close it, resting there does.
    let (x, y) = rt.find("dropdown-deep-move").expect("the row");
    rt.pointer_move(x, y);
    settle(&mut rt);
    let (row, m) = (drawn(&rt, "dropdown-deep-move").unwrap(), drawn(&rt, list).expect("its list"));
    assert!(m[0] >= row[0] + row[2] && m[0] < row[0] + row[2] + 12.0, "beside the row: {m:?} vs {row:?}");
    let first = drawn(&rt, "dropdown-deep-home").unwrap();
    assert!((first[1] - row[1]).abs() < 1.0, "its first row is level with it: {first:?} vs {row:?}");
    assert_eq!((row[3], first[3]), (26.0, 26.0), "a dense menu's rows, and those of the lists beside them");
    let (cx, cy) = rt.find("dropdown-deep-copy").unwrap();
    rt.pointer_move(cx, cy);
    rt.frame(1.0 / 60.0);
    let (ax, ay) = rt.find("dropdown-deep-acme").unwrap();
    rt.pointer_move(ax, ay);
    settle(&mut rt);
    assert!(drawn(&rt, list).is_some(), "still open after the way there");
    rt.pointer_move(cx, cy);
    settle(&mut rt);
    assert!(drawn(&rt, list).is_none(), "another row was rested on");
    // A slow hand on its way into a list keeps it, however long it is over another row; one that stops there gets that row.
    rt.pointer_move(x, y);
    settle(&mut rt);
    let row = drawn(&rt, "dropdown-deep-move").unwrap();
    let (from, to) = ([row[0] + 8.0, y], [row[0] + row[2] - 2.0, y + row[3]]);
    rt.pointer_move(from[0], from[1]);
    for step in 1..=10 {
        let k = step as f32 / 10.0;
        rt.pointer_move(from[0] + (to[0] - from[0]) * k, from[1] + (to[1] - from[1]) * k);
        for _ in 0..18 {
            rt.frame(1.0 / 60.0);
        }
        assert!(drawn(&rt, list).is_some(), "still open at step {step} of the way");
    }
    settle(&mut rt);
    assert!(drawn(&rt, list).is_none(), "the hand stopped on another row");
    // A list is as wide as its words, also beside a narrower one.
    let (ox, oy) = rt.find("dropdown-deep-old").unwrap();
    rt.pointer_move(ox, oy);
    settle(&mut rt);
    let (from, wide) = (drawn(&rt, "dropdown-deep-content").unwrap(), drawn(&rt, "dropdown-deep-old-rows-content").unwrap());
    assert!(wide[2] > from[2] + 40.0 && wide[2] < 360.0, "{wide:?} beside {from:?}");
    rt.pointer_move(cx, cy);
    settle(&mut rt);
    // A press between the rows is not outside.
    let m = drawn(&rt, "dropdown-deep-content").unwrap();
    rt.pointer_down(m[0] + 2.0, m[1] + 2.0);
    rt.pointer_up(m[0] + 2.0, m[1] + 2.0);
    settle(&mut rt);
    assert!(drawn(&rt, "dropdown-deep-content").is_some());
    // A choice in it closes everything.
    rt.pointer_move(x, y);
    settle(&mut rt);
    press(&mut rt, "dropdown-deep-acme");
    assert!(drawn(&rt, "dropdown-deep-content").is_none() && drawn(&rt, list).is_none());
    // Right goes in, Left comes back and leaves the menu; Escape does the same; Return on a row in it chooses.
    press(&mut rt, "dropdown-deep-open");
    key(&mut rt, Key::Home);
    key(&mut rt, Key::Down);
    for back in [Key::Left, Key::Escape] {
        key(&mut rt, Key::Right);
        assert_eq!(focused(&rt).as_deref(), Some("dropdown-deep-home"));
        key(&mut rt, back);
        assert_eq!(focused(&rt).as_deref(), Some("dropdown-deep-move"));
        assert!(drawn(&rt, list).is_none() && drawn(&rt, "dropdown-deep-content").is_some());
    }
    key(&mut rt, Key::Enter);
    key(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some("dropdown-deep-acme"));
    key(&mut rt, Key::Enter);
    assert!(drawn(&rt, "dropdown-deep-content").is_none(), "chosen");
}

/// A menu for a finger: what `Move` opens stands where the menu did.
#[derive(Default)]
struct Finger {
    open: bool,
    within: Option<String>,
    chosen: Option<&'static str>,
}

fn finger_view(s: &Finger, _: &mut Cx<Finger>) -> El {
    let t = Theme::from_json(rune_ui_themes::DEFAULT, false).unwrap();
    let mut layer = Vec::new();
    let page = col().key("page").w_full().h_full().padding(24.0).child(el().key("finger-trigger").size(40.0, 24.0).on_press(|s: &mut Finger| s.open = true));
    if s.open {
        let mut menu = Popup::<Finger>::new("finger", "menu", "Menu").beside(s.within.clone(), |s: &mut Finger, row| s.within = row);
        menu.in_place = true;
        let home = Row::new("Home").key("finger-home").on_select(|s: &mut Finger| s.chosen = Some("home"));
        menu.entries = vec![Entry::Row(Row::new("Rename").key("finger-rename")), Entry::Row(Row::new("Move to").key("finger-move").rows(vec![Entry::Row(home)]))];
        let close = ui::base::press(|s: &mut Finger| (s.open, s.within) = (false, None));
        let surface = menu.surface(&t, close.clone());
        ui::popup::mount(&t, &mut layer, surface, Mount { key: "finger", anchor: "finger-trigger", side: Side::Bottom, return_to: "finger-trigger" }, close);
    }
    ui::base::overlay_root(page, layer)
}

#[test]
fn for_a_finger_a_rows_list_takes_the_menus_place_and_leads_back() {
    set_headless(false);
    let mut rt = Runtime::new(Finger::default(), finger_view, (W, 600.0), Env { system_dark: false, scale: 1.0 });
    let settle = |rt: &mut Runtime<Finger>| (0..90).for_each(|_| {
        rt.frame(1.0 / 60.0);
    });
    let tap = |rt: &mut Runtime<Finger>, key: &str| {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no {key} to press"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    };
    let shown = |rt: &Runtime<Finger>, key: &str| rt.presented(key).is_some();
    settle(&mut rt);
    tap(&mut rt, "finger-trigger");
    let menu = rt.presented("finger-content").expect("open").0;
    tap(&mut rt, "finger-move");
    assert!(shown(&rt, "finger-home") && shown(&rt, "finger-move-back") && !shown(&rt, "finger-rename"), "its rows stand where the menu's did");
    let inner = rt.presented("finger-content").expect("the same menu").0;
    assert!((inner[0] - menu[0]).abs() < 0.5 && (inner[1] - menu[1]).abs() < 0.5, "in place, not at the side: {inner:?} vs {menu:?}");
    tap(&mut rt, "finger-move-back");
    assert!(shown(&rt, "finger-rename") && !shown(&rt, "finger-home"), "the way back");
    // Escape leads back too, and only then closes.
    tap(&mut rt, "finger-move");
    rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
    settle(&mut rt);
    assert!(shown(&rt, "finger-rename"), "one step back");
    tap(&mut rt, "finger-move");
    tap(&mut rt, "finger-home");
    assert_eq!(rt.state.chosen, Some("home"));
    assert!(!shown(&rt, "finger-content"), "a choice closes it");
}
