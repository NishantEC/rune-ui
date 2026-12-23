//! The overlays' motion, sampled frame by frame: what an overlay does in its first 50 ms, 100 ms and when settled, on the real runtime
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

fn settle<S: 'static>(rt: &mut Runtime<S>) {
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
}

fn press<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no {key} to press"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
}


/// Milliseconds (to the frame) until `done` holds; 9999 if it never does within two seconds.
fn until<S: 'static>(rt: &mut Runtime<S>, mut done: impl FnMut(&Runtime<S>) -> bool) -> f32 {
    for i in 1..=120 {
        rt.frame(1.0 / 60.0);
        if done(rt) {
            return i as f32 * 1000.0 / 60.0;
        }
    }
    9999.0
}

fn opacity<S: 'static>(rt: &Runtime<S>, key: &str) -> f32 {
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
    settle(&mut rt);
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
    // This one deletes: the keyboard is on the safe answer, and Return gives it.
    assert_eq!(rt.presented_focus_key(), Some("alert-demo-cancel"));
    rt.key(KeyEvent { key: Key::Enter, mods: Mods::default() });
    assert!(until(&mut rt, |rt| rt.presented("alert-demo-dialog").is_none()) <= 200.0);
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
    settle(&mut rt);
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

// ---- a stacked toast stack, on an app of its own ----

mod stack {
    use super::*;
    use gallery::ui::base::overlay_root;
    use gallery::ui::button::Button;
    use gallery::ui::toast::{Position, ToastHost, ToastSpec, Toasts};
    use rune::{Cx, El, el};
    use rune_ui_style::{ButtonVariant, Theme};

    pub struct Mini {
        pub host: ToastHost,
        pub position: Position,
        pub gap: f32,
        pub stacked: bool,
    }

    fn mini_view(s: &Mini, cx: &mut Cx<Mini>) -> El {
        let t = Theme::from_json(rune_ui_themes::DEFAULT, false).unwrap().with_reduced_motion(cx.is_reduced_motion());
        let mut layer = Vec::new();
        Toasts::<Mini>::new("toasts", &s.host, |s: &mut Mini| &mut s.host).position(s.position).stacked(s.stacked).edge_gap(s.gap).mount(&t, &mut layer);
        let add = Button::<Mini>::new("add", "Add").variant(ButtonVariant::Secondary).on_press(|s: &mut Mini| {
            s.host.push(ToastSpec::new("A message").description("With a line under it").sticky());
        }).build(&t);
        overlay_root(el().w_full().h_full().padding(300.0).child(add), layer)
    }

    pub fn app(position: Position, gap: f32, stacked: bool, reduced: bool) -> Runtime<Mini> {
        set_headless(false);
        let s = Mini { host: ToastHost::new(), position, gap, stacked };
        let mut rt = Runtime::new(s, mini_view, (W, H), Env { system_dark: false, scale: 1.0 });
        rt.set_system_reduced_motion(reduced);
        settle(&mut rt);
        rt
    }

    pub fn rect(rt: &Runtime<Mini>, key: &str) -> [f32; 4] {
        rt.presented(key).unwrap_or_else(|| panic!("{key} is not drawn")).0
    }
}

#[test]
fn a_stacked_stack_folds_older_toasts_behind_the_newest_peeking_12_points_each_10_percent_smaller() {
    use stack::*;
    let mut rt = app(gallery::ui::toast::Position::TopTrailing, 52.0, true, false);
    for _ in 0..3 {
        rt.update(|s, _| {
            s.host.push(gallery::ui::toast::ToastSpec::new("A message").description("With a line under it").sticky());
        });
        settle(&mut rt);
    }
    let front = rect(&rt, "toasts-3");
    assert!((front[0] + front[2] - (W - 16.0)).abs() < 0.5 && (front[1] - (16.0 + 52.0)).abs() < 0.5, "the front toast is at the top right, 52 under the margin: {front:?}");
    assert_eq!(front[2], 360.0);
    for (key, step) in [("toasts-2", 1.0_f32), ("toasts-1", 2.0)] {
        let r = rect(&rt, key);
        let (want_w, peek) = (360.0 * (1.0 - 0.1 * step), 12.0 * step);
        assert!((r[2] - want_w).abs() < 0.6, "{key} is {step} steps smaller: {} (wanted {want_w})", r[2]);
        assert!(((r[1] + r[3]) - (front[1] + front[3]) - peek).abs() < 0.6, "{key} peeks {peek} past the front: {r:?} under {front:?}");
        assert!((r[0] + r[2] / 2.0 - (front[0] + front[2] / 2.0)).abs() < 0.6, "{key} stays centred behind it");
    }
    // The pointer on the stack spreads it into a list, 12 apart, newest on top, and leaving folds it again.
    let (x, y) = (front[0] + 40.0, front[1] + 20.0);
    rt.pointer_move(x, y);
    settle(&mut rt);
    let (a, b, c) = (rect(&rt, "toasts-3"), rect(&rt, "toasts-2"), rect(&rt, "toasts-1"));
    assert_eq!((a[2], b[2], c[2]), (360.0, 360.0, 360.0), "every toast is whole size: {a:?} {b:?} {c:?}");
    assert!((b[1] - (a[1] + a[3]) - 12.0).abs() < 0.6 && (c[1] - (b[1] + b[3]) - 12.0).abs() < 0.6, "12 points apart, newest on top: {a:?} {b:?} {c:?}");
    assert!(rt.state.host.paused(), "and the timers stop");
    rt.pointer_move(5.0, 5.0);
    settle(&mut rt);
    assert!((rect(&rt, "toasts-2")[2] - 324.0).abs() < 0.6, "the pointer leaving folds it");
}

#[test]
fn a_stacked_toast_slides_in_from_its_edge_over_half_a_second_and_leaves_in_less() {
    use stack::*;
    let mut rt = app(gallery::ui::toast::Position::TopTrailing, 0.0, true, false);
    press(&mut rt, "add");
    rt.frame(1.0 / 60.0);
    let first = rect(&rt, "toasts-1");
    assert!(first[0] > W - 16.0 - 360.0 + 150.0, "its first frame is well out toward the right edge: {first:?}");
    assert!(opacity(&rt, "toasts-1") < 0.6, "and faded");
    let arrive = until(&mut rt, |rt| (rt.presented("toasts-1").unwrap().0[0] - (W - 16.0 - 360.0)).abs() < 0.2 && opacity(rt, "toasts-1") > 0.995);
    assert!((300.0..=560.0).contains(&arrive), "it lands within the half second: {arrive}");
    rt.update(|s, _| {
        s.host.dismiss(1);
    });
    let leave = until(&mut rt, |rt| rt.presented("toasts-1").is_none());
    assert!(leave <= 340.0, "it leaves in about 0.3 s: {leave}");
}

#[test]
fn under_reduce_motion_a_stacked_toast_does_not_slide() {
    use stack::*;
    let mut rt = app(gallery::ui::toast::Position::TopTrailing, 0.0, true, true);
    press(&mut rt, "add");
    rt.frame(1.0 / 60.0);
    let r = rect(&rt, "toasts-1");
    assert!((r[0] - (W - 16.0 - 360.0)).abs() < 0.5, "it is in place from the first frame: {r:?}");
    assert!(opacity(&rt, "toasts-1") < 1.0, "and fades");
}

#[test]
fn the_flat_list_is_unchanged_without_stacked_and_every_position_has_a_corner() {
    use gallery::ui::toast::Position;
    use stack::*;
    for (position, right, top) in [(Position::BottomTrailing, true, false), (Position::BottomLeading, false, false), (Position::TopTrailing, true, true), (Position::TopLeading, false, true)] {
        let mut rt = app(position, 0.0, false, false);
        for _ in 0..2 {
            rt.update(|s, _| {
                s.host.push(gallery::ui::toast::ToastSpec::new("A message").sticky());
            });
        }
        settle(&mut rt);
        let (a, b) = (rect(&rt, "toasts-1"), rect(&rt, "toasts-2"));
        assert_eq!(a[2], 360.0);
        assert!(if right { (a[0] + a[2] - (W - 16.0)).abs() < 0.5 } else { (a[0] - 16.0).abs() < 0.5 }, "{position:?} sits on the right side or the left: {a:?}");
        assert!(if top { (a[1].min(b[1]) - 16.0).abs() < 0.5 } else { ((a[1] + a[3]).max(b[1] + b[3]) - (H - 16.0)).abs() < 0.6 }, "{position:?} sits against the top or the bottom: {a:?} {b:?}");
        let newest_nearest_the_edge = if top { b[1] < a[1] } else { b[1] > a[1] };
        assert!(newest_nearest_the_edge, "{position:?}: the newest is {}: {a:?} {b:?}", if top { "first at the top" } else { "last at the bottom" });
    }
}

mod fold {
    use super::*;
    use gallery::ui::collapsible::Collapsible;
    use rune::{Cx, El, col, el, text};
    use rune_ui_style::Theme;

    pub struct Mini {
        pub open: bool,
    }

    fn mini_view(s: &Mini, cx: &mut Cx<Mini>) -> El {
        let t = Theme::from_json(rune_ui_themes::DEFAULT, false).unwrap().with_reduced_motion(cx.is_reduced_motion());
        let body = col().key("body").gap(8.0).child(text("One").key("l1").font(t.ty.base)).child(text("Two").key("l2").font(t.ty.base)).child(text("Three").key("l3").font(t.ty.base));
        let c = Collapsible::<Mini>::new("fold", "More", s.open).child(body).on_toggle(|s: &mut Mini| s.open = !s.open).build(&t);
        el().w_full().h_full().padding(100.0).child(col().w(320.0).child(c).child(el().key("after").w_full().h(10.0)))
    }

    pub fn app(open: bool, reduced: bool) -> Runtime<Mini> {
        set_headless(false);
        let mut rt = Runtime::new(Mini { open }, mini_view, (W, H), Env { system_dark: false, scale: 1.0 });
        rt.set_system_reduced_motion(reduced);
        settle(&mut rt);
        rt
    }

    pub fn after(rt: &Runtime<Mini>) -> f32 {
        rt.presented("after").unwrap().0[1]
    }
}

fn clipping(rt: &Runtime<fold::Mini>, key: &str) -> bool {
    rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key)).is_some_and(|e| e.clips)
}

#[test]
fn a_collapsible_opens_and_closes_on_one_200ms_height_tween_and_the_rows_below_follow_it() {
    use fold::*;
    let mut rt = app(false, false);
    let closed = after(&rt);
    press(&mut rt, "fold-trigger");
    rt.frame(1.0 / 60.0);
    let first = after(&rt) - closed;
    assert!(first > 15.0 && first < 45.0, "after one frame the rows below are about a third of the way down (of 88): {first}");
    assert!(clipping(&rt, "fold-content"), "the content is being wiped open");
    let settled = until(&mut rt, |rt| (after(rt) - closed - 88.0).abs() < 0.3);
    assert!((150.0..=220.0).contains(&settled), "it lands in about 200 ms: {settled}");
    rt.frame(1.0 / 60.0);
    assert!(!clipping(&rt, "fold-content"), "and nothing is masked at rest");
    press(&mut rt, "fold-trigger");
    rt.frame(1.0 / 60.0);
    let (mid, content) = (after(&rt) - closed, rt.presented("fold-content").map(|p| p.0[3]));
    assert!(mid < 80.0 && mid > 30.0, "closing is under way a frame in: {mid}");
    assert!(content.is_some_and(|h| h < 84.0), "the content's own slot shrinks with it: {content:?}");
    let shut = until(&mut rt, |rt| rt.presented("fold-content").is_none() && (after(rt) - closed).abs() < 0.3);
    assert!(shut <= 260.0, "it is shut in about 200 ms: {shut}");
}

#[test]
fn under_reduce_motion_a_collapsible_opens_and_closes_at_once() {
    use fold::*;
    let mut rt = app(false, true);
    let closed = after(&rt);
    press(&mut rt, "fold-trigger");
    rt.frame(1.0 / 60.0);
    assert!((after(&rt) - closed - 88.0).abs() < 0.3, "the rows below are in place on the first frame: {}", after(&rt) - closed);
    assert!(!clipping(&rt, "fold-content"));
    press(&mut rt, "fold-trigger");
    rt.frame(1.0 / 60.0);
    assert!(rt.presented("fold-content").is_none() && (after(&rt) - closed).abs() < 0.3, "and shut on the first frame");
}

// ---- the diff's sticky header, on an app of its own ----

mod sticky {
    use super::*;
    use gallery::ui::diff::{Change, Diff, FileDiff, HEADER_HEIGHT, Line};
    use rune::{Cx, El, ScrollSpec, col, el};
    use rune_ui_style::Theme;

    pub struct Mini {
        pub file: FileDiff,
        pub sticky: bool,
    }

    fn mini_view(s: &Mini, cx: &mut Cx<Mini>) -> El {
        let t = Theme::from_json(rune_ui_themes::DEFAULT, false).unwrap().with_reduced_motion(cx.is_reduced_motion());
        let d = Diff::<Mini>::new("d", &s.file, true).line_numbers(true).sticky_header(s.sticky).change(Change::Modified).copy_path(|_: &mut Mini| {}).on_open_path(|_: &mut Mini| {}).on_toggle(|_: &mut Mini| {}).build(&t);
        col().key("scroller").w_full().h_full().scroll(ScrollSpec { stick_bottom: false }).child(col().w_full().child(el().h(40.0)).child(d).child(el().h(600.0)))
    }

    pub fn app(sticky: bool) -> Runtime<Mini> {
        set_headless(false);
        let mut lines = vec![(Line::Hunk, "@@ -1,60 +1,60 @@".to_owned())];
        lines.extend((0..60).map(|i| (Line::Context, format!("let line_{i} = {i};"))));
        let file = FileDiff { path: "src/lib.rs".to_owned(), lines };
        let mut rt = Runtime::new(Mini { file, sticky }, mini_view, (W, 500.0), Env { system_dark: false, scale: 1.0 });
        settle(&mut rt);
        assert_eq!(HEADER_HEIGHT, 32.0);
        rt
    }

    pub fn header(rt: &Runtime<Mini>) -> [f32; 4] {
        rt.elements().into_iter().find(|e| e.key.as_deref() == Some("d-trigger")).expect("the fold button").rect
    }
}

#[test]
fn a_sticky_diff_header_stays_at_the_top_while_its_lines_scroll_under_it() {
    use sticky::*;
    for (on, stays) in [(true, true), (false, false)] {
        let mut rt = app(on);
        let at_rest = header(&rt)[1];
        rt.wheel(W / 2.0, 250.0, -400.0);
        settle(&mut rt);
        let after = header(&rt)[1];
        if stays {
            assert!(after < at_rest - 20.0, "it moved up from {at_rest} with the scroll");
            assert!(after < 6.0, "but holds the top of the viewport: {at_rest} -> {after}");
            assert!(after > -1.0, "and is not scrolled away: {after}");
        } else {
            assert!(after < -100.0, "without it the header scrolls away: {after}");
        }
    }
}
