//! Headless proof that the rsx grammar -> egui pipeline renders and reacts.
//!
//! Renders the `egui_rsx!` view with the wgpu (Metal) test renderer, clicks the button, drains
//! the intent queue into state, and asserts both the state and the rendered pixels changed. Writes
//! three PNGs into ../screenshots/ as the committed proof.

use egui_kittest::{kittest::Queryable as _, Harness};
use egui_rsx_demo::{update, view, view_styled, AppState, Msg};
use std::cell::RefCell;
use std::path::PathBuf;

fn screenshots_dir() -> PathBuf {
    // CARGO_MANIFEST_DIR is the `demo/` crate dir; screenshots live one level up.
    let mut dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    dir.pop();
    dir.push("screenshots");
    std::fs::create_dir_all(&dir).expect("create screenshots dir");
    dir
}

#[test]
fn rsx_egui_pipeline_renders_and_reacts() {
    // RefCell so the harness closure can borrow state/out every frame while the test drains
    // them between runs (interior mutability sidesteps the &mut aliasing).
    let state = RefCell::new(AppState {
        count: 0,
        rows: vec!["alpha".to_string(), "beta".to_string()],
    });
    let out: RefCell<Vec<Msg>> = RefCell::new(Vec::new());

    let mut harness = Harness::builder()
        .with_size(egui::vec2(300.0, 220.0))
        .wgpu()
        .build_ui(|ui| {
            let s = state.borrow();
            let mut o = out.borrow_mut();
            view(ui, &s, &mut o);
        });

    let dir = screenshots_dir();

    // 1. initial frame (count = 0, no "high" label)
    harness.run();
    let img_initial = harness.render().expect("render initial");
    img_initial
        .save(dir.join("01-initial.png"))
        .expect("save 01-initial");

    // 2. click "increment", let the event land, then drain intents into state (intent-dam:
    //    the view never mutates state; the caller applies queued Msgs after the ui pass).
    harness.get_by_label("increment").click();
    harness.run();
    {
        let mut s = state.borrow_mut();
        let mut o = out.borrow_mut();
        update(&mut s, &mut o);
    }
    harness.run(); // re-render with the new count
    harness.remove_cursor(); // drop the mouse-cursor overlay so the PNG shows only the UI
    harness.run();
    let img_after = harness.render().expect("render after click");
    img_after
        .save(dir.join("02-after-click.png"))
        .expect("save 02-after-click");

    assert_eq!(
        state.borrow().count,
        1,
        "one click must produce exactly one Inc"
    );
    assert_ne!(
        img_initial.as_raw(),
        img_after.as_raw(),
        "rendered output must change after the click (count label 0 -> 1)"
    );

    // 3. drive count past the `if count > 2` threshold to reveal the "high" label branch.
    state.borrow_mut().count = 3;
    harness.run();
    let img_if = harness.render().expect("render if-branch");
    img_if
        .save(dir.join("03-if-branch.png"))
        .expect("save 03-if-branch");

    assert_ne!(
        img_after.as_raw(),
        img_if.as_raw(),
        "the if-branch must add the 'high' label"
    );
}

#[test]
fn styled_view_bakes_css() {
    // Same structure as `view`, but driven by demo/styles.css. The macro baked the computed CSS
    // values as literals (see expanded.rs); this test proves those literals reach real pixels.
    let state = RefCell::new(AppState {
        count: 0,
        rows: vec!["alpha".to_string(), "beta".to_string()],
    });
    let out: RefCell<Vec<Msg>> = RefCell::new(Vec::new());

    let mut harness = Harness::builder()
        .with_size(egui::vec2(300.0, 220.0))
        .wgpu()
        .build_ui(|ui| {
            let s = state.borrow();
            let mut o = out.borrow_mut();
            view_styled(ui, &s, &mut o);
        });

    let dir = screenshots_dir();

    // 04: the XP-flavored styled view (no pointer, so the button is in its inactive state).
    harness.run();
    let styled = harness.render().expect("render styled");
    styled
        .save(dir.join("04-styled.png"))
        .expect("save 04-styled");

    // Pixel-color assert: the `.panel` background-color (#ece9d8) must survive parse -> cascade ->
    // baked literal -> egui Frame::fill -> wgpu render. Count exact matches rather than sampling a
    // fixed coordinate so the assert is robust to layout shifts.
    let panel_fill = [236u8, 233, 216, 255];
    let panel_hits = styled.pixels().filter(|p| p.0 == panel_fill).count();
    assert!(
        panel_hits > 1000,
        "panel background-color #ece9d8 must dominate the styled image; exact-match pixels = {panel_hits}"
    );

    // The inactive button fill (#f0f0ea) must also be present — proves button visuals were applied.
    let button_fill = [240u8, 240, 234, 255];
    let button_hits = styled.pixels().filter(|p| p.0 == button_fill).count();
    assert!(
        button_hits > 0,
        "inactive button fill #f0f0ea must appear; exact-match pixels = {button_hits}"
    );

    // 05: hover the button. egui_kittest CAN simulate hover — Node::hover() sends a PointerMoved to
    // the node's rect center, so the button enters its `hovered` visuals slot. (Not removing the
    // cursor here: PointerGone would drop the pointer and un-hover the button.)
    harness.get_by_label("increment").hover();
    harness.run();
    let hovered = harness.render().expect("render hover");
    hovered
        .save(dir.join("05-styled-hover.png"))
        .expect("save 05-styled-hover");

    assert_ne!(
        styled.as_raw(),
        hovered.as_raw(),
        "hover must repaint the button (#f0f0ea -> #fff7e0)"
    );

    // The hover fill (#fff7e0) should now be on screen and absent (or rarer) before hover.
    let hover_fill = [255u8, 247, 224, 255];
    let hover_hits_after = hovered.pixels().filter(|p| p.0 == hover_fill).count();
    let hover_hits_before = styled.pixels().filter(|p| p.0 == hover_fill).count();
    assert!(
        hover_hits_after > hover_hits_before,
        "button:hover #fff7e0 must appear only after hover (before = {hover_hits_before}, after = {hover_hits_after})"
    );
}
