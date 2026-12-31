//! A modal never outgrows a small window: at 760 by 560 a tall Dialog or Sheet keeps its header and its footer wholly inside the
//! window and scrolls its body between them, and a short one is as tall as its content. The palette's long list says it goes on.

use gallery::ui;
use gallery::ui::command::{Command, CommandItem};
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TextEdit, col};
use rune_ui_style::Theme;

const W: f32 = 760.0;
const H: f32 = 560.0;

fn settle<S: 'static>(rt: &mut Runtime<S>) {
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
}

fn drawn<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap_or_else(|| panic!("{key} is not drawn")).0
}

fn theme() -> Theme {
    Theme::from_json(rune_ui_themes::DEFAULT, false).unwrap()
}

fn inside(r: [f32; 4], what: &str) {
    assert!(r[0] >= -0.5 && r[1] >= -0.5 && r[0] + r[2] <= W + 0.5 && r[1] + r[3] <= H + 0.5, "{what} is not wholly inside {W} x {H}: {r:?}");
}

struct Probe {
    rows: usize,
    side: ui::sheet::Side,
    edit: TextEdit,
    at: usize,
    room: Option<f32>,
}

fn rows(n: usize) -> Vec<El> {
    (0..n).map(|i| rune::text(format!("Row {i}")).key(format!("row{i}"))).collect()
}

fn dialog_view(p: &Probe, _: &mut Cx<Probe>) -> El {
    let t = theme();
    let mut layer = Vec::new();
    let save = ui::button::Button::<Probe>::new("d-save", "Save").build(&t);
    let mut d = ui::dialog::Dialog::<Probe>::new("d", "Commit").description("Everything that changed.").open(true).footer(vec![save]).on_close(|_: &mut Probe| {});
    for r in rows(p.rows) {
        d = d.child(r);
    }
    d.build(&t, &mut layer);
    ui::base::overlay_root(col().w_full().h_full(), layer)
}

fn sheet_view(p: &Probe, _: &mut Cx<Probe>) -> El {
    let t = theme();
    let mut layer = Vec::new();
    let save = ui::button::Button::<Probe>::new("s-save", "Save").build(&t);
    let mut s = ui::sheet::Sheet::<Probe>::new("s", "Details").description("Everything that changed.").side(p.side).size(900.0).open(true).footer(vec![save]).on_close(|_: &mut Probe| {});
    for r in rows(p.rows) {
        s = s.child(r);
    }
    s.build(&t, &mut layer);
    ui::base::overlay_root(col().w_full().h_full(), layer)
}

fn run(view: fn(&Probe, &mut Cx<Probe>) -> El, rows: usize, side: ui::sheet::Side) -> Runtime<Probe> {
    let mut rt = Runtime::new(Probe { rows, side, edit: TextEdit::default(), at: 0, room: None }, view, (W, H), Env { system_dark: false, scale: 1.0 });
    settle(&mut rt);
    rt
}

#[test]
fn a_tall_dialog_in_a_760_by_560_window_keeps_its_header_and_footer_whole_and_scrolls_its_body() {
    let rt = run(dialog_view, 60, ui::sheet::Side::Right);
    let (panel, head, body, foot) = (drawn(&rt, "d-dialog"), drawn(&rt, "d-header"), drawn(&rt, "d-body"), drawn(&rt, "d-footer"));
    inside(panel, "the dialog");
    inside(head, "the header");
    inside(foot, "the footer");
    assert!(foot[1] >= body[1] + body[3] - 0.5, "the footer is under the body");
    assert!(drawn(&rt, "d-save")[1] + drawn(&rt, "d-save")[3] <= H, "the Save button is in the window");
    assert!(drawn(&rt, "row59")[1] > body[1] + body[3], "the last rows are past the body's edge: they scroll");
}

#[test]
fn a_short_dialog_is_as_tall_as_its_content() {
    let rt = run(dialog_view, 2, ui::sheet::Side::Right);
    let panel = drawn(&rt, "d-dialog");
    inside(panel, "the dialog");
    assert!(panel[3] < 300.0, "two rows do not stretch the panel: {panel:?}");
    let body = drawn(&rt, "d-body");
    assert!(drawn(&rt, "row1")[1] + drawn(&rt, "row1")[3] <= body[1] + body[3] + 0.5, "and nothing scrolls");
}

#[test]
fn a_tall_side_sheet_and_a_tall_bottom_sheet_keep_their_footer_in_the_window() {
    for side in [ui::sheet::Side::Right, ui::sheet::Side::Left, ui::sheet::Side::Bottom] {
        let rt = run(sheet_view, 60, side);
        let (panel, head, body, foot) = (drawn(&rt, "s-sheet"), drawn(&rt, "s-header"), drawn(&rt, "s-body"), drawn(&rt, "s-footer"));
        inside(panel, &format!("the {side:?} sheet"));
        inside(head, &format!("the {side:?} sheet's header"));
        inside(foot, &format!("the {side:?} sheet's footer"));
        assert!(foot[1] >= body[1] + body[3] - 0.5, "{side:?}: the footer is under the body");
        assert!(drawn(&rt, "row59")[1] > body[1] + body[3], "{side:?}: the body scrolls");
    }
}

fn palette_view(p: &Probe, _: &mut Cx<Probe>) -> El {
    let t = theme();
    let items: Vec<CommandItem> = (0..p.rows).map(|i| CommandItem::new(format!("c{i}"), format!("Command {i}"), "Actions")).collect();
    let mut palette = Command::<Probe>::new("pal", &p.edit, |s: &mut Probe| &mut s.edit).items(&items).highlight(p.at).on_highlight(|s: &mut Probe, i| s.at = i).hint("↩", "Open");
    if let Some(room) = p.room {
        palette = palette.room(room);
    }
    col().w_full().h_full().child(palette.build(&t))
}

#[test]
fn a_long_palette_list_ends_clear_of_its_bottom_fade_and_a_short_one_has_no_extra_padding() {
    let t = theme();
    let mut rt = run(palette_view, 40, ui::sheet::Side::Right);
    let list = drawn(&rt, "pal-list");
    assert!((list[3] - 360.0).abs() < 0.5, "the list is its 360 points: {list:?}");
    let (x, y) = (list[0] + list[2] / 2.0, list[1] + list[3] / 2.0);
    rt.pointer_move(x, y);
    for _ in 0..20 {
        rt.wheel(x, y, -2000.0);
        settle(&mut rt);
    }
    let last = drawn(&rt, "pal-c39");
    let fade = t.space.at(5.0);
    assert!(last[1] + last[3] <= list[1] + list[3] - fade + 0.5, "at the end the last row ({:?}) is above the fade of {fade} in {list:?}", last);
    let rt = run(palette_view, 3, ui::sheet::Side::Right);
    let (list, last) = (drawn(&rt, "pal-list"), drawn(&rt, "pal-c2"));
    assert!(list[1] + list[3] - (last[1] + last[3]) < t.space.at(3.0), "a short list keeps its ordinary padding: {list:?} {last:?}");
}

#[test]
fn the_row_return_takes_is_in_sight_and_a_low_window_gets_a_shorter_list() {
    let t = theme();
    let fade = t.space.at(5.0);
    let mut rt = run(palette_view, 40, ui::sheet::Side::Right);
    for room in [None, Some(240.0)] {
        rt.update(move |s, _| (s.room, s.at) = (room, 0));
        settle(&mut rt);
        if let Some(room) = room {
            let panel = drawn(&rt, "pal");
            assert!((panel[3] - room).abs() < 3.0, "the panel is as high as it may be: {panel:?}");
        }
        rt.update(|_, tx| tx.focus("pal-input", true));
        settle(&mut rt);
        // Down past the last one, so that it wraps, and up again the same way.
        for key in [Key::Down, Key::Up] {
            for _ in 0..41 {
                rt.key(KeyEvent { key: key.clone(), mods: Mods::default() });
                settle(&mut rt);
                let at = rt.state.at;
                let (list, row) = (drawn(&rt, "pal-list"), drawn(&rt, &format!("pal-c{at}")));
                assert!(row[1] >= list[1] - 0.5 && row[1] + row[3] <= list[1] + list[3] - fade + 0.5, "row {at} is seen, clear of the fade: {row:?} in {list:?}");
                assert!(at != 0 || drawn(&rt, "pal-list-0")[1] >= list[1] - 0.5, "with the first row its heading shows");
            }
        }
    }
}
