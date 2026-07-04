//! Headless egui repaint lab: drives a raw `egui::Context` (no eframe, no windowing) through
//! N passes with a menu-ish UI and records, per pass, exactly what the proposed menu pass-gate
//! (plans/egui-repaint-lab.md) needs to know: does an idle pass ask to be repainted, and what
//! does an idle pass cost.
//!
//! egui pinned to `=0.33.3` (Cargo.toml). Every name below was read from the vendored source
//! at `~/.cargo/registry/src/index.crates.io-*/egui-0.33.3/src/{context.rs,viewport.rs,
//! data/output.rs,data/input.rs}` -- not from memory, because these names and the sentinel
//! value have moved across egui versions. The facts that matter:
//!
//! - `FullOutput.viewport_output: OrderedViewportIdMap<ViewportOutput>` (data/output.rs).
//! - `ViewportOutput.repaint_delay: std::time::Duration` (viewport.rs). No separate "should
//!   repaint" bool; the delay itself carries the answer.
//! - The idle sentinel is `Duration::MAX`, written in
//!   `ContextImpl::begin_pass_repaint_logic` (context.rs) at the START of every pass, *before*
//!   the UI closure runs: `repaint_delay = Duration::MAX` unless a zero-delay request is still
//!   "outstanding" from the previous pass, in which case it's forced to `Duration::ZERO` and
//!   the callback fires again. Comment in-source: "Each request results in two repaints, just
//!   to give some things time to settle." So any single zero-delay `request_repaint()` call
//!   costs exactly two consecutive forced passes, not one.
//! - `RawInput.time: Option<f64>`: `None` auto-advances internal time by `predicted_dt`
//!   (default 1/60s) each pass (input_state/mod.rs: `new.time.unwrap_or(self.time +
//!   new.predicted_dt as f64)`), so N passes with `time: None` simulate N frames at ~60Hz
//!   without a manual clock.
//! - `Context::run` = `begin_pass` + the `run_ui` closure + `end_pass`, looped only if the UI
//!   requested a same-pass discard (context.rs `Context::run`). `end_pass` returns the pass's
//!   `FullOutput` with real (non-empty) `shapes: Vec<ClippedShape>` -- tessellation is the
//!   caller's job via `Context::tessellate`, not part of `run`/`end_pass`.
//! - Caret blink: `TextCursorStyle::{on_duration, off_duration}` default to 0.5s/0.5s
//!   (style.rs). While focused, `paint_text_cursor` (text_selection/visuals.rs) computes
//!   `wake_in` in `(0, 0.5]` every pass and calls `request_repaint_after_secs(wake_in)` --
//!   this is a genuinely finite, non-zero delay (not the zero-delay two-pass grace above).
//! - Hover fade: `Context::animate_bool_with_time_and_easing` (context.rs) calls
//!   `self.request_repaint()` (a *zero*-delay request) every pass where the animated value is
//!   strictly between 0.0 and 1.0. Default `Style::animation_time` = 6.0/60.0 = 0.1s
//!   (style.rs), so at 60Hz the ramp takes ~6 passes, then goes quiet (value settles exactly
//!   to 0.0/1.0, `animation_in_progress` false, no further request).
//!
//! Two gotchas found empirically while building this lab (kept here, not just in the Status
//! appendix, because they change how every scenario has to be driven):
//!
//! 1. A *brand-new* `Context`'s first ~7 passes are NOT quiet even with zero input: the
//!    `Window`'s own open/fade-in animation holds `repaint_delay` at `Duration::ZERO` through
//!    roughly `Style::animation_time` worth of frames. "Idle" has to be measured after that
//!    settles, not from pass 0.
//! 2. `RawInput.screen_rect` has to be big enough to actually fit the UI. A widget positioned
//!    outside the screen rect still gets a real `Response::rect`, but it is unhittable --
//!    synthetic click/hover events at that position silently do nothing (no panic, no
//!    error, focus just never flips, cursor never initializes). This was first misdiagnosed
//!    as "`Memory::request_focus` doesn't count as a real click" (it seemed to grant focus
//!    but caret-blink still never fired) -- the actual cause was a too-small 800x600
//!    `screen_rect` clipping the `TextEdit` (MenuUi's ~30 widgets need close to 800x1000).
//!    Once the screen rect actually fits the UI, `Memory::request_focus` alone reliably
//!    reproduces caret blink -- no synthetic click required.

use std::time::{Duration, Instant};

use egui::{Context, Id, Rect, RawInput, ViewportId};

/// A menu-ish UI: one window, ~30 widgets. State is reused across passes like a real
/// integration would reuse app state (this is what makes checkbox/slider/button state
/// meaningful across the N passes rather than re-created each time).
pub struct MenuUi {
    checks: [bool; 10],
    slider: f32,
    text: String,
    /// Screen-space rect of "Button 0", populated after the first `show()`. Used by the hover
    /// test to build a synthetic `PointerMoved` landing inside a real widget.
    pub button0_rect: Option<Rect>,
    /// `Id` of the single-line `TextEdit`, populated after the first `show()`. Used by the
    /// focus test to drive `Memory::request_focus`.
    pub textedit_id: Option<Id>,
    /// Screen-space rect of the `TextEdit`, populated after the first `show()`. A real click
    /// inside this rect (not just `Memory::request_focus`) is what actually initializes the
    /// widget's persistent cursor state -- see RESULTS.md / Status appendix for why that
    /// distinction matters for the caret-blink test.
    pub textedit_rect: Option<Rect>,
}

impl Default for MenuUi {
    fn default() -> Self {
        Self {
            checks: [false; 10],
            slider: 0.5,
            text: String::from("edit me"),
            button0_rect: None,
            textedit_id: None,
            textedit_rect: None,
        }
    }
}

impl MenuUi {
    /// Draws the UI. Call once per pass, from inside `Context::run`'s `run_ui` closure.
    pub fn show(&mut self, ctx: &Context) {
        egui::Window::new("Menu").show(ctx, |ui| {
            ui.heading("Settings");
            for (i, check) in self.checks.iter_mut().enumerate() {
                ui.checkbox(check, format!("Option {i}"));
            }
            ui.add(egui::Slider::new(&mut self.slider, 0.0..=1.0).text("volume"));
            for i in 0..15 {
                let resp = ui.button(format!("Button {i}"));
                if i == 0 {
                    self.button0_rect = Some(resp.rect);
                }
            }
            let resp = ui.text_edit_singleline(&mut self.text);
            self.textedit_id = Some(resp.id);
            self.textedit_rect = Some(resp.rect);
            ui.label("status: idle");
            ui.label("second status line");
            ui.label("third status line");
        });
    }
}

/// One pass's measurements.
#[derive(Debug, Clone, Copy)]
pub struct PassStats {
    pub pass_index: usize,
    /// `Duration::MAX` is egui's idle sentinel -- "don't bother repainting me".
    pub repaint_delay: Duration,
    /// Number of `ClippedShape`s handed to `Context::tessellate` this pass.
    pub shapes: usize,
    /// Wall time of the `Context::run` call (begin_pass + run_ui closure + end_pass).
    pub run_us: u128,
    /// Wall time of the standalone `Context::tessellate` call (not included in `run_us`).
    pub tessellate_us: u128,
}

/// Runs one pass against a fixed 800x600 screen rect. `configure` may inject synthetic input
/// (events, focus flags, etc.) into this pass's `RawInput` before it reaches `Context::run`.
pub fn run_pass(
    ctx: &Context,
    ui: &mut MenuUi,
    pass_index: usize,
    configure: impl FnOnce(&mut RawInput),
) -> PassStats {
    // Tall enough that the ~30-widget menu window (heading + 10 checkboxes + slider + 15
    // buttons + text edit + 3 labels) fits without clipping -- a clipped/out-of-viewport
    // widget is unhittable even though its `Response::rect` still reports a position, which
    // silently breaks synthetic click tests (see plans/egui-repaint-lab.md Status appendix).
    let mut input = RawInput {
        screen_rect: Some(Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(800.0, 1000.0),
        )),
        ..Default::default()
    };
    configure(&mut input);

    let t_run0 = Instant::now();
    let mut output = ctx.run(input, |ctx| ui.show(ctx));
    let run_us = t_run0.elapsed().as_micros();

    let shapes = std::mem::take(&mut output.shapes);
    let n_shapes = shapes.len();
    let ppi = output.pixels_per_point;

    let t_tess0 = Instant::now();
    let _primitives = ctx.tessellate(shapes, ppi);
    let tessellate_us = t_tess0.elapsed().as_micros();

    let repaint_delay = output
        .viewport_output
        .get(&ViewportId::ROOT)
        .map(|vp| vp.repaint_delay)
        .unwrap_or(Duration::MAX);

    PassStats {
        pass_index,
        repaint_delay,
        shapes: n_shapes,
        run_us,
        tessellate_us,
    }
}

/// Requests focus for `id` via `Context::memory_mut`, standing in for a real click on the
/// widget. Once the widget is actually reachable (see the module doc's screen_rect gotcha),
/// this alone is enough to reproduce a `TextEdit`'s caret blink -- `TextEditState::cursor`
/// initializes itself the moment `Memory::has_focus(id)` is true, in the widget's own
/// `if interactive && has_focus { .. }` branch (text_edit/builder.rs), independent of how
/// focus was granted.
pub fn request_focus(ctx: &Context, id: Id) {
    ctx.memory_mut(|mem| mem.request_focus(id));
}

/// Sends a synthetic primary-button click (press this pass, release the next) landing at
/// `pos`, spanning two passes the way a real click naturally does. Returns both passes' stats
/// (`(press, release)`). An alternative to [`request_focus`] that also exercises the
/// press-driven focus path (and, for widgets with a focus-ring animation, the accompanying
/// zero-delay repaint ramp) instead of setting memory directly.
pub fn click(
    ctx: &Context,
    ui: &mut MenuUi,
    pos: egui::Pos2,
    pass_index: usize,
) -> (PassStats, PassStats) {
    let press = run_pass(ctx, ui, pass_index, |input| {
        input.events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
    });
    let release = run_pass(ctx, ui, pass_index + 1, |input| {
        input.events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
    });
    (press, release)
}
