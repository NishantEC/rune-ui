//! The one scroll bar: taken by its thumb it moves what it stands on, with a pointer and with a finger, and a finger's goes when it is let go.

mod common;

use gallery::App;
use gallery::ui::base::fingers;
use rune::Runtime;

fn frames(rt: &mut Runtime<App>, seconds: f64) {
    for _ in 0..(seconds / 0.016) as usize {
        rt.frame(0.016);
    }
}

fn down(rt: &Runtime<App>) -> f64 {
    rt.scroll_offset_f64("scroll-area").expect("the area scrolls").1
}

/// Scrolls a little with the wheel, then drags the thumb `key` by `by`.
fn scrolled_then_dragged(rt: &mut Runtime<App>, key: &str, by: f32) -> (f64, f64) {
    let area = rt.presented("scroll-area").expect("the area").0;
    rt.wheel(area[0] + 40.0, area[1] + 60.0, -10.0);
    frames(rt, 0.4);
    let before = down(rt);
    let r = rt.presented(key).expect("the thumb").0;
    let (x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
    rt.pointer_move(x, y);
    frames(rt, 0.3);
    rt.pointer_down(x, y);
    for k in 1..=5 {
        rt.pointer_move(x, y + by * k as f32 / 5.0);
        rt.frame(0.016);
    }
    (before, down(rt))
}

#[test]
fn a_bar_is_dragged_by_its_thumb_and_a_fingers_goes_when_it_is_let_go() {
    let mut rt = common::page("scroll_area", false);
    let (before, after) = scrolled_then_dragged(&mut rt, "thumb", 60.0);
    assert!(after > before + 40.0, "with a pointer: {before} to {after}");

    fingers(true);
    let mut rt = common::page("scroll_area", false);
    let (before, after) = scrolled_then_dragged(&mut rt, "thumb-hold", 60.0);
    assert!(after > before + 40.0, "with a finger: {before} to {after}");
    let hold = rt.presented("thumb-hold").expect("held").0;
    let at = (hold[0] + hold[2] / 2.0, hold[1] + hold[3] / 2.0);
    rt.pointer_up(at.0, at.1);
    frames(&mut rt, 2.0);
    // Gone: what is under it takes the touch now.
    rt.pointer_down(at.0, at.1);
    rt.pointer_move(at.0, at.1 - 40.0);
    rt.frame(0.016);
    assert_eq!(down(&rt), after, "one that is not seen is not dragged");
    rt.pointer_up(at.0, at.1 - 40.0);
    fingers(false);
}
