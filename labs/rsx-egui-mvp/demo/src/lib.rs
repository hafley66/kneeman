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

/// XP/Luna scene (Lab 3). A window: Luna-gradient title bar, a raised bevel button (inverts when
/// pressed), and an etched groupbox — driven by `demo/xp.css`. Exercises the two new properties:
/// multi-layer inset `box-shadow` (bevel stacks) and `background: linear-gradient(...)`. No state;
/// the button's press/hover bevels are chosen from its egui `Response` at render time.
pub fn view_xp(ui: &mut egui::Ui) {
    egui_rsx! {
        stylesheet: "xp.css",
        div { class: "window",
            div { class: "title-bar",
                label { class: "title-text", "My XP Window" }
            }
            div { class: "window-body",
                label { "A raised 3D button:" }
                button { "OK" }
                div { class: "groupbox",
                    label { class: "legend", "Options" }
                    label { "item one" }
                    label { "item two" }
                }
            }
        }
    }
}

/// Flexbox layout scene (Lab 4). A column-flex root (`.flex-root`) holds a full-width header
/// (column-flex + default `align-items: stretch` makes it span the cross axis), a row-flex
/// toolbar, and a content-row where `.fixed` (100px) sits beside `.grow` (`flex-grow: 1` fills
/// the remainder). Driven by `demo/flex.css`; `display: flex` lowers to `egui_flex::Flex`.
pub fn view_flex(ui: &mut egui::Ui) {
    egui_rsx! {
        stylesheet: "flex.css",
        div { class: "flex-root",
            div { class: "header", label { "flex: column -> row -> grow" } }
            div { class: "toolbar",
                button { "Cut" }
                button { "Copy" }
                button { "Paste" }
            }
            div { class: "content-row",
                div { class: "fixed", label { "fixed 100px" } }
                div { class: "grow",  label { "grows to fill" } }
            }
        }
    }
}
