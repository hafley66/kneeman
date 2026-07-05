//! Tiny counter + list view written in dioxus-rsx grammar, driven through egui by `egui_rsx!`.
//!
//! State model (the "intent-dam" from the game menu): the view only *reads* &AppState and pushes
//! intents into `out: &mut Vec<Msg>`. The caller drains `out` into state AFTER the ui pass. No
//! futures-signals, no runtime crate — expansion is plain egui calls.

use egui_rsx_macro::{component, egui_rsx};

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

/// SVG glyph scene (Lab 5 slice 2). A checked-checkbox: a 28x28 div whose
/// `background-image: svg-load("checkmark.svg", 4)` rasterizes the 7x7 source SVG at macro time
/// and paints the baked texture into the cell. The macro reads demo/checkmark.svg via resvg/usvg,
/// bakes the RGBA bytes as a literal, and the runtime uploads once via ctx.load_texture (cached
/// by an `OnceLock<TextureHandle>` static). resvg lives in the proc-macro only; the demo binary
/// (and any future wasm build) never links it.
pub fn view_xp_glyph(ui: &mut egui::Ui) {
    egui_rsx! {
        stylesheet: "xp.css",
        div { class: "window",
            div { class: "title-bar",
                label { class: "title-text", "SVG glyph demo" }
            }
            div { class: "window-body",
                div { class: "check" }
                label { "Enable XP look" }
            }
        }
    }
}

/// Pseudo-element scene (Lab 5 slice 3). A `.checkbox` div whose `::before` paints the etched
/// 13x13 checkbox square (white fill + 4-layer inset bevel) and `::after` paints a 7x7 checkmark
/// glyph via svg-load. The macro pre-pass extracts the ::before/::after rules (simplecss 0.2.2
/// has no pseudo-element support), resolves var()/calc() in their decls, matches the base
/// selector `.checkbox` against the div, and folds the decls into ElemStyles' before/after slots.
/// emit_element emits each slot as a virtual child div (block-flow stacking: ::before above the
/// label, ::after below).
pub fn view_xp_pseudo(ui: &mut egui::Ui) {
    egui_rsx! {
        stylesheet: "xp.css",
        div { class: "window",
            div { class: "title-bar",
                label { class: "title-text", "Pseudo-element demo" }
            }
            div { class: "window-body",
                div { class: "checkbox",
                    label { "Enable XP look" }
                }
            }
        }
    }
}

/// Top-level window chrome: Luna-gradient title bar (`.title-bar`) + body container
/// (`.window-body`). Children render inside the body. The title text is a string literal prop
/// (`&'static str`) to avoid per-frame allocation.
///
/// Lab 6 slice 2: `#[component]` autogenerates `XpWindowProps { title: &'static str }` + Default +
/// the `xp_window(ui, props, children)` wrapper. The fn below is the user body, renamed
/// `xp_window_def` by the macro; the wrapper destructures props and forwards.
#[component]
pub fn xp_window(
    ui: &mut egui::Ui,
    title: &'static str,
    children: impl FnOnce(&mut egui::Ui),
) {
    egui_rsx! {
        stylesheet: "xp.css",
        div { class: "window",
            div { class: "title-bar",
                label { class: "title-text", "{title}" }
            }
            div { class: "window-body",
                { children(ui) }
            }
        }
    }
}

/// XP-styled button. Pure presentational for Lab 6 (no onclick prop yet); click interactivity
/// would land as another prop field — `#[component]` would extend `XpButtonProps` automatically.
#[component]
pub fn xp_button(
    ui: &mut egui::Ui,
    label: &'static str,
    _children: impl FnOnce(&mut egui::Ui),
) {
    egui_rsx! {
        stylesheet: "xp.css",
        button { "{label}" }
    }
}

/// Fieldset-style group box (`.groupbox`) with an etched 2-tone border + caption (`.legend`).
/// Children render after the legend in source order.
#[component]
pub fn xp_group_box(
    ui: &mut egui::Ui,
    legend: &'static str,
    children: impl FnOnce(&mut egui::Ui),
) {
    egui_rsx! {
        stylesheet: "xp.css",
        div { class: "groupbox",
            label { class: "legend", "{legend}" }
            { children(ui) }
        }
    }
}

/// Component scene (Lab 6). The same visual shape as `view_xp` (window + title bar + button +
/// groupbox) but composed from the three `Xp*` components above instead of inlined rsx. Proves
/// the macro lowers `<XpWindow>...</XpWindow>` (slice 1) to plain function calls AND that
/// `#[component]` (slice 2) autogenerates the Props struct + wrapper that the lowering targets.
pub fn view_components(ui: &mut egui::Ui) {
    egui_rsx! {
        stylesheet: "xp.css",
        XpWindow { title: "Component scene",
            XpGroupBox { legend: "Buttons",
                XpButton { label: "OK" }
                XpButton { label: "Cancel" }
            }
        }
    }
}

// ===========================================================================
// Lab 7: reactivity.
//
// egui-rsx is immediate-mode: the macro emits code that runs every frame against the ambient
// `ui`. So `Mutable<T>::get()` inside an rsx block reads the latest value with zero wiring --
// the "reactivity" is just egui's existing per-frame re-execution. The ONE thing egui doesn't do
// automatically is wake up when idle: if no input is pending, egui sleeps. To make external
// mutations visible, the application (not the macro) wires `Mutable::signal` to
// `ctx.request_repaint()`. The lab test sidesteps this by driving frames manually via the
// kittest harness; the production wiring is documented in the README.
//
// Why this matters for the game: `rust-sim/shell/src/kneeman.rs` already holds the sim state in
// `Mutable<SimState>` (BehaviorSubject). The eventual godot-rsx bridge renders `egui_rsx!` blocks
// against that cell -- rsx reads `.get()`, the shell's existing signal subscription repaints on
// sim step. No new reactivity layer to build.
// ===========================================================================

/// Reactive counter scene (Lab 7). The view reads `counter.get()` every frame; the button
/// increments via `counter.set(counter.get() + 1)`. Pure immediate-mode reactivity -- no signal
/// subscription inside the view, no `use_state`, no diffing. External mutation of the Mutable
/// (e.g. from another thread, or the sim's fixed-step loop) is visible the next time the shell
/// drives a frame; in a real app the shell pairs this with a `signal -> request_repaint` wire so
/// egui actually runs that next frame instead of sleeping.
pub fn view_reactive(ui: &mut egui::Ui, counter: &futures_signals::signal::Mutable<i32>) {
    let count = counter.get();
    egui_rsx! {
        stylesheet: "xp.css",
        div { class: "window",
            div { class: "title-bar",
                label { class: "title-text", "Reactive counter" }
            }
            div { class: "window-body",
                label { "count: {count}" }
                button { onclick: move || counter.set(count + 1), "increment" }
            }
        }
    }
}

/// Signal-bound form widgets scene (Lab 8). Three form widgets, each bound to its own Mutable
/// cell -- the read happens via `.get()` inside the value attribute; the write happens in the
/// `onchange: |v| setter(v)` closure. Each Mutable is `Clone`, so every closure captures its own
/// setter -- no `&mut Vec<Intent>` reborrow limit. This is the form-widget pattern the menu port
/// needs to replace `Intent::SetName` / `Intent::SetColor` with direct cell binding.
pub fn view_forms(
    ui: &mut egui::Ui,
    flag: &futures_signals::signal::Mutable<bool>,
    name: &futures_signals::signal::Mutable<String>,
    grav: &futures_signals::signal::Mutable<f32>,
) {
    let flag_v = flag.get();
    let name_v = name.get_cloned();
    let grav_v = grav.get();
    let flag_for_closure = flag.clone();
    let name_for_closure = name.clone();
    let grav_for_closure = grav.clone();
    let summary = format!("flag = {flag_v}, name = {name_v}, grav = {grav_v:.0}");
    egui_rsx! {
        stylesheet: "xp.css",
        div { class: "window",
            div { class: "title-bar",
                label { class: "title-text", "Form widgets" }
            }
            div { class: "window-body",
                checkbox { checked: {flag_v}, onchange: move |v| flag_for_closure.set(v), "Enable gravity tune" }
                { ui.add_space(6.0); }
                textinput {
                    value: {name_v},
                    onchange: move |s| name_for_closure.set(s),
                    placeholder: "name",
                    width: 160.0,
                }
                { ui.add_space(6.0); }
                slider {
                    value: {grav_v},
                    min: 100.0,
                    max: 3000.0,
                    step: 10.0,
                    onchange: move |v| grav_for_closure.set(v),
                    "gravity"
                }
                { ui.add_space(8.0); }
                label { "{summary}" }
            }
        }
    }
}
