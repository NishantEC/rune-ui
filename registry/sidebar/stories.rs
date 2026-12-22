use rune::{El, row, text};
use rune_ui_style::{State as Look, Tone, weight};

use super::super::base::{Shape, States, glyph, paint_state, spinner_in};
use super::super::gallery::{Ctx, StoryItem, spec, specs};
use super::super::icons;
use super::super::portrait::{Activity, Portrait};
use super::super::sidebar::{Selected, Sidebar, SidebarItem};

pub fn item<S: 'static>() -> StoryItem<S> {
    StoryItem::new("sidebar", "Sidebar", "structure").story("An app's side column", all::<S>).story("Threads: parts in the second line, unread, a swapping end, nested", parts::<S>).story("Dense, beside a roomy page", dense::<S>)
}

fn all<S: 'static>(c: &mut Ctx<S>) -> rune::El {
    let (t, g, acc) = (c.t, c.g, c.access);
    let at = g.choice("sidebar", "home");
    let item = |k: &'static str, label: &str| {
        let key = k.to_owned();
        SidebarItem::<S>::new(format!("sidebar-{k}"), label.to_owned()).selected(at == k).on_press(move |s: &mut S| acc(s).choose("sidebar", &key))
    };
    let bar = Sidebar::<S>::new("sidebar")
        .header(text("Placeholder").font(weight(t.ty.md, t.ty.semibold)).color(t.ink()))
        .group(None, vec![item("home", "Home").icon(&icons::HOME), item("inbox", "Inbox").icon(&icons::INBOX).count(4), item("calendar", "Calendar").icon(&icons::CALENDAR).state(Look::Hover)])
        .group(Some("Projects"), vec![item("app", "placeholder-app").icon(&icons::FOLDER), item("docs", "placeholder-docs").icon(&icons::FOLDER).count(12)])
        .footer(text("someone@example.com").font(t.ty.sm).color(t.ink_muted()))
        .build(t);
    let open = g.choice("sidebar-task", "t2");
    let task = |k: &'static str, label: &str, word: &str| {
        let key = k.to_owned();
        SidebarItem::<S>::new(format!("sidebar-{k}"), label.to_owned()).selected(open == k).description(word.to_owned()).on_press(move |s: &mut S| acc(s).choose("sidebar-task", &key))
    };
    let dot = |c| rune::el().size(8.0, 8.0).radius(4.0).fill(c);
    let tasks = Sidebar::<S>::new("sidebar-tasks")
        .list(Some("Today"), "Tasks from today", vec![
            task("t1", "Retry failed pages", "Running").lead(spinner_in(t, t.control.icon, t.ink_muted(), "Running")),
            task("t2", "Upgrade the parser", "Done").lead(dot(t.c.success.solid)),
            task("third", "Delete old fixtures", "Needs you").lead(glyph(&icons::WARNING, t.control.icon, t.c.warning.fg)),
            task("t4", "Write the migration guide", "Pending").icon(&icons::FILE_TEXT),
        ])
        .build(t);
    // Two-line rows: a portrait, a title over a second line, a count and a trailing pill; the current one raised; a button row.
    let people = g.choice("sidebar-people", "p1");
    let pill = |words: &str| rune::row().h(20.0).px(t.space.at(2.0)).center().radius(10.0).fill(t.c.selected).child(text(words.to_owned()).font(weight(t.ty.xs, t.ty.medium)).color(t.ink_muted()).a11y_hidden());
    let person = |k: &'static str, name: &str, sub: &str, a: Activity| {
        let key = k.to_owned();
        SidebarItem::<S>::new(format!("sidebar-{k}"), name.to_owned()).image(Portrait::new(format!("sidebar-{k}-face"), name.to_owned(), 28.0).state(a).ringed(true).under(t.c.surface.bg).decorative(true).build(t))
            .subtitle(sub.to_owned()).selected(people == k).selected_style(Selected::Raised).on_press(move |s: &mut S| acc(s).choose("sidebar-people", &key))
    };
    let two = Sidebar::<S>::new("sidebar-people-bar")
        .group(None, vec![SidebarItem::<S>::new("sidebar-new", "New task").icon(&icons::PLUS).button(true).on_press(|_: &mut S| {})])
        .list(Some("People"), "People", vec![
            person("p1", "Asha", "Fixing the login test", Activity::Working).count(3).count_label("3 unread").trail(pill("PR")),
            person("p2", "Lee", "Needs your answer", Activity::NeedsYou).trail(pill("2 min")),
            person("p3", "Sam", "Finished 10 minutes ago", Activity::None).count(12),
        ])
        .build(t);
    specs(t, vec![
        spec(t, "Header, two groups, footer (Calendar pinned to hover)", rune::col().h(400.0).child(bar)),
        spec(t, "A list of tasks: status marks lead each row; one list for assistive technology", rune::col().h(400.0).child(tasks)),
        spec(t, "Two lines: a portrait, a second line, a count, a trailing pill; the current row raised; New task is a button", rune::col().h(400.0).child(two)),
    ])
}

/// Words in a tone's own ink, then quiet words after them: the second line of a thread.
fn state_line(t: &rune_ui_style::Theme, tone: Tone, state: &str, rest: &str) -> El {
    row().gap(t.space.at(1.0)).min_w(0.0).child(text(state.to_owned()).font(weight(t.ty.sm, t.ty.medium)).color(tone.colors(t).1).truncate()).child(text(format!("· {rest}")).font(t.ty.sm).color(t.ink_faint()).truncate().min_w(0.0))
}

fn parts<S: 'static>(c: &mut Ctx<S>) -> rune::El {
    let (t, g, acc) = (c.t, c.g, c.access);
    let open = g.choice("sidebar-threads", "th2");
    let age = |words: &str| text(words.to_owned()).font(rune_ui_style::tabular(t.ty.xs)).color(t.ink_faint());
    let menu = |k: &str| {
        let face = row().key(format!("{k}-menu")).role("button").label("Thread options").help("Thread options").focusable(true).size(24.0, 24.0).center().radius(t.radius.sm).round_as(t);
        paint_state(face, &t.mat.ghost, States::default()).child(glyph(&icons::MORE, t.control.icon, t.ink_muted())).on_press(move |s: &mut S| acc(s).presses += 1)
    };
    let dot = |tone: Tone| rune::el().size(8.0, 8.0).radius(4.0).fill(tone.colors(t).1);
    let thread = |k: &'static str, title: &str, tone: Tone, state: &str, rest: &str, when: &str| {
        let key = k.to_owned();
        SidebarItem::<S>::new(format!("sidebar-{k}"), title.to_owned()).lead(dot(tone)).subtitle_el(state_line(t, tone, state, rest)).description(state.to_owned())
            .trail_swap(28.0, age(when), menu(&format!("sidebar-{k}"))).selected(open == k).selected_style(Selected::Raised).on_press(move |s: &mut S| acc(s).choose("sidebar-threads", &key))
    };
    let bar = Sidebar::<S>::new("sidebar-threads-bar")
        .list(Some("Threads"), "Threads", vec![
            thread("th1", "Fix the login redirect", Tone::Warning, "Needs you", "acme-web", "2m").unread(true),
            thread("th2", "Plan the release notes", Tone::Info, "Working", "example.com", "14m"),
            thread("th3", "Review ENG-123", Tone::Success, "Settled", "acme-web", "3d").state(Look::Hover),
            thread("th4", "Fix flaky tests", Tone::Info, "Working", "acme-web", "1h").indent(1),
        ])
        .build(t);
    specs(t, vec![spec(t, "Unread is bold; the state word has its own ink; the age gives way to a menu button under the pointer or focus (the third row is pinned to it); the last row is nested", rune::col().h(340.0).child(bar))])
}

/// The same column at its own tight size, whatever the window's density.
fn dense<S: 'static>(c: &mut Ctx<S>) -> rune::El {
    let (t, g, acc) = (c.t, c.g, c.access);
    let at = g.choice("sidebar-dense", "app");
    let item = |k: &'static str, label: &str| {
        let key = k.to_owned();
        SidebarItem::<S>::new(format!("sidebar-dense-{k}"), label.to_owned()).selected(at == k).on_press(move |s: &mut S| acc(s).choose("sidebar-dense", &key))
    };
    let bar = Sidebar::<S>::new("sidebar-dense").dense(true)
        .group(None, vec![item("new", "New thread").icon(&icons::PLUS), item("search", "Search").icon(&icons::SEARCH)])
        .group(Some("Projects"), vec![item("app", "placeholder-app").icon(&icons::FOLDER), item("docs", "placeholder-docs").icon(&icons::FOLDER).count(12)])
        .build(t);
    specs(t, vec![spec(t, ".dense(true): rows of 32, 2 apart, whatever the window's density", rune::col().h(240.0).child(bar))])
}
