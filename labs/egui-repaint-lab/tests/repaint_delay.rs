//! plans/egui-repaint-lab.md Part 1, tests 1-3: verifies A2 (an idle egui Context asks not to
//! be repainted; a focused TextEdit asks for caret-blink cadence; a hover fade asks for
//! immediate repaints briefly, then goes quiet) against the pinned egui =0.33.3 API. See
//! src/lib.rs for the field/method names this relies on and where they were verified.

use std::time::Duration;

use egui::Context;
use egui_repaint_lab::{request_focus, run_pass, MenuUi};

/// Passes run before capturing any rect/id or injecting synthetic input: a brand-new
/// `Context`'s first ~7 passes are not quiet even with zero input (the `Window`'s own
/// open/fade-in animation) and its layout hasn't stabilized yet either. See src/lib.rs's
/// module doc for the full explanation -- this is not a tuning knob, it's a correctness
/// requirement discovered by watching the first version of these tests fail.
const WARMUP: usize = 10;

/// Test 1: idle passes -> `repaint_delay` settles to the `Duration::MAX` idle sentinel.
#[test]
fn idle_passes_settle_to_max_repaint_delay() {
    let ctx = Context::default();
    let mut ui = MenuUi::default();

    let stats: Vec<_> = (0..60).map(|i| run_pass(&ctx, &mut ui, i, |_input| {})).collect();

    // Give the first handful of passes room to settle (window open fade-in, font atlas
    // build); assert the LAST 10 passes are all quiet. This is the actual claim in A2: idle
    // means quiet, not "quiet from frame zero".
    let tail = &stats[stats.len() - 10..];
    assert!(
        tail.iter().all(|s| s.repaint_delay == Duration::MAX),
        "expected the last 10 of 60 idle passes to have repaint_delay == Duration::MAX, got: \
         {:?}",
        tail.iter().map(|s| s.repaint_delay).collect::<Vec<_>>()
    );
}

/// Test 2: a focused TextEdit requests a finite repaint_delay at (roughly) caret-blink
/// cadence. egui's default on_duration/off_duration are both 0.5s
/// (egui::style::TextCursorStyle), so every focused pass's requested delay should land in
/// `(0, 0.5s]`.
#[test]
fn focused_textedit_requests_caret_blink_cadence() {
    let ctx = Context::default();
    let mut ui = MenuUi::default();

    // Warmup passes establish the widget tree (so we can learn the TextEdit's Id) and let the
    // window-open fade-in settle before we grant focus.
    for i in 0..WARMUP {
        let _ = run_pass(&ctx, &mut ui, i, |_input| {});
    }
    let id = ui.textedit_id.expect("text_edit_singleline id");

    request_focus(&ctx, id);

    let stats: Vec<_> = (WARMUP..(WARMUP + 20))
        .map(|i| {
            run_pass(&ctx, &mut ui, i, |input| {
                input.focused = true;
            })
        })
        .collect();

    for s in &stats {
        assert!(
            s.repaint_delay < Duration::MAX,
            "pass {}: focused TextEdit should request a finite repaint, got Duration::MAX",
            s.pass_index
        );
        assert!(
            s.repaint_delay <= Duration::from_secs_f32(0.5),
            "pass {}: caret-blink cadence should be <= 0.5s (on_duration/off_duration \
             default), got {:?}",
            s.pass_index,
            s.repaint_delay
        );
    }
}

/// Test 3: a synthetic pointer hover over a button requests immediate repaints (the
/// zero-delay two-pass "grace" egui applies to every zero-delay request), then decays back to
/// quiet once the hover fade animation (`Style::animation_time`, default 0.1s) finishes.
#[test]
fn hover_requests_immediate_repaint_then_decays_to_quiet() {
    let ctx = Context::default();
    let mut ui = MenuUi::default();

    // Warmup passes let the window-open fade-in settle before we read button0_rect and check
    // the pre-hover baseline -- a brand-new Context's first ~7 passes are NOT quiet on their
    // own (see src/lib.rs module doc), so asserting quiet at pass 0 is wrong, not this test.
    let mut warmup = vec![];
    for i in 0..WARMUP {
        warmup.push(run_pass(&ctx, &mut ui, i, |_input| {}));
    }
    assert_eq!(
        warmup.last().unwrap().repaint_delay,
        Duration::MAX,
        "pre-hover pass should be quiet once the window-open fade-in has settled"
    );

    let rect = ui.button0_rect.expect("button 0 rect");
    let point = rect.center();

    let hover_pass = run_pass(&ctx, &mut ui, WARMUP, |input| {
        input.events.push(egui::Event::PointerMoved(point));
    });
    let hover_pass_2 = run_pass(&ctx, &mut ui, WARMUP + 1, |_input| {});

    // egui forces exactly two consecutive zero-delay passes for any zero-delay
    // `request_repaint()` call (context.rs `begin_pass_repaint_logic`/`request_repaint_after`:
    // "Each request results in two repeats, just to give some things time to settle.").
    assert_eq!(
        hover_pass.repaint_delay,
        Duration::ZERO,
        "hover event's own pass should request an immediate repaint"
    );
    assert_eq!(
        hover_pass_2.repaint_delay,
        Duration::ZERO,
        "the pass right after the hover event should still be in the forced immediate-repaint \
         grace window"
    );

    // No further input; pointer position persists in InputState so the button stays hovered.
    // At 60Hz, Style::animation_time defaults to 0.1s (~6 passes) to fully ramp the hover fade.
    // Give it generous headroom (20 more passes) then require quiet again.
    let mut stats = vec![];
    for i in (WARMUP + 2)..(WARMUP + 22) {
        stats.push(run_pass(&ctx, &mut ui, i, |_input| {}));
    }

    let last = stats.last().unwrap();
    assert_eq!(
        last.repaint_delay,
        Duration::MAX,
        "hover fade should have settled and gone quiet by pass {}, got {:?}",
        last.pass_index,
        last.repaint_delay
    );
}
