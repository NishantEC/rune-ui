use rune::text;
use rune_ui_style::State as Look;

use super::super::gallery::{Ctx, StoryItem, spec, specs};
use super::super::icons;
use super::super::tabs::{Activation, Tabs, TabsState, TabsVariant};

pub fn item<S: 'static>() -> StoryItem<S> {
    StoryItem::new("tabs", "Tabs", "structure").story("Line and contained", all::<S>).story("Pane, closable, manual and overflow", more::<S>).story("Document: open threads", document::<S>)
}

fn all<S: 'static>(c: &mut Ctx<S>) -> rune::El {
    let acc = c.access;
    let (t, g) = (c.t, c.g);
    let at: usize = g.choice("tabs", "0").parse().unwrap_or(0);
    let tabs = |k: &str| Tabs::<S>::new(format!("tabs-{k}"), "Project views").tab("Overview", None).icon(&icons::HOME).tab("Activity", Some(12)).tab("Settings", None).selected(at).on_change(move |s: &mut S, i| acc(s).choose("tabs", &i.to_string()));
    let words = ["The placeholder project at a glance.", "Twelve things happened this week.", "How the project behaves."];
    specs(t, vec![
        spec(t, "Line, with content", rune::col().w(420.0).child(tabs("line").content(text(words[at.min(2)]).font(t.ty.base).color(t.ink_muted())).build(t))),
        spec(t, "Hover and focus", rune::col().w(420.0).child(tabs("pinned").state(1, Look::FocusVisible).build(t))),
        spec(t, "Contained", tabs("contained").variant(TabsVariant::Contained).build(t)),
    ])
}

/// The open tabs of the closable demo, by name.
fn open(g: &super::super::gallery::GalleryState) -> Vec<String> {
    g.choice("tabs-open", "Overview,Changes,Subagent 1,Subagent 2,Subagent 3,Subagent 4,Subagent 5").split(',').map(str::to_owned).collect()
}

fn more<S: 'static>(c: &mut Ctx<S>) -> rune::El {
    let acc = c.access;
    let (t, g) = (c.t, c.g);
    let names = open(g);
    let at = g.index("tabs-closable", 0).min(names.len().saturating_sub(1));
    // A pane's header: compact, closable, the first tab permanent.
    let build = |key: &str, variant: TabsVariant, names: &[String], at: usize, state: Option<(usize, Look)>| {
        let mut tabs = Tabs::<S>::new(key.to_owned(), "Pane tabs").variant(variant).selected(at);
        for (i, n) in names.iter().enumerate() {
            tabs = tabs.tab(n.clone(), None);
            if i == 0 {
                tabs = tabs.permanent();
            }
        }
        if let Some((i, s)) = state {
            tabs = tabs.state(i, s);
        }
        tabs.on_change(move |s: &mut S, i| acc(s).choose("tabs-closable", &i.to_string())).on_close(move |s: &mut S, i| {
            let g = acc(s);
            let mut v = open(g);
            if i < v.len() && i > 0 {
                v.remove(i);
                g.choose("tabs-open", &v.join(","));
                let cur = g.index("tabs-closable", 0);
                g.choose("tabs-closable", &(if cur > i || cur >= v.len() { cur.saturating_sub(1) } else { cur }).to_string());
            }
        })
    };
    let few: Vec<String> = names.iter().take(3).cloned().collect();
    let pane = build("tabs-pane", TabsVariant::Pane, &few, at.min(2), None).build(t);
    let pane_hover = build("tabs-pane-hover", TabsVariant::Pane, &few, 0, Some((1, Look::Hover))).build(t);
    let manual = Tabs::<S>::new("tabs-manual", "Manual activation").tab("Overview", None).tab("Changes", Some(3)).tab("Files", None).selected(g.index("tabs-manual", 0)).activation(Activation::Manual).on_change(move |s: &mut S, i| acc(s).choose("tabs-manual", &i.to_string())).build(t);
    let state: TabsState = g.slot("tabs-overflow");
    let mut overflow = Tabs::<S>::new("tabs-overflow", "Subagents").variant(TabsVariant::Pane).selected(at).overflow(&state, move |s: &mut S| acc(s).slot_mut::<TabsState>("tabs-overflow"));
    for (i, n) in names.iter().enumerate() {
        overflow = overflow.tab(n.clone(), None);
        if i == 0 {
            overflow = overflow.permanent();
        }
    }
    let overflow = overflow.on_change(move |s: &mut S, i| acc(s).choose("tabs-closable", &i.to_string())).on_close(move |s: &mut S, i| {
        let g = acc(s);
        let mut v = open(g);
        if i > 0 && i < v.len() {
            v.remove(i);
            g.choose("tabs-open", &v.join(","));
            g.choose("tabs-closable", "0");
        }
    });
    let overflow = overflow.build_in(t, c.layer);
    specs(t, vec![
        spec(t, "Pane: compact, the first tab cannot close (Cmd+W on a tab closes it)", rune::col().w(360.0).child(pane)),
        spec(t, "Pane, hover shows the close button", rune::col().w(360.0).child(pane_hover)),
        spec(t, "Manual activation: arrows move focus, Return or Space chooses", rune::col().w(360.0).child(manual)),
        spec(t, "Overflow: what does not fit folds into More tabs", rune::col().w(300.0).child(overflow)),
    ])
}

/// The open threads of a workspace: a chip fused to the page under it, a mark, a close slot, a "+" after the last tab; the same
/// strip with tabs narrowed to fit; and with more tabs than fit, which scroll.
fn document<S: 'static>(c: &mut Ctx<S>) -> rune::El {
    use rune::{col, el, row};
    let acc = c.access;
    let (t, g) = (c.t, c.g);
    let names = ["Fix login", "Add tests", "Refactor the settings page", "Update the docs", "Plan the release", "Triage bugs", "Tidy the sidebar", "Rename the export command", "Speed up search", "Write the guide", "Check the colours", "Review the changes"];
    let build = |key: &'static str, count: usize, at: usize, hovered: Option<usize>, layer: &mut Vec<rune::El>| {
        let state: TabsState = g.slot(key);
        let mut tabs = Tabs::<S>::new(key, "Open threads").variant(TabsVariant::Document).selected(at).overflow(&state, move |s: &mut S| acc(s).slot_mut::<TabsState>(key));
        for (i, n) in names.iter().take(count).enumerate() {
            tabs = tabs.tab(*n, None);
            if i == 0 {
                tabs = tabs.leading(i, el().size(12.0, 12.0).fill(t.c.warning.bg).radius(6.0)).keep(i).trailing(i, glyph_dot(t));
            } else if i == 2 {
                tabs = tabs.trailing(i, glyph_dot(t));
            }
        }
        if let Some(i) = hovered {
            tabs = tabs.state(i, Look::Hover);
        }
        tabs.actions(row().size(28.0, 28.0).center().child(rune::text("+").font(t.ty.base).color(t.ink_muted()))).on_change(move |s: &mut S, i| acc(s).choose(key, &i.to_string())).on_close(|_: &mut S, _| {}).on_reorder(|_: &mut S, _, _| {}).on_close_hidden(|_: &mut S, _| {}).build_in(t, layer)
    };
    let at = |key: &str, from: usize, count: usize| g.index(key, from).min(count - 1);
    let wide = build("tabs-doc", 3, at("tabs-doc", 1, 3), None, c.layer);
    let narrow = build("tabs-doc-narrow", 4, at("tabs-doc-narrow", 1, 4), Some(2), c.layer);
    let many = build("tabs-doc-many", 12, at("tabs-doc-many", 6, 12), None, c.layer);
    specs(t, vec![
        spec(t, "Document: three tabs, the first kept open, one unread", col().w_full().max_w(760.0).fill(t.c.surface.bg).child(wide)),
        spec(t, "Document: four tabs narrowed to fit 620 points, the third under the pointer", col().w_full().max_w(620.0).fill(t.c.surface.bg).child(narrow)),
        spec(t, "Document: twelve tabs scroll; the button lists them all", col().w_full().max_w(760.0).fill(t.c.surface.bg).child(many)),
    ])
}

fn glyph_dot(t: &rune_ui_style::Theme) -> rune::El {
    rune::el().size(8.0, 8.0).radius(4.0).fill(t.c.primary.bg).a11y_hidden()
}
