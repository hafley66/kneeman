//! Tiny counter + list view written in dioxus-rsx grammar, driven through egui by `egui_rsx!`.
//!
//! State model (the "intent-dam" from the game menu): the view only *reads* &AppState and pushes
//! intents into `out: &mut Vec<Msg>`. The caller drains `out` into state AFTER the ui pass. No
//! futures-signals, no runtime crate — expansion is plain egui calls.

use egui_rsx_macro::egui_rsx;

pub struct AppState {
    pub count: i32,
    pub rows: Vec<String>,
}

pub enum Msg {
    Inc,
}

/// Apply queued intents to state. Call this after the ui pass, not during it.
pub fn update(state: &mut AppState, out: &mut Vec<Msg>) {
    for msg in out.drain(..) {
        match msg {
            Msg::Inc => state.count += 1,
        }
    }
}

/// UNSTYLED view (Lab 1). No `stylesheet:` header, so the macro emits plain `Frame::group` +
/// `ui.label` calls — keeps screenshots 01/02/03 byte-identical. `ui`, `state`, `out` are the
/// ambient scope the expansion closes over.
pub fn view(ui: &mut egui::Ui, state: &AppState, out: &mut Vec<Msg>) {
    egui_rsx! {
        div { class: "panel",
            label { "count: {state.count}" }
            button { onclick: || out.push(Msg::Inc), "increment" }
            for name in &state.rows {
                label { "{name}" }
            }
            if state.count > 2 {
                label { "high" }
            }
        }
    }
}

/// STYLED view (Lab 2). Same structure plus a `.title` label, driven by `demo/styles.css`. The
/// `stylesheet:` header makes the macro resolve selectors against this static tree at expansion
/// time and bake computed egui values as literals (see expanded.rs).
pub fn view_styled(ui: &mut egui::Ui, state: &AppState, out: &mut Vec<Msg>) {
    egui_rsx! {
        stylesheet: "styles.css",
        div { class: "panel",
            label { class: "title", "rsx + css" }
            label { "count: {state.count}" }
            button { onclick: || out.push(Msg::Inc), "increment" }
            for name in &state.rows {
                label { "{name}" }
            }
            if state.count > 2 {
                label { "high" }
            }
        }
    }
}
