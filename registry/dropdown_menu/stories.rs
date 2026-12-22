use rune_ui_style::ButtonVariant;

use super::super::gallery::{Ctx, StoryItem, spec, specs};
use super::super::button::Button;
use super::super::dropdown_menu::{DropdownMenu, DropdownMenuItem};
use super::super::icons;
use super::super::popup::Entry;
use super::super::portrait::Portrait;

pub fn item<S: 'static>() -> StoryItem<S> {
    StoryItem::new("dropdown_menu", "DropdownMenu", "overlays").story("Account menu", all::<S>).story("Long menu", long::<S>)
}

/// A menu with more rows than a fixed cap would show: it is as tall as its rows, opens on the side with more room, and scrolls only
/// past that. Open near the top of a small window it hangs below; open near the bottom it goes above.
fn long<S: 'static>(c: &mut Ctx<S>) -> rune::El {
    let acc = c.access;
    let (t, g) = (c.t, c.g);
    let menu_at = |key: &'static str, words: &'static str, cap: Option<f32>, c: &mut Ctx<S>| {
        let trigger = Button::<S>::new(format!("{key}-open"), words).variant(ButtonVariant::Secondary).trailing_icon(&icons::CHEVRON_DOWN).on_press(move |s: &mut S| acc(s).toggle_open(key)).build(t);
        let mut m = DropdownMenu::<S>::new(key).trigger(trigger).open(g.is_open(key)).on_close(move |s: &mut S| acc(s).close(key)).min_width(220.0).label("Thread");
        if let Some(h) = cap {
            m = m.max_height(h);
        }
        for (i, w) in LONG.iter().enumerate() {
            m = m.item(DropdownMenuItem::new(*w).key(format!("{key}-row{i}")));
        }
        m.danger_item(DropdownMenuItem::new("Remove thread…").key(format!("{key}-remove"))).build(t, c.layer)
    };
    let top = menu_at("dropdown-long", "Thread menu", None, c);
    // A tall gap puts this trigger near the bottom of a small window once the page is scrolled to it.
    let low = rune::col().gap(480.0).child(rune::el().h(1.0)).child(menu_at("dropdown-long-low", "Thread menu, low on the page", None, c));
    let capped = menu_at("dropdown-long-capped", "Capped at 200", Some(200.0), c);
    specs(t, vec![spec(t, "Long menu (as tall as its rows; it scrolls only past the room the window leaves)", top), spec(t, "Long menu, trigger low on the page (it opens upward)", low), spec(t, ".max_height(200.0) keeps a cap you chose", capped)])
}

const LONG: [&str; 18] = ["Open in new window", "Rename", "Pin", "Mark unread", "Copy link", "Copy thread id", "Duplicate", "Move to project", "Add to cats", "Export as Markdown", "Export as JSON", "Archive", "Unarchive", "Share", "Show in folder", "Open worktree", "Compact", "Fork from here"];

fn all<S: 'static>(c: &mut Ctx<S>) -> rune::El {
    let acc = c.access;
    let (t, g) = (c.t, c.g);
    let open = g.is_open("dropdown-demo");
    let trigger = Button::<S>::new("dropdown-trigger", "Account").variant(ButtonVariant::Secondary).trailing_icon(&icons::CHEVRON_DOWN).on_press(move |s: &mut S| acc(s).toggle_open("dropdown-demo")).build(t);
    let menu = DropdownMenu::<S>::new("dropdown-demo")
        .trigger(trigger)
        .open(open)
        .on_close(move |s: &mut S| acc(s).close("dropdown-demo"))
        .min_width(200.0)
        .label("Placeholder workspace")
        .item(DropdownMenuItem::new("Profile").icon(&icons::USER).shortcut("⇧⌘P"))
        .item(DropdownMenuItem::new("Settings").icon(&icons::GEAR).shortcut("⌘,"))
        .item(DropdownMenuItem::new("Notifications").icon(&icons::BELL).checked(true))
        .item(DropdownMenuItem::new("Billing").disabled(true))
        .danger_item(DropdownMenuItem::new("Sign out"))
        .build(t, c.layer);
    // Rows that lead with a picture: a portrait for each person, a swatch for the colour.
    let who = g.choice("dropdown-people", "asha");
    let face = |k: &str, name: &str| Portrait::new(format!("dropdown-people-{k}-face"), name.to_owned(), 20.0).decorative(true).build(t);
    // Built in a 20 point box like the portraits, so every label starts at the same place.
    let swatch = rune::row().size(20.0, 20.0).center().child(rune::el().size(12.0, 12.0).radius(6.0).fill(t.identity().solid));
    let person = |k: &'static str, name: &str| DropdownMenuItem::new(name.to_owned()).key(format!("dropdown-people-{k}")).image(face(k, name)).checked(who == k).on_select(move |s: &mut S| acc(s).choose("dropdown-people", k));
    let people_trigger = Button::<S>::new("dropdown-people-open", "Assign to").variant(ButtonVariant::Secondary).trailing_icon(&icons::CHEVRON_DOWN).on_press(move |s: &mut S| acc(s).toggle_open("dropdown-people")).build(t);
    let people = DropdownMenu::<S>::new("dropdown-people")
        .trigger(people_trigger)
        .open(g.is_open("dropdown-people"))
        .on_close(move |s: &mut S| acc(s).close("dropdown-people"))
        .min_width(220.0)
        .label("Assign to")
        .item(person("asha", "Asha"))
        .item(person("lee", "Lee"))
        .item(DropdownMenuItem::new("Identity colour").image(swatch).shortcut("⌥ ⌘ I"))
        .build(t, c.layer);
    let deep_trigger = Button::<S>::new("dropdown-deep-open", "Project").variant(ButtonVariant::Secondary).trailing_icon(&icons::CHEVRON_DOWN).on_press(move |s: &mut S| {
        let g = acc(s);
        g.choose("dropdown-deep", "");
        g.toggle_open("dropdown-deep");
    });
    let row = |k: &str, w: &str| DropdownMenuItem::<S>::new(w.to_owned()).key(format!("dropdown-deep-{k}"));
    let deep = DropdownMenu::<S>::new("dropdown-deep")
        .trigger(deep_trigger.build(t))
        .dense(true)
        .open(g.is_open("dropdown-deep"))
        .on_close(move |s: &mut S| acc(s).close("dropdown-deep"))
        .beside(Some(g.choice("dropdown-deep", "")).filter(|k| !k.is_empty()), move |s: &mut S, to| acc(s).choose("dropdown-deep", to.as_deref().unwrap_or("")))
        .item(row("new", "New thread"))
        .item(row("move", "Move to").rows(vec![Entry::Row(row("home", "Home")), Entry::Row(row("acme", "Acme").on_select(move |s: &mut S| acc(s).choose("dropdown-moved", "acme")))]))
        .item(row("copy", "Copy path").on_select_tx(|_: &mut S, tx| tx.copy("/Users/example/acme-api")))
        .item(row("old", "Archived").rows(vec![Entry::Row(row("login", "Fix the login form on the sign-up page"))]))
        .build(t, c.layer);
    specs(t, vec![spec(t, "Rows that open a list beside them; .dense(true), for a menu over a sidebar", deep), spec(t, "Trigger (press it: the menu floats over the page)", menu), spec(t, "Rows that lead with a picture or an element", people)])
}
