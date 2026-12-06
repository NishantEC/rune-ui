//! A menu is as tall as its rows and never runs off the window: in the live path (real presses, pointer moves and keys), a long
//! DropdownMenu opened in a tall window shows every row; in a small one it is limited by the room on the side it opens, flips above
//! near the bottom, and the keys scroll the highlighted row into view in both directions. A cap the caller sets still holds.

use gallery::{App, apply_scene, set_headless, view};
use rune::{Env, Key, KeyEvent, Mods, Runtime};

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
