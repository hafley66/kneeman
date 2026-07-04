//! Runs the three A2 scenarios plus the A4 idle-cost benchmark, prints a table to stdout, and
//! writes the same numbers to RESULTS.md. See src/lib.rs for the egui API facts this leans on,
//! and plans/egui-repaint-lab.md for what the numbers are meant to prove.

use std::fmt::Write as _;
use std::time::Duration;

use egui::{Context, Id};
use egui_repaint_lab::{request_focus, run_pass, MenuUi, PassStats};

const IDLE_PASSES: usize = 300;
/// Passes skipped from the A4 steady-state stats, and run before capturing any rect/id or
/// injecting synthetic input in the other scenarios: a brand-new `Context`'s first ~7 passes
/// are not quiet even with zero input (the `Window`'s own open/fade-in animation), so
/// "idle"/"before the test event" has to be measured after that settles, not from pass 0. See
/// src/lib.rs's module doc for the full explanation.
const WARMUP_PASSES: usize = 10;

fn fmt_delay(d: Duration) -> String {
    if d == Duration::MAX {
        "MAX".to_string()
    } else {
        format!("{:.3}ms", d.as_secs_f64() * 1000.0)
    }
}

fn run_idle_scenario() -> Vec<PassStats> {
    let ctx = Context::default();
    let mut ui = MenuUi::default();
    (0..IDLE_PASSES)
        .map(|i| run_pass(&ctx, &mut ui, i, |_input| {}))
        .collect()
}

fn run_textedit_scenario() -> (Id, Vec<PassStats>) {
    let ctx = Context::default();
    let mut ui = MenuUi::default();

    // Let the window-open fade-in settle before granting focus -- see WARMUP_PASSES.
    let mut stats = vec![];
    for i in 0..WARMUP_PASSES {
        stats.push(run_pass(&ctx, &mut ui, i, |_input| {}));
    }
    let id = ui.textedit_id.expect("text_edit_singleline id");

    request_focus(&ctx, id);

    for i in WARMUP_PASSES..(WARMUP_PASSES + 20) {
        stats.push(run_pass(&ctx, &mut ui, i, |input| {
            input.focused = true;
        }));
    }
    (id, stats)
}

fn run_hover_scenario() -> Vec<PassStats> {
    let ctx = Context::default();
    let mut ui = MenuUi::default();

    // Let the window-open fade-in settle before capturing button0_rect / injecting hover --
    // see WARMUP_PASSES.
    let mut all = vec![];
    for i in 0..WARMUP_PASSES {
        all.push(run_pass(&ctx, &mut ui, i, |_input| {}));
    }
    let rect = ui.button0_rect.expect("button 0 rect");
    let point = rect.center();

    // Synthetic pointer move lands inside the button. No further events after this -- egui's
    // InputState retains the last known pointer position across passes, so the button stays
    // "hovered" through the rest of the run.
    all.push(run_pass(&ctx, &mut ui, WARMUP_PASSES, |input| {
        input.events.push(egui::Event::PointerMoved(point));
    }));

    for i in (WARMUP_PASSES + 1)..(WARMUP_PASSES + 20) {
        all.push(run_pass(&ctx, &mut ui, i, |_input| {}));
    }
    all
}

fn table(rows: &[PassStats]) -> String {
    let mut out = String::new();
    writeln!(out, "| pass | repaint_delay | shapes | run_us | tessellate_us |").unwrap();
    writeln!(out, "|---|---|---|---|---|").unwrap();
    for r in rows {
        writeln!(
            out,
            "| {} | {} | {} | {} | {} |",
            r.pass_index,
            fmt_delay(r.repaint_delay),
            r.shapes,
            r.run_us,
            r.tessellate_us
        )
        .unwrap();
    }
    out
}

/// Reports median alongside mean/min/max: a debug (or even release) build sharing the machine
/// with everything else Claude Code and the OS are doing throws the occasional multi-ms
/// scheduling-noise outlier into `run_us`/`tessellate_us`; the median is what "idle pass cost"
/// actually means here, and the mean/max show how bad the noise is.
fn stats_summary(label: &str, values: &[u128]) -> String {
    let n = values.len() as f64;
    let sum: u128 = values.iter().sum();
    let mean = sum as f64 / n;
    let min = values.iter().min().copied().unwrap_or(0);
    let max = values.iter().max().copied().unwrap_or(0);
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0);
    format!(
        "{label}: median={median}us mean={mean:.2}us min={min}us max={max}us (n={})",
        values.len()
    )
}

fn main() {
    let idle = run_idle_scenario();
    let (textedit_id, textedit) = run_textedit_scenario();
    let hover = run_hover_scenario();

    // A1/A2: does an idle pass ever settle to the MAX sentinel, and after how many passes?
    let settle_at = idle
        .iter()
        .position(|s| idle[s.pass_index..].iter().all(|s2| s2.repaint_delay == Duration::MAX));

    // A4: steady-state idle-pass cost, run vs tessellate, after warmup.
    let steady = &idle[WARMUP_PASSES..];
    let run_us: Vec<u128> = steady.iter().map(|s| s.run_us).collect();
    let tess_us: Vec<u128> = steady.iter().map(|s| s.tessellate_us).collect();
    let shapes_mean =
        steady.iter().map(|s| s.shapes as f64).sum::<f64>() / steady.len() as f64;

    let mut md = String::new();
    writeln!(md, "# egui-repaint-lab RESULTS\n").unwrap();
    writeln!(md, "egui = 0.33.3 (exact-pinned, see Cargo.toml). Generated by `cargo run`.\n").unwrap();

    writeln!(md, "## A2 -- idle passes settle to Duration::MAX\n").unwrap();
    writeln!(
        md,
        "First pass after which every remaining pass in this {IDLE_PASSES}-pass run has \
         `repaint_delay == Duration::MAX`: {}\n",
        settle_at.map(|i| i.to_string()).unwrap_or_else(|| "never".to_string())
    )
    .unwrap();
    writeln!(md, "First 20 passes (window open fade-in settles by ~pass 7):\n").unwrap();
    writeln!(md, "{}", table(&idle[..20])).unwrap();

    writeln!(md, "\n## A2 -- focused TextEdit: finite, caret-blink-cadence repaint_delay\n").unwrap();
    writeln!(md, "TextEdit id: `{textedit_id:?}`. Passes 0..{WARMUP_PASSES} are warmup (settle the \
        window-open fade-in); pass {WARMUP_PASSES} grants focus via `Memory::request_focus` \
        (found empirically to be enough on its own -- see src/lib.rs's module doc). \
        on_duration/off_duration default to 0.5s/0.5s (egui::style::TextCursorStyle), so every \
        focused pass should request a repaint within (0, 0.5s].\n").unwrap();
    writeln!(md, "{}", table(&textedit)).unwrap();
    let blink_tail = &textedit[WARMUP_PASSES..];
    let all_finite_and_bounded = blink_tail
        .iter()
        .all(|s| s.repaint_delay < Duration::MAX && s.repaint_delay <= Duration::from_secs_f32(0.5));
    writeln!(
        md,
        "\nFrom pass {WARMUP_PASSES} on (first focused pass), all finite and <= 0.5s: \
         {all_finite_and_bounded}\n"
    )
    .unwrap();

    writeln!(md, "\n## A2 -- synthetic hover: immediate repaint, then decay to quiet\n").unwrap();
    writeln!(
        md,
        "Passes 0..{WARMUP_PASSES} are warmup. Pass {WARMUP_PASSES} injects a PointerMoved \
         landing inside Button 0's rect; no further events after that (pointer position \
         persists in InputState). Style::animation_time defaults to 6/60s = 0.1s, ~6 passes at \
         60Hz.\n"
    )
    .unwrap();
    writeln!(md, "{}", table(&hover)).unwrap();
    let zero_grace = hover[WARMUP_PASSES].repaint_delay == Duration::ZERO
        && hover[WARMUP_PASSES + 1].repaint_delay == Duration::ZERO;
    let quiet_again = hover.last().unwrap().repaint_delay == Duration::MAX;
    writeln!(
        md,
        "\nTwo-pass zero-delay grace right after the hover event (passes {WARMUP_PASSES} and \
         {}): {zero_grace}. Back to MAX by the last pass: {quiet_again}\n",
        WARMUP_PASSES + 1
    )
    .unwrap();

    writeln!(md, "\n## A4 -- idle pass cost ({} passes, first {} skipped as warmup)\n", IDLE_PASSES, WARMUP_PASSES).unwrap();
    writeln!(md, "{}", stats_summary("run_us (Context::run: begin_pass + UI closure + end_pass)", &run_us)).unwrap();
    writeln!(md, "\n{}", stats_summary("tessellate_us (Context::tessellate)", &tess_us)).unwrap();
    writeln!(md, "\nmean shapes/pass: {shapes_mean:.1}\n").unwrap();

    print!("{md}");
    std::fs::write(
        concat!(env!("CARGO_MANIFEST_DIR"), "/RESULTS.md"),
        md,
    )
    .expect("write RESULTS.md");
}
