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

// ===========================================================================
// Lab 6: components.
//
// A component is a plain function following a fixed convention, so the macro can lower
// `<XpButton label="OK" />` to `xp_button(ui, XpButtonProps { label: "OK", ..Default::default() },
// |_ui: &mut egui::Ui| {})` without any runtime crate. Convention:
//
//   fn name:    <PascalCase>  -> snake_case function name  (XpButton -> xp_button)
//   props type: <PascalCase> + "Props"                     (XpButton -> XpButtonProps)
//   signature:  fn name(ui: &mut egui::Ui, props: NameProps, children: impl FnOnce(&mut egui::Ui))
//
// The Props struct MUST impl Default so unspecified fields fall back. Children render via the
// trailing FnOnce closure; the macro emits it as `|_ui: &mut egui::Ui| { ...children stmts... }`
// (named `_ui` when there are no children, plain `ui` when there are). Inside a component's own
// egui_rsx! block, splice children with a raw expr `{ children(ui) }` -- the macro lowers that to
// `children(ui);` as a statement inside whatever Frame closure wraps it.
//
// Field values pass through VERBATIM. The macro never injects `.into()`, so Props field types
// must match what the user wrote at the call site. `label: "OK"` (a `&'static str` literal in
// rsx) requires `label: &'static str` in the Props struct; for owned `String`, the user writes
// `label: { "OK".to_string() }` explicitly. No silent conversions.
// ===========================================================================

/// Top-level window chrome: Luna-gradient title bar (`.title-bar`) + body container
/// (`.window-body`). Children render inside the body. The title text is a string literal prop
/// (`&'static str`) to avoid per-frame allocation.
#[derive(Default)]
pub struct XpWindowProps {
    pub title: &'static str,
}

pub fn xp_window(
    ui: &mut egui::Ui,
    props: XpWindowProps,
    children: impl FnOnce(&mut egui::Ui),
) {
    egui_rsx! {
        stylesheet: "xp.css",
        div { class: "window",
            div { class: "title-bar",
                label { class: "title-text", "{props.title}" }
            }
            div { class: "window-body",
                { children(ui) }
            }
        }
    }
}

/// XP-styled button. Pure presentational for Lab 6 slice 1 (no onclick prop yet); click
/// interactivity lands with the `#[component]` attribute in a later slice.
#[derive(Default)]
pub struct XpButtonProps {
    pub label: &'static str,
}

pub fn xp_button(
    ui: &mut egui::Ui,
    props: XpButtonProps,
    _children: impl FnOnce(&mut egui::Ui),
) {
    egui_rsx! {
        stylesheet: "xp.css",
        button { "{props.label}" }
    }
}

/// Fieldset-style group box (`.groupbox`) with an etched 2-tone border + caption (`.legend`).
/// Children render after the legend in source order.
#[derive(Default)]
pub struct XpGroupBoxProps {
    pub legend: &'static str,
}

pub fn xp_group_box(
    ui: &mut egui::Ui,
    props: XpGroupBoxProps,
    children: impl FnOnce(&mut egui::Ui),
) {
    egui_rsx! {
        stylesheet: "xp.css",
        div { class: "groupbox",
            label { class: "legend", "{props.legend}" }
            { children(ui) }
        }
    }
}

/// Component scene (Lab 6). The same visual shape as `view_xp` (window + title bar + button +
/// groupbox) but composed from the three `Xp*` components above instead of inlined rsx. Proves
/// the macro lowers `<XpWindow>...</XpWindow>` to plain function calls, that children flow via
/// the trailing FnOnce closure, and that nested components (XpGroupBox inside XpWindow) compose.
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
