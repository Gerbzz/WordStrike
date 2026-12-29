use serde_json::{Value, json};

use crate::WordApp;

/// Permanently dead, offline-refused, or no-op stub commands excluded from user pickers
/// (Command Search, Customize Ribbon, Customize Quick Access Toolbar, and Customize Keyboard).
pub(crate) const DEAD_COMMANDS: [&str; 5] = [
    "references.researcher",
    "design.effects",
    "ui.checkForUpdates",
    "help.checkForUpdates",
    "ui.citations.provider",
];

/// Returns `true` for commands that are permanently dead/stubbed and must never appear in user UI.
pub(crate) fn is_dead_command(id: &str) -> bool {
    DEAD_COMMANDS.contains(&id)
}

/// The commands no search lists: language-pack commands need a pack selected in Language settings,
/// and offline/no-op/disabled stub commands are excluded so Command Search stays 100% actionable.
pub(crate) const NOT_IN_SEARCH: [&str; 6] = [
    "proof.installPack",
    "proof.removePack",
    "references.researcher",
    "design.effects",
    "ui.checkForUpdates",
    "help.checkForUpdates",
];

/// What Search lists before anything is typed: common commands (#819).
pub(crate) const SEARCH_SUGGESTIONS: [&str; 3] = ["review.spelling", "review.wordCount", "file.print"];

/// Search's "Find … in the document": the Navigation pane opens on its results for `text`.
pub(crate) fn find_in_navigation_pane(app: &mut WordApp, ctx: &egui::Context, text: &str) {
    let qid = app.window_id("nav_query");
    app.nav_query = text.to_string();
    ctx.data_mut(|d| d.insert_temp(qid, text.to_string()));
    app.ui.nav_tab = "results".into();
    let _ = app.run("view.navigationPane", json!({"value": true}));
    if !text.is_empty() {
        let _ = app.run("edit.find", json!({"text": text}));
        app.nav_results_gen = Some(app.session.find.results_gen);
    } else {
        app.session.find.clear_results();
        app.nav_results_gen = None;
    }
}

/// Go To's page box as `edit.goto` params: empty steps one page on, `+n` / `-n` move from the
/// current page, a number is that page. `None` for anything else.
pub(super) fn goto_page(text: &str) -> Option<Value> {
    let t = text.trim().replace('\u{2212}', "-");
    if t.is_empty() {
        return Some(json!({"pageBy": 1}));
    }
    if let Some(rest) = t.strip_prefix('+') {
        return rest.parse::<i64>().ok().filter(|n| *n >= 0).map(|n| json!({"pageBy": n}));
    }
    if t.starts_with('-') {
        return t.parse::<i64>().ok().map(|n| json!({"pageBy": n}));
    }
    t.parse::<u64>().ok().filter(|n| *n >= 1).map(|n| json!({"page": n}))
}
