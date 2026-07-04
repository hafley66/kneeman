//! `egui_rsx! { ... }` — parse dioxus-rsx grammar, emit plain egui immediate-mode calls.
//!
//! Constraint: this crate only *reads* the dioxus-rsx AST. It never calls the AST's own
//! `ToTokens` impls — those emit dioxus_core code (Template/VNode/...). We fold the parsed
//! tree into egui calls ourselves per the mapping table in plans/rsx-egui-mvp.md.
//!
//! Expansion runs against an ambient `ui: &mut egui::Ui` at the call site. Event handlers and
//! `{expr}` splices close over whatever the call site has in scope (`state`, `out`, ...).
//!
//! Lab 2: an optional `stylesheet: "file.css",` header resolves `class:`/element selectors
//! against a real CSS file AT EXPANSION TIME. The macro sees the whole static element tree, so
//! selector matching + the cascade run in the proc macro (via `simplecss`); computed values are
//! baked into the egui calls as literals. No runtime cascade, no shadow tree. `:hover`/`:active`
//! map onto egui per-state widget visuals inside a scoped `ui.visuals_mut()` override.

use std::collections::HashMap;

use dioxus_rsx::{
    AttributeName, AttributeValue, BodyNode, CallBody, Element, ElementName, ForLoop, HotLiteral,
    IfChain, PartialClosure, TextNode,
};
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{quote, quote_spanned, ToTokens};
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::{Ident, LitStr, Token};

// --- macro entry -----------------------------------------------------------

// Optional CSS header peeled off the token stream BEFORE handing the rest to dioxus_rsx's
// CallBody. CallBody::parse would choke on `stylesheet: "..",` (top-level rsx expects nodes), so
// we consume it here first. See README "stylesheet header parsing".
struct CssHeader {
    path: String,
    span: proc_macro2::Span,
}

struct RsxInput {
    css: Option<CssHeader>,
    body: CallBody,
}

impl Parse for RsxInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        // Header form is exactly `stylesheet : "literal" ,`. A top-level rsx node is `tag { .. }`
        // (ident followed by a brace), so `ident :` unambiguously flags the header.
        let mut css = None;
        if input.peek(Ident) && input.peek2(Token![:]) {
            let ahead = input.fork();
            let id: Ident = ahead.parse()?;
            if id == "stylesheet" {
                let id: Ident = input.parse()?;
                let _colon: Token![:] = input.parse()?;
                let lit: LitStr = input.parse()?;
                let _comma: Token![,] = input.parse()?;
                css = Some(CssHeader {
                    path: lit.value(),
                    span: id.span(),
                });
            }
        }
        let body: CallBody = input.parse()?;
        Ok(RsxInput { css, body })
    }
}

#[proc_macro]
pub fn egui_rsx(input: TokenStream) -> TokenStream {
    let parsed = match syn::parse::<RsxInput>(input) {
        Ok(p) => p,
        Err(e) => return e.to_compile_error().into(),
    };

    let ctx = match build_ctx(&parsed) {
        Ok(ctx) => ctx,
        Err(err) => return err.into(),
    };

    let expanded = emit_roots(&parsed.body.body.roots, &ctx);

    // Debug dump: `EGUI_RSX_DUMP=<path> cargo build` writes the pretty-printed expansion of the
    // STYLED view so the baked style literals can be checked into expanded.rs. Off by default.
    if ctx.styles.is_some() {
        if let Some(path) = std::env::var_os("EGUI_RSX_DUMP") {
            dump_expansion(&expanded, &path);
        }
    }

    expanded.into()
}

// Read + parse the stylesheet (if any) and compute per-element styles keyed by AST pointer.
// Errors resolve to a compile_error!() token stream aimed at the header span.
fn build_ctx(parsed: &RsxInput) -> Result<StyleCtx, TokenStream2> {
    let Some(header) = &parsed.css else {
        return Ok(StyleCtx { styles: None });
    };

    // CARGO_MANIFEST_DIR here is the CALLER crate's dir (cargo sets it on the rustc process that
    // runs this proc macro), so the path resolves against demo/, not macro/.
    let manifest = std::env::var("CARGO_MANIFEST_DIR").map_err(|_| {
        quote_spanned! { header.span =>
            compile_error!("egui_rsx!: CARGO_MANIFEST_DIR unset; cannot resolve the stylesheet path");
        }
    })?;
    let full = std::path::Path::new(&manifest).join(&header.path);
    let css = std::fs::read_to_string(&full).map_err(|e| {
        let msg = format!(
            "egui_rsx!: cannot read stylesheet `{}`: {e}",
            full.display()
        );
        quote_spanned! { header.span => compile_error!(#msg); }
    })?;

    Ok(StyleCtx {
        styles: Some(compute_styles(&css, &parsed.body.body.roots)),
    })
}

// Wrap the emitted statements in a plausible fn so they parse as a syn::File, then prettyplease
// them. Purely for the checked-in expanded.rs; never runs during normal expansion.
fn dump_expansion(expanded: &TokenStream2, path: &std::ffi::OsStr) {
    let wrapped = quote! {
        // Real output of `egui_rsx!` for demo/src/lib.rs::view_styled, pretty-printed.
        // `ui`/`state`/`out` are the ambient scope the macro closes over.
        fn view_styled(ui: &mut egui::Ui, state: &AppState, out: &mut Vec<Msg>) {
            #expanded
        }
    };
    if let Ok(file) = syn::parse2::<syn::File>(wrapped) {
        let _ = std::fs::write(path, prettyplease::unparse(&file));
    }
}

// --- emission --------------------------------------------------------------

// Emit a sequence of sibling nodes as statements against the ambient `ui`.
fn emit_roots(nodes: &[BodyNode], ctx: &StyleCtx) -> TokenStream2 {
    let mut out = TokenStream2::new();
    for node in nodes {
        out.extend(emit_node(node, ctx));
    }
    out
}

fn emit_node(node: &BodyNode, ctx: &StyleCtx) -> TokenStream2 {
    match node {
        BodyNode::Element(el) => emit_element(el, ctx),
        BodyNode::Text(text) => {
            let content = text_tokens(text);
            quote! { ui.label(#content); }
        }
        BodyNode::ForLoop(floop) => emit_for(floop, ctx),
        BodyNode::IfChain(chain) => emit_if(chain, ctx),
        BodyNode::RawExpr(expr) => {
            let expr = &expr.expr;
            quote! { #expr; }
        }
        BodyNode::Component(comp) => {
            quote_spanned! { comp.name.span() =>
                compile_error!("egui_rsx!: components are out of scope; use div/button/label/for/if");
            }
        }
    }
}

fn emit_element(el: &Element, ctx: &StyleCtx) -> TokenStream2 {
    let styled = ctx.get(el);
    match element_name(el).as_str() {
        "div" => {
            let class = class_markers(el);
            let children = emit_roots(&el.children, ctx);
            // Unstyled (Lab 1): `Frame::group`. Styled: a Frame baked from computed properties.
            let frame = match styled {
                Some(s) => container_frame(&s.base),
                None => quote! { egui::Frame::group(ui.style()) },
            };
            quote! {
                #frame.show(ui, |ui| {
                    #class
                    #children
                });
            }
        }
        "button" => emit_button(el, styled),
        "label" => emit_label(el, styled),
        other => {
            let msg =
                format!("egui_rsx!: unsupported element `{other}`; supports div/button/label");
            quote_spanned! { el.name.span() => compile_error!(#msg); }
        }
    }
}

fn emit_label(el: &Element, styled: Option<&ElemStyles>) -> TokenStream2 {
    let mut out = TokenStream2::new();
    for text in text_children(el) {
        let content = text_tokens(text);
        let widget = match styled {
            Some(s) => rich_text(&content, &s.base),
            None => content,
        };
        out.extend(quote! { ui.label(#widget); });
    }
    out
}

fn emit_button(el: &Element, styled: Option<&ElemStyles>) -> TokenStream2 {
    let label = first_text(el)
        .map(|t| text_tokens(t))
        .unwrap_or_else(|| quote! { "" });
    let handler = onclick(el);

    match styled {
        None => match handler {
            Some(h) => quote! { if ui.button(#label).clicked() { (#h)(); } },
            None => quote! { ui.button(#label); },
        },
        Some(s) => {
            // Button fill/border/hover/active -> a SCOPED visuals override (widgets.{inactive,
            // hovered,active}). Text color -> RichText. Restore prior visuals after the call so
            // nothing leaks to sibling widgets. No runtime cascade — every value is a literal.
            let overrides = button_visuals(s);
            let btn_label = match s.base.color {
                Some(c) => {
                    let c = color_tokens(c);
                    quote! { egui::RichText::new(#label).color(#c) }
                }
                None => quote! { egui::RichText::new(#label) },
            };
            let click = match handler {
                Some(h) => quote! { if __resp.clicked() { (#h)(); } },
                None => quote! { let _ = __resp; },
            };
            quote! {
                {
                    let __prev_visuals = ui.visuals().clone();
                    #overrides
                    let __resp = ui.button(#btn_label);
                    #click
                    *ui.visuals_mut() = __prev_visuals;
                }
            }
        }
    }
}

fn emit_for(floop: &ForLoop, ctx: &StyleCtx) -> TokenStream2 {
    let pat = &floop.pat;
    let expr = &floop.expr;
    let body = emit_roots(&floop.body.roots, ctx);
    quote! { for #pat in #expr { #body } }
}

fn emit_if(chain: &IfChain, ctx: &StyleCtx) -> TokenStream2 {
    let cond = &chain.cond;
    let then = emit_roots(&chain.then_branch.roots, ctx);
    let head = quote! { if #cond { #then } };

    if let Some(elif) = &chain.else_if_branch {
        let inner = emit_if(elif, ctx);
        quote! { #head else #inner }
    } else if let Some(else_branch) = &chain.else_branch {
        let els = emit_roots(&else_branch.roots, ctx);
        quote! { #head else { #els } }
    } else {
        head
    }
}

// --- property -> egui mapping ----------------------------------------------

fn container_frame(s: &ComputedStyle) -> TokenStream2 {
    let mut f = quote! { egui::Frame::new() };
    if let Some(c) = s.background_color {
        let c = color_tokens(c);
        f = quote! { #f.fill(#c) };
    }
    if s.border_width.is_some() || s.border_color.is_some() {
        let w = s.border_width.unwrap_or(1.0);
        let c = color_tokens(s.border_color.unwrap_or((0, 0, 0, 255)));
        f = quote! { #f.stroke(egui::Stroke::new(#w, #c)) };
    }
    if let Some(r) = s.border_radius {
        let r = r.round() as u8;
        f = quote! { #f.corner_radius(egui::CornerRadius::same(#r)) };
    }
    if let Some(p) = s.padding {
        let p = p.round() as i8;
        f = quote! { #f.inner_margin(egui::Margin::same(#p)) };
    }
    f
}

// Label/button text -> RichText with color/size/background. Bare content when nothing applies
// (keeps the unstyled path a plain `ui.label(content)`).
fn rich_text(content: &TokenStream2, s: &ComputedStyle) -> TokenStream2 {
    if s.color.is_none() && s.font_size.is_none() && s.background_color.is_none() {
        return content.clone();
    }
    let mut rt = quote! { egui::RichText::new(#content) };
    if let Some(c) = s.color {
        let c = color_tokens(c);
        rt = quote! { #rt.color(#c) };
    }
    if let Some(sz) = s.font_size {
        rt = quote! { #rt.size(#sz) };
    }
    if let Some(bg) = s.background_color {
        let bg = color_tokens(bg);
        rt = quote! { #rt.background_color(#bg) };
    }
    rt
}

// egui uses `weak_bg_fill` for optional-fill widgets like buttons; set `bg_fill` too as a belt.
fn button_visuals(s: &ElemStyles) -> TokenStream2 {
    let mut out = TokenStream2::new();
    if let Some(c) = s.base.background_color {
        let c = color_tokens(c);
        out.extend(quote! {
            ui.visuals_mut().widgets.inactive.weak_bg_fill = #c;
            ui.visuals_mut().widgets.inactive.bg_fill = #c;
        });
    }
    if let Some(r) = s.base.border_radius {
        let r = r.round() as u8;
        out.extend(quote! {
            ui.visuals_mut().widgets.inactive.corner_radius = egui::CornerRadius::same(#r);
            ui.visuals_mut().widgets.hovered.corner_radius = egui::CornerRadius::same(#r);
            ui.visuals_mut().widgets.active.corner_radius = egui::CornerRadius::same(#r);
        });
    }
    if let Some(c) = s.hover.background_color {
        let c = color_tokens(c);
        out.extend(quote! {
            ui.visuals_mut().widgets.hovered.weak_bg_fill = #c;
            ui.visuals_mut().widgets.hovered.bg_fill = #c;
        });
    }
    if let Some(c) = s.active.background_color {
        let c = color_tokens(c);
        out.extend(quote! {
            ui.visuals_mut().widgets.active.weak_bg_fill = #c;
            ui.visuals_mut().widgets.active.bg_fill = #c;
        });
    }
    out
}

fn color_tokens((r, g, b, a): Color) -> TokenStream2 {
    quote! { egui::Color32::from_rgba_unmultiplied(#r, #g, #b, #a) }
}

// --- CSS: parse + compile-time cascade -------------------------------------

type Color = (u8, u8, u8, u8);

#[derive(Default, Clone)]
struct ComputedStyle {
    background_color: Option<Color>,
    color: Option<Color>,
    border_width: Option<f32>,
    border_color: Option<Color>,
    border_radius: Option<f32>,
    padding: Option<f32>,
    font_size: Option<f32>,
}

// Three interaction states baked per element. `hover`/`active` are the same cascade re-run with
// the matching pseudo-class asserted, so a `button:hover` rule (higher specificity) overlays the
// plain `button` rule in the hover slot.
struct ElemStyles {
    base: ComputedStyle,
    hover: ComputedStyle,
    active: ComputedStyle,
}

struct StyleCtx {
    // None -> unstyled (Lab 1 path, byte-identical output). Some -> per-element computed styles
    // keyed by the element's stable AST pointer (the `body` tree is immutable for our lifetime).
    styles: Option<HashMap<*const Element, ElemStyles>>,
}

impl StyleCtx {
    fn get(&self, el: &Element) -> Option<&ElemStyles> {
        self.styles.as_ref()?.get(&(el as *const Element))
    }
}

// Flattened element for selector matching. `for`/`if` bodies are inlined (their children are
// descendants of the enclosing element and siblings of each other in document order).
struct NodeInfo {
    tag: String,
    class: Option<String>,
    parent: Option<usize>,
    prev: Option<usize>,
    ptr: *const Element,
}

fn compute_styles(css: &str, roots: &[BodyNode]) -> HashMap<*const Element, ElemStyles> {
    let sheet = simplecss::StyleSheet::parse(css);

    // Apply rules low-specificity -> high so higher specificity overwrites; stable sort keeps
    // source order for ties (later-wins). simplecss specificity is [id, class, type].
    let mut order: Vec<usize> = (0..sheet.rules.len()).collect();
    order.sort_by_key(|&i| sheet.rules[i].selector.specificity());

    let mut arena: Vec<NodeInfo> = Vec::new();
    collect(roots, None, &mut None, &mut arena);

    let mut styles = HashMap::new();
    for idx in 0..arena.len() {
        let base = cascade(&sheet, &order, &arena, idx, false, false);
        let hover = cascade(&sheet, &order, &arena, idx, true, false);
        let active = cascade(&sheet, &order, &arena, idx, false, true);
        styles.insert(arena[idx].ptr, ElemStyles { base, hover, active });
    }
    styles
}

fn collect(
    nodes: &[BodyNode],
    parent: Option<usize>,
    prev: &mut Option<usize>,
    arena: &mut Vec<NodeInfo>,
) {
    for node in nodes {
        match node {
            BodyNode::Element(el) => {
                let idx = arena.len();
                arena.push(NodeInfo {
                    tag: element_name(el),
                    class: class_of(el),
                    parent,
                    prev: *prev,
                    ptr: el as *const Element,
                });
                *prev = Some(idx);
                let mut child_prev = None;
                collect(&el.children, Some(idx), &mut child_prev, arena);
            }
            BodyNode::ForLoop(f) => collect(&f.body.roots, parent, prev, arena),
            BodyNode::IfChain(c) => collect_ifchain(c, parent, prev, arena),
            _ => {}
        }
    }
}

fn collect_ifchain(
    c: &IfChain,
    parent: Option<usize>,
    prev: &mut Option<usize>,
    arena: &mut Vec<NodeInfo>,
) {
    collect(&c.then_branch.roots, parent, prev, arena);
    if let Some(elif) = &c.else_if_branch {
        collect_ifchain(elif, parent, prev, arena);
    }
    if let Some(eb) = &c.else_branch {
        collect(&eb.roots, parent, prev, arena);
    }
}

fn cascade(
    sheet: &simplecss::StyleSheet,
    order: &[usize],
    arena: &[NodeInfo],
    idx: usize,
    hover: bool,
    active: bool,
) -> ComputedStyle {
    let node = MatchNode {
        arena,
        idx,
        hover,
        active,
    };
    let mut st = ComputedStyle::default();
    for &ri in order {
        let rule = &sheet.rules[ri];
        if rule.selector.matches(&node) {
            for d in &rule.declarations {
                apply(&mut st, d.name, d.value);
            }
        }
    }
    st
}

#[derive(Clone, Copy)]
struct MatchNode<'a> {
    arena: &'a [NodeInfo],
    idx: usize,
    hover: bool,
    active: bool,
}

impl simplecss::Element for MatchNode<'_> {
    fn parent_element(&self) -> Option<Self> {
        self.arena[self.idx].parent.map(|p| MatchNode {
            idx: p,
            ..*self
        })
    }

    fn prev_sibling_element(&self) -> Option<Self> {
        self.arena[self.idx].prev.map(|p| MatchNode {
            idx: p,
            ..*self
        })
    }

    fn has_local_name(&self, name: &str) -> bool {
        self.arena[self.idx].tag == name
    }

    fn attribute_matches(&self, local_name: &str, operator: simplecss::AttributeOperator) -> bool {
        // simplecss lowers `.foo` to attribute_matches("class", Contains("foo")).
        if local_name != "class" {
            return false;
        }
        let Some(class) = &self.arena[self.idx].class else {
            return false;
        };
        use simplecss::AttributeOperator as Op;
        match operator {
            Op::Exists => true,
            Op::Matches(v) => class == v,
            Op::Contains(v) => class.split_whitespace().any(|c| c == v),
            Op::StartsWith(v) => class
                .split_whitespace()
                .any(|c| c == v || c.starts_with(&format!("{v}-"))),
        }
    }

    fn pseudo_class_matches(&self, class: simplecss::PseudoClass) -> bool {
        use simplecss::PseudoClass as Pc;
        match class {
            Pc::Hover => self.hover,
            Pc::Active => self.active,
            _ => false,
        }
    }
}

// Only the supported properties; unknown properties are ignored (documented subset).
fn apply(st: &mut ComputedStyle, name: &str, value: &str) {
    match name.trim() {
        "background-color" => {
            if let Some(c) = parse_color(value) {
                st.background_color = Some(c);
            }
        }
        "color" => {
            if let Some(c) = parse_color(value) {
                st.color = Some(c);
            }
        }
        "border" => {
            let (w, c) = parse_border(value);
            if w.is_some() {
                st.border_width = w;
            }
            if c.is_some() {
                st.border_color = c;
            }
        }
        "border-radius" => {
            if let Some(px) = parse_px(value) {
                st.border_radius = Some(px);
            }
        }
        "padding" => {
            if let Some(px) = parse_px(value.split_whitespace().next().unwrap_or(value)) {
                st.padding = Some(px);
            }
        }
        "font-size" => {
            if let Some(px) = parse_px(value) {
                st.font_size = Some(px);
            }
        }
        _ => {}
    }
}

// `#rgb`, `#rrggbb`, `#rrggbbaa`. Alpha defaults to 255.
fn parse_color(s: &str) -> Option<Color> {
    let h = s.trim().strip_prefix('#')?;
    let byte = |x: &str| u8::from_str_radix(x, 16).ok();
    match h.len() {
        3 => {
            let r = byte(&h[0..1])?;
            let g = byte(&h[1..2])?;
            let b = byte(&h[2..3])?;
            Some((r * 17, g * 17, b * 17, 255))
        }
        6 => Some((byte(&h[0..2])?, byte(&h[2..4])?, byte(&h[4..6])?, 255)),
        8 => Some((
            byte(&h[0..2])?,
            byte(&h[2..4])?,
            byte(&h[4..6])?,
            byte(&h[6..8])?,
        )),
        _ => None,
    }
}

fn parse_px(s: &str) -> Option<f32> {
    s.trim().trim_end_matches("px").trim().parse().ok()
}

// `1px solid #0054e3` -> (width, color); style keyword ignored (only `solid` supported implicitly).
fn parse_border(s: &str) -> (Option<f32>, Option<Color>) {
    let mut width = None;
    let mut color = None;
    for tok in s.split_whitespace() {
        if let Some(px) = parse_px(tok) {
            width = Some(px);
        } else if let Some(c) = parse_color(tok) {
            color = Some(c);
        }
    }
    (width, color)
}

// --- shared helpers --------------------------------------------------------

fn element_name(el: &Element) -> String {
    match &el.name {
        ElementName::Ident(i) => i.to_string(),
        ElementName::Custom(s) => s.value(),
    }
}

// `class: "panel"` -> the static string. dioxus wraps it as AttrLiteral(HotLiteral::Fmted(..));
// IfmtInput::to_static returns Some only when every segment is a literal (no `{expr}` splice).
fn class_of(el: &Element) -> Option<String> {
    el.raw_attributes.iter().find_map(|attr| {
        match (&attr.name, &attr.value) {
            (AttributeName::BuiltIn(id), AttributeValue::AttrLiteral(HotLiteral::Fmted(seg)))
                if *id == "class" =>
            {
                seg.formatted_input.to_static()
            }
            _ => None,
        }
    })
}

// rsx text is an IfmtInput; its own ToTokens yields a static `&str` or `::std::format!(..)` —
// exactly what ui.label/RichText::new want.
fn text_tokens(text: &TextNode) -> TokenStream2 {
    text.input.formatted_input.to_token_stream()
}

fn text_children(el: &Element) -> Vec<&TextNode> {
    el.children
        .iter()
        .filter_map(|c| match c {
            BodyNode::Text(t) => Some(t),
            _ => None,
        })
        .collect()
}

fn first_text(el: &Element) -> Option<&TextNode> {
    text_children(el).into_iter().next()
}

fn onclick(el: &Element) -> Option<&PartialClosure> {
    el.raw_attributes.iter().find_map(|attr| {
        match (&attr.name, &attr.value) {
            (AttributeName::BuiltIn(id), AttributeValue::EventTokens(closure))
                if *id == "onclick" =>
            {
                Some(closure)
            }
            _ => None,
        }
    })
}

// `class:` value survives into the expansion as an inert underscore binding (token streams carry
// no `//` comments). It documents which class drove the styling; the computed values are baked
// into the surrounding egui calls, not read from this binding at runtime.
fn class_markers(el: &Element) -> TokenStream2 {
    let mut out = TokenStream2::new();
    for attr in &el.raw_attributes {
        if let (AttributeName::BuiltIn(id), AttributeValue::AttrLiteral(lit)) =
            (&attr.name, &attr.value)
        {
            if *id == "class" {
                out.extend(quote! { let _egui_rsx_class = #lit; });
            }
        }
    }
    out
}
