//! Slate is flat on purpose: a hairline instead of a lit edge, one flat ink, no grain and no texture. It keeps T3-like measurements
//! (values adapted from T3 Code, MIT, Copyright (c) 2026 T3 Tools Inc.) and its identity colour is a teal that passes the same contrast.

use rune_ui_style::{Op, contrast, over, plan};
use rune_ui_themes::by_name;

fn both() -> [rune_ui_style::Theme; 2] {
    [false, true].map(|dark| by_name("slate", dark).expect("slate is shipped"))
}

#[test]
fn slate_measures_like_the_tool_look_it_adapts() {
    for t in both() {
        assert_eq!(t.name, "slate");
        assert_eq!(t.ty.sm.size, 12.0, "metadata is 12");
        assert_eq!(t.ty.base.size, 14.0, "almost everything is 14");
        assert_eq!(t.ty.md.size, 14.0);
    }
}

#[test]
fn slate_pages_are_near_white_and_pure_black() {
    let [light, dark] = both();
    assert!(rune_ui_style::lightness(light.c.page.bg) > 0.98);
    assert!(rune_ui_style::lightness(dark.c.page.bg) < 0.01);
}

#[test]
fn slate_inks_are_flat_and_in_the_identity_colour() {
    for t in both() {
        let ops = plan(&t.mat.ink.base);
        let (top, bottom) = ops
            .iter()
            .find_map(|o| if let Op::Gradient { top, bottom } = o { Some((*top, *bottom)) } else { None })
            .expect("the ink is drawn as a gradient whose two ends are the same colour");
        assert_eq!(top, bottom, "flat ink");
        assert_eq!(t.c.primary.bg, over(t.c.page.bg, top), "the ink is the primary colour");
        assert!(contrast(t.c.primary.fg, bottom) >= 4.5, "its words read");
        assert!(contrast(t.c.ring, t.c.page.bg) >= 3.0, "its focus ring is seen");
    }
}

#[test]
fn slate_draws_no_grain_and_no_texture() {
    let v: serde_json::Value = serde_json::from_str(rune_ui_themes::SLATE).unwrap();
    for mode in ["light", "dark"] {
        for key in ["grain", "texture", "well-blur"] {
            assert_eq!(v["modes"][mode]["number"][key]["$value"], 0, "{mode} {key}");
        }
    }
}

#[test]
fn slate_disabled_controls_fade_to_64_percent() {
    for t in both() {
        assert_eq!(t.control.disabled, 0.64);
    }
}
