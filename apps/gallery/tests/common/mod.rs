//! Shared by the gallery's tests: one item's page in a headless runtime.

use gallery::{App, apply_scene, set_headless, view};
use rune::{ElementInfo, Env, Runtime};

#[allow(dead_code)]
pub fn elements(item: &str, dark: bool) -> Vec<ElementInfo> {
    page(item, dark).elements()
}

/// The name assistive apps hear for the element with this key.
#[allow(dead_code)]
pub fn spoken(rt: &Runtime<App>, key: &str) -> Option<String> {
    fn find(v: &serde_json::Value, key: &str) -> Option<String> {
        if v["key"].as_str() == Some(key) {
            return v["name"].as_str().map(str::to_owned);
        }
        v["children"].as_array()?.iter().find_map(|c| find(c, key))
    }
    find(&serde_json::from_str(&rt.accessibility_json().to_string()).unwrap(), key)
}

pub fn page(item: &str, dark: bool) -> Runtime<App> {
    set_headless(true);
    let mut s = App::default();
    apply_scene(&mut s, &format!("item-{item}"));
    let mut s = s;
    s.g.scroll = false;
    let mut rt = Runtime::new(s, view, (1320.0, 6000.0), Env { system_dark: dark, scale: 1.0 });
    rt.frame(0.0);
    rt
}
