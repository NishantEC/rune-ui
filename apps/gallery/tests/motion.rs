//! T3 Code's motion, sampled frame by frame: what an overlay does in its first 50 ms, 100 ms and when settled, on the real runtime
//! with a real press (a commit nothing in the window caused would land at once).

use gallery::{App, apply_scene, set_headless, view};
use rune::{Env, Runtime};

const W: f32 = 1320.0;
const H: f32 = 800.0;

fn item(name: &str, reduced: bool) -> Runtime<App> {
    set_headless(false);
    let mut s = App::default();
    apply_scene(&mut s, &format!("item-{name}"));
    let mut rt = Runtime::new(s, view, (W, H), Env { system_dark: false, scale: 1.0 });
    rt.set_system_reduced_motion(reduced);
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
}

fn press(rt: &mut Runtime<App>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no {key} to press"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
}


/// Milliseconds (to the frame) until `done` holds; 9999 if it never does within two seconds.
fn until(rt: &mut Runtime<App>, mut done: impl FnMut(&Runtime<App>) -> bool) -> f32 {
    for i in 1..=120 {
        rt.frame(1.0 / 60.0);
        if done(rt) {
            return i as f32 * 1000.0 / 60.0;
        }
    }
    9999.0
}

fn opacity(rt: &Runtime<App>, key: &str) -> f32 {
    rt.presented(key).map_or(0.0, |p| p.1)
}

fn escape(rt: &mut Runtime<App>) {
    rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
}

use rune::{Key, KeyEvent, Mods};

#[test]
fn a_dialog_fades_in_and_grows_from_098_over_200ms_and_leaves_quicker() {
    let mut rt = item("dialog", false);
    press(&mut rt, "dialog-open");
    rt.frame(1.0 / 60.0);
    let (first, o) = (rt.presented("dialog-demo-dialog").expect("the dialog is mounted").0, opacity(&rt, "dialog-demo-dialog"));
    assert!(o > 0.0 && o < 0.6, "it starts faded, not drawn whole: {o}");
    assert!(first[2] < 440.0 && first[2] > 440.0 * 0.97, "it starts a little smaller (0.98), not 0.9: {first:?}");
    assert!(opacity(&rt, "dialog-demo-scrim") < 0.6, "the scrim fades with it");
    let arrive = until(&mut rt, |rt| opacity(rt, "dialog-demo-dialog") > 0.995);
    assert!((150.0..=230.0).contains(&arrive), "arrives in about 200 ms: {arrive}");
    assert_eq!(rt.presented("dialog-demo-dialog").unwrap().0[2], 440.0, "and rests at its size");
    escape(&mut rt);
    let leave = until(&mut rt, |rt| rt.presented("dialog-demo-dialog").is_none());
    assert!(leave < arrive - 40.0, "closing ({leave} ms) is quicker than opening ({arrive} ms)");
    assert!(rt.presented("dialog-demo-scrim").is_none(), "the scrim goes with it");
}

#[test]
fn under_reduce_motion_a_dialog_only_fades_in_one_tick() {
    let mut rt = item("dialog", true);
    press(&mut rt, "dialog-open");
    rt.frame(1.0 / 60.0);
    let (r, o) = (rt.presented("dialog-demo-dialog").unwrap().0, opacity(&rt, "dialog-demo-dialog"));
    assert!(o < 1.0, "it still fades: {o}");
    assert_eq!(r[2], 440.0, "it does not grow: {r:?}");
    let arrive = until(&mut rt, |rt| opacity(rt, "dialog-demo-dialog") > 0.995);
    assert!(arrive <= 150.0, "the fade is one tick: {arrive}");
}

#[test]
fn an_alert_dialog_arrives_as_a_dialog_does() {
    let mut rt = item("alert_dialog", false);
    press(&mut rt, "alert-open");
    rt.frame(1.0 / 60.0);
    let o = opacity(&rt, "alert-demo-dialog");
    assert!(o > 0.0 && o < 0.6, "faded at first: {o}");
    let arrive = until(&mut rt, |rt| opacity(rt, "alert-demo-dialog") > 0.995);
    assert!((150.0..=230.0).contains(&arrive), "{arrive}");
}

#[test]
fn a_sheet_slides_32_points_from_its_edge_while_it_fades() {
    let mut rt = item("sheet", false);
    let (open, key) = ("sheet-open", "sheet-demo-sheet");
    press(&mut rt, open);
    rt.frame(1.0 / 60.0);
    let r = rt.presented(key).expect("the sheet is mounted").0;
    assert!(opacity(&rt, key) < 0.6, "it fades in");
    let rest = W - r[2];
    assert!(r[0] > rest + 2.0 && r[0] <= rest + 32.0, "it starts out to the right of its place by less than 32: {r:?}");
    until(&mut rt, |rt| opacity(rt, key) > 0.995);
    assert!((rt.presented(key).unwrap().0[0] - rest).abs() < 0.5, "and rests against the edge");
    escape(&mut rt);
    let leave = until(&mut rt, |rt| rt.presented(key).is_none());
    assert!(leave <= 150.0, "it leaves in about a tick and a half: {leave}");
}

#[test]
fn under_reduce_motion_a_sheet_does_not_slide() {
    let mut rt = item("sheet", true);
    press(&mut rt, "sheet-open");
    rt.frame(1.0 / 60.0);
    let r = rt.presented("sheet-demo-sheet").unwrap().0;
    assert!((r[0] + r[2] - W).abs() < 0.5, "it is against the edge from the first frame: {r:?}");
}

/// A floating surface (a menu or a popover): faded and a little small on its first frame, there in about 150 ms, gone in less.
fn floating(item_name: &str, trigger: &str, surface: &str) {
    let mut rt = item(item_name, false);
    press(&mut rt, trigger);
    rt.frame(1.0 / 60.0);
    let (first, o) = (rt.presented(surface).unwrap_or_else(|| panic!("{surface} is not mounted")).0, opacity(&rt, surface));
    assert!(o > 0.0 && o < 0.75, "{surface} starts faded: {o}");
    let arrive = until(&mut rt, |rt| opacity(rt, surface) > 0.995);
    let rest = rt.presented(surface).unwrap().0;
    assert!((100.0..=190.0).contains(&arrive), "{surface} arrives in about 150 ms: {arrive}");
    assert!(first[2] < rest[2] && first[2] > rest[2] * 0.97, "{surface} grows from 0.98, not 0.97 or 0.9: {} of {}", first[2], rest[2]);
    escape(&mut rt);
    let leave = until(&mut rt, |rt| rt.presented(surface).is_none());
    assert!(leave < arrive, "{surface} leaves ({leave} ms) quicker than it arrived ({arrive} ms)");
    let mut still = item(item_name, true);
    press(&mut still, trigger);
    still.frame(1.0 / 60.0);
    assert_eq!(still.presented(surface).unwrap().0[2], rest[2], "{surface} does not grow under Reduce Motion");
    assert!(opacity(&still, surface) < 1.0, "{surface} still fades under Reduce Motion");
}

#[test]
fn a_dropdown_menu_fades_in_and_grows_from_098_in_150ms() {
    floating("dropdown_menu", "dropdown-demo-trigger", "dropdown-demo-content");
}

#[test]
fn a_popover_fades_in_and_grows_from_098_in_150ms() {
    floating("popover", "popover-demo-trigger", "popover-demo-panel");
}

fn hover(rt: &mut Runtime<App>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no {key}"));
    rt.pointer_move(x, y);
}

fn shown(rt: &Runtime<App>) -> bool {
    rt.help_tooltip().is_some()
}

#[test]
fn a_tooltip_opens_after_600ms_of_rest_and_at_once_within_400ms_of_the_last() {
    let mut rt = item("tooltip", false);
    hover(&mut rt, "tooltip-trigger");
    let open = until(&mut rt, shown);
    assert!((590.0..=640.0).contains(&open), "opens after 600 ms of rest: {open}");
    // The gap to its element is 4 points.
    let (_, tip) = rt.help_tooltip().unwrap();
    let trigger = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("tooltip-trigger")).unwrap().rect;
    let gap = (tip[1] - (trigger[1] + trigger[3])).abs().min((trigger[1] - (tip[1] + tip[3])).abs());
    assert!((gap - 4.0).abs() < 0.6, "4 points from its element: {gap} ({tip:?} vs {trigger:?})");
    // Away: it hides; back within 400 ms it opens at once.
    rt.pointer_move(5.0, 5.0);
    let hidden = until(&mut rt, |rt| !shown(rt));
    assert!(hidden < 300.0, "it hides when the pointer leaves: {hidden}");
    for _ in 0..12 {
        rt.frame(1.0 / 60.0);
    }
    hover(&mut rt, "tooltip-trigger");
    let again = until(&mut rt, shown);
    assert!(again < 100.0, "within the reopen window it opens at once: {again}");
    // Long after, the full wait again.
    rt.pointer_move(5.0, 5.0);
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
    hover(&mut rt, "tooltip-trigger");
    let late = until(&mut rt, shown);
    assert!(late > 500.0, "after the window closes it waits again: {late}");
}
