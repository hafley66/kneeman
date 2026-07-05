//! Headless proof that the rsx grammar -> egui pipeline renders and reacts.
//!
//! Renders the `egui_rsx!` view with the wgpu (Metal) test renderer, clicks the button, drains
//! the intent queue into state, and asserts both the state and the rendered pixels changed. Writes
//! three PNGs into ../screenshots/ as the committed proof.

use egui_kittest::{kittest::Queryable as _, Harness};
use egui_rsx_demo::{
    update, view, view_components, view_flex, view_forms, view_reactive, view_styled, view_xp,
    view_xp_glyph, view_xp_pseudo, AppState, Msg,
};
use futures_signals::signal::Mutable;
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

// --- Lab 3: XP/Luna scene (box-shadow bevels + linear-gradient title bar) ---

// Mean luminance (r+g+b) over a short pixel run. Used to test bevel edge direction robustly
// (light vs dark) instead of asserting exact colors that AA might nudge.
fn band_luma(img: &image::RgbaImage, xs: std::ops::Range<i32>, ys: std::ops::Range<i32>) -> f32 {
    let mut sum = 0u32;
    let mut n = 0u32;
    for y in ys.clone() {
        for x in xs.clone() {
            if x < 0 || y < 0 || x as u32 >= img.width() || y as u32 >= img.height() {
                continue;
            }
            let p = img.get_pixel(x as u32, y as u32).0;
            sum += p[0] as u32 + p[1] as u32 + p[2] as u32;
            n += 1;
        }
    }
    if n == 0 {
        0.0
    } else {
        sum as f32 / n as f32
    }
}

// The four edge-band mean luminances of a rect, in pixel coords: (top, bottom, left, right).
// Sampled a few px in from the corners so overlapping corner bands don't skew a single edge.
fn bevel_edges(img: &image::RgbaImage, r: egui::Rect, ppp: f32) -> (f32, f32, f32, f32) {
    let px = |v: f32| (v * ppp).round() as i32;
    let (l, t, rt, b) = (px(r.left()), px(r.top()), px(r.right()), px(r.bottom()));
    let inset = 4;
    let top = band_luma(img, (l + inset)..(rt - inset), t..(t + 1));
    let bottom = band_luma(img, (l + inset)..(rt - inset), (b - 1)..b);
    let left = band_luma(img, l..(l + 1), (t + inset)..(b - inset));
    let right = band_luma(img, (rt - 1)..rt, (t + inset)..(b - inset));
    (top, bottom, left, right)
}

#[test]
fn xp_window_scene() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(320.0, 260.0))
        .wgpu()
        .build_ui(|ui| view_xp(ui));

    let dir = screenshots_dir();

    // 06: initial render — window with Luna-gradient title bar + raised (un-pressed) OK button.
    harness.run();
    let img06 = harness.render().expect("render 06");
    img06.save(dir.join("06-xp-window.png")).expect("save 06");
    let ppp = img06.width() as f32 / 320.0;

    // Locate the OK button and the title label (points; scaled by ppp for pixel sampling).
    let ok_rect = harness.get_by_label("OK").rect();
    let title_rect = harness.get_by_label("My XP Window").rect();

    // --- bevel assert (raised): top-left edges light, bottom-right edges dark ---
    let (top, bottom, left, right) = bevel_edges(&img06, ok_rect, ppp);
    assert!(
        top > bottom + 40.0,
        "raised button: top edge must be lighter than bottom (top={top}, bottom={bottom})"
    );
    assert!(
        left > right + 40.0,
        "raised button: left edge must be lighter than right (left={left}, right={right})"
    );

    // --- gradient endpoint assert: title bar top pixel lighter/greener than bottom pixel ---
    // Scan a column just left of the title text (inside the title-bar padding = pure gradient).
    let col = ((title_rect.left() - 2.0) * ppp).round() as u32;
    let is_blue = |p: [u8; 4]| {
        p[2] as i32 > 150 && p[2] as i32 > p[0] as i32 + 30 && p[2] as i32 > p[1] as i32 + 20
    };
    let mut blues: Vec<(u32, [u8; 4])> = Vec::new();
    for y in 0..img06.height() {
        let p = img06.get_pixel(col.min(img06.width() - 1), y).0;
        if is_blue(p) {
            blues.push((y, p));
        }
    }
    assert!(
        blues.len() > 8,
        "title-bar gradient must paint a run of blue pixels; found {}",
        blues.len()
    );
    // Compare the gradient endpoints: the topmost blue pixel (#0997ff, g=151) vs the bottommost
    // (#003dd7, g=61). The green channel separates the two ends by ~90, robust to a little AA.
    let top_g = blues.first().unwrap().1[1] as f32;
    let bot_g = blues.last().unwrap().1[1] as f32;
    assert!(
        top_g > bot_g + 40.0,
        "vertical gradient: top stop (#0997ff, g=151) must be greener than bottom (#003dd7, g=61); top_g={top_g}, bot_g={bot_g}"
    );

    // 07: hover the OK button — fill lifts #dfdfdf -> #e8e8e0 (bevel unchanged).
    harness.get_by_label("OK").hover();
    harness.run();
    let img07 = harness.render().expect("render 07");
    img07.save(dir.join("07-xp-hover.png")).expect("save 07");
    assert_ne!(
        img06.as_raw(),
        img07.as_raw(),
        "hover must repaint the button fill"
    );

    // 08: hold the primary button down on OK (no release) so the button is `:active` — the bevel
    // inverts (sunken). Send raw pointer events; the node rect gives the press position.
    let center = harness.get_by_label("OK").rect().center();
    harness.event(egui::Event::PointerMoved(center));
    harness.event(egui::Event::PointerButton {
        pos: center,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::default(),
    });
    harness.run();
    let img08 = harness.render().expect("render 08");
    img08.save(dir.join("08-xp-pressed.png")).expect("save 08");

    // --- inverted bevel assert (pressed): top-left now dark, bottom-right now light ---
    let (ptop, pbottom, pleft, pright) = bevel_edges(&img08, ok_rect, ppp);
    assert!(
        pbottom > ptop + 40.0,
        "pressed button: bottom edge must be lighter than top (inverted bevel); top={ptop}, bottom={pbottom}"
    );
    assert!(
        pright > pleft + 40.0,
        "pressed button: right edge must be lighter than left (inverted bevel); left={pleft}, right={pright}"
    );
    assert_ne!(
        img06.as_raw(),
        img08.as_raw(),
        "pressed state must differ from the initial raised render"
    );
}

// --- Lab 4: flexbox layout (display: flex -> egui_flex) ---

#[test]
fn flex_layout() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(320.0, 200.0))
        .wgpu()
        .build_ui(|ui| view_flex(ui));

    let dir = screenshots_dir();

    // egui_flex stores content sizes across frames, so let the layout settle before the proof
    // render. Nested flex (a flex child that is itself display:flex) needs a couple extra passes
    // to converge grow distribution through both depths.
    for _ in 0..8 {
        harness.run();
    }
    let img = harness.render().expect("render flex");
    img.save(dir.join("09-flex-layout.png"))
        .expect("save 09-flex-layout");

    let header_fill = [0u8, 84, 227, 255]; // .header bg #0054e3
    let fixed_fill = [216u8, 232, 255, 255]; // .fixed bg #d8e8ff
    let grow_fill = [255u8, 247, 224, 255]; // .grow bg #fff7e0

    // Assert 1: column-flex + default align-items: stretch makes `.header` span the FULL width.
    // A header under Lab 2's plain Frame would size to its text; with flex stretch it must reach
    // both viewport edges. Scan every row; pass if any row has header-blue touching both edges.
    let pixels: Vec<_> = img.pixels().collect();
    let (w, h) = (img.width() as usize, img.height() as usize);
    let mut spans_full_width = false;
    for y in 0..h {
        let row = &pixels[y * w..(y + 1) * w];
        let left = row.iter().position(|p| p.0 == header_fill);
        let right = row.iter().rposition(|p| p.0 == header_fill);
        if let (Some(l), Some(r)) = (left, right) {
            if l < 20 && r > w.saturating_sub(21) {
                spans_full_width = true;
                break;
            }
        }
    }
    assert!(
        spans_full_width,
        "column-flex + stretch: .header (#0054e3) must span the full viewport width (reach both edges)"
    );

    // Assert 2: the content-row lays out both children side-by-side (row-flex). Both distinct
    // fills must appear in substantial counts -- rules out the children collapsing or stacking.
    let fixed_hits = img.pixels().filter(|p| p.0 == fixed_fill).count();
    let grow_hits = img.pixels().filter(|p| p.0 == grow_fill).count();
    assert!(
        fixed_hits > 200,
        "row-flex: .fixed (#d8e8ff) must render as a flex item; pixels = {fixed_hits}"
    );
    assert!(
        grow_hits > 200,
        "row-flex: .grow (#fff7e0) must render as a flex item; pixels = {grow_hits}"
    );

    // Assert 3: `flex-grow: 1` makes `.grow` fill the space the 100px `.fixed` leaves, so `.grow`
    // is wider (more pixels) than `.fixed`. Proves grow actually consumed the slack.
    assert!(
        grow_hits > fixed_hits,
        "flex-grow:1 must make .grow wider than .fixed (100px); grow={grow_hits} fixed={fixed_hits}"
    );
}

// --- Lab 5 slice 2: SVG glyph (background-image: svg-load -> rasterized-then-baked texture) ---

#[test]
fn xp_glyph_scene() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(320.0, 200.0))
        .wgpu()
        .build_ui(|ui| view_xp_glyph(ui));

    let dir = screenshots_dir();

    // egui_flex stores item sizes across frames; let the layout settle before the proof render.
    for _ in 0..8 {
        harness.run();
    }
    let img = harness.render().expect("render glyph");
    img.save(dir.join("10-xp-glyph.png"))
        .expect("save 10-xp-glyph");

    // Count pure-black opaque pixels across the whole image. The checkmark SVG fills black on
    // transparent; alpha-composited over the window bg (#ece9d8) the check pixels land at exactly
    // #000000 and nothing else in the scene produces pure black (title text is white, body labels
    // are #222222, title bar is a blue gradient). At 4x scale the 7x7 checkmark SVG rasterizes to
    // 28x28 = 784px; the check path fills roughly half -> expect >100 pure-black pixels.
    let black_hits: u32 = img
        .pixels()
        .filter(|p| p.0 == [0, 0, 0, 255])
        .count() as u32;
    assert!(
        black_hits > 100,
        "svg-load checkmark must rasterize+paint: expected >100 pure-black pixels in the scene, found {black_hits}"
    );

    // Sanity: the scene must NOT be dominated by black. Catches the failure mode where the SVG
    // texture stretched across the whole window or the rasterized all-opaque bug.
    let total = (img.width() * img.height()) as u32;
    assert!(
        black_hits < total / 4,
        "check glyph must be small relative to the scene; black_hits={black_hits} total={total}"
    );
}

// --- Lab 5 slice 3: ::before/::after pseudo-elements (etched box + checkmark glyph) ---

#[test]
fn xp_pseudo_scene() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(320.0, 220.0))
        .wgpu()
        .build_ui(|ui| view_xp_pseudo(ui));

    let dir = screenshots_dir();

    for _ in 0..8 {
        harness.run();
    }
    let img = harness.render().expect("render pseudo");
    img.save(dir.join("11-xp-pseudo.png"))
        .expect("save 11-xp-pseudo");

    // ::after proves itself the same way as slice 2's checkmark: pure-black pixels from the SVG
    // fill (the only pure-black source in the scene).
    let black_hits: u32 = img
        .pixels()
        .filter(|p| p.0 == [0, 0, 0, 255])
        .count() as u32;
    assert!(
        black_hits > 30,
        "::after checkmark must paint: expected >30 pure-black pixels (7x7 SVG at 1x = ~25 black), found {black_hits}"
    );

    // ::before proves itself via its etched bevel stack: the 4-layer inset box-shadow includes
    // `inset 2px 2px var(--window-frame)` = #0a0a0a on the inside-right/bottom edges. Count
    // window-frame pixels; the title-bar gradient has none, body labels are #222222, only the
    // ::before bevel produces this exact color.
    let frame_color = [10u8, 10, 10, 255];
    let frame_hits: u32 = img
        .pixels()
        .filter(|p| p.0 == frame_color)
        .count() as u32;
    assert!(
        frame_hits > 10,
        "::before etched bevel must paint window-frame (#0a0a0a) inside-right/bottom edges; found {frame_hits} pixels"
    );

    // Sanity: the title text is white, the ::before box fill is white. Both contribute. The
    // scene should have meaningful white pixels, ruling out the failure where neither painted.
    let white_hits: u32 = img
        .pixels()
        .filter(|p| p.0 == [255, 255, 255, 255])
        .count() as u32;
    assert!(
        white_hits > 50,
        "white pixels (title text + ::before box fill) must appear; found {white_hits}"
    );
}

// --- Lab 6: components (XpWindow + XpGroupBox + XpButton via `<PascalCase />` invocation) ---

#[test]
fn component_scene() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(320.0, 260.0))
        .wgpu()
        .build_ui(|ui| view_components(ui));

    let dir = screenshots_dir();

    for _ in 0..8 {
        harness.run();
    }
    let img = harness.render().expect("render components");
    img.save(dir.join("12-components.png"))
        .expect("save 12-components");

    // The component scene has the same visual shape as view_xp: a Luna-gradient title bar with
    // white text, two raised bevel buttons inside a groupbox with a legend. Assert the scene
    // painted each piece via color/pixel counts.

    // 1. The title text "Component scene" is white. Find white pixels in the title-bar gradient
    //    band -- the gradient itself is blue, body labels are #222222, so white pixels only come
    //    from the title text.
    let white_hits: u32 = img
        .pixels()
        .filter(|p| p.0 == [255, 255, 255, 255])
        .count() as u32;
    assert!(
        white_hits > 20,
        "title text (white) must paint; found {white_hits} white pixels"
    );

    // 2. The Luna gradient paints a solid band of blue. is_blue matches the gradient endpoints
    //    (#0997ff, #003dd7) and intermediates.
    let is_blue = |p: [u8; 4]| {
        p[2] as i32 > 150 && p[2] as i32 > p[0] as i32 + 30 && p[2] as i32 > p[1] as i32 + 20
    };
    let blue_hits: u32 = img.pixels().filter(|p| is_blue(p.0)).count() as u32;
    assert!(
        blue_hits > 500,
        "Luna title-bar gradient must paint a blue band; found {blue_hits} blue pixels"
    );

    // 3. Both buttons are present in the egui tree, AND the legend label "Buttons" rendered.
    // Kittest queries the widget tree (not pixels), so this is robust to anti-aliasing. The
    // legend text color (#003c74) is too AA-shifted at 12px to pixel-count reliably (verified:
    // pure (0,60,116) has 0 hits while AA-shifted neighbors like (13,69,121) appear ~5x each),
    // so the widget query is the right granularity.
    let _ok_rect = harness.get_by_label("OK").rect();
    let _cancel_rect = harness.get_by_label("Cancel").rect();
    let _legend_rect = harness.get_by_label("Buttons").rect();
    // Touching each label is enough; .rect() panics if the label is missing. The legend "Buttons"
    // only exists because XpGroupBox rendered it -- proves the component ran.
}

// --- Lab 7: reactivity (Mutable<i32> drives rsx; .set() between frames is visible) ---

#[test]
fn reactive_scene() {
    // The Mutable is the only state. The view reads it via `.get()` every frame; we mutate it
    // via `.set(...)` between frames. No signal subscription, no request_repaint wiring needed
    // inside the test because kittest's harness.run() drives frames on demand. The README's
    // "production wiring" note covers how a real app bridges `Mutable::signal` to egui's
    // request_repaint to wake the loop when idle.
    let counter = Mutable::new(0i32);

    let mut harness = Harness::builder()
        .with_size(egui::vec2(320.0, 200.0))
        .wgpu()
        .build_ui(|ui| view_reactive(ui, &counter));

    let dir = screenshots_dir();

    // 13: initial render -- counter reads 0.
    harness.run();
    let img_zero = harness.render().expect("render initial reactive");
    img_zero
        .save(dir.join("13-reactive-zero.png"))
        .expect("save 13-reactive-zero");

    // The label "count: 0" must be in the egui tree -- proves the Mutable's current value flowed
    // through to the rendered text. (We can't pixel-count "0" because the glyph is small and AA-
    // shifted; the widget query is the right granularity, same lesson as the legend in test 12.)
    let _zero_label_rect = harness.get_by_label("count: 0").rect();

    // 14: external mutation -- mutate the Mutable OUTSIDE the rsx block (this is the "thread-safe
    // external state update" path), then run another frame. The view re-reads `.get()` and now
    // sees 7. No rerender plumbing on the macro side: immediate-mode just runs the closure again.
    counter.set(7);
    harness.run();
    let img_seven = harness.render().expect("render after set");
    img_seven
        .save(dir.join("14-reactive-seven.png"))
        .expect("save 14-reactive-seven");

    // The new label appears and the old one is gone (egui labels are replaced, not appended).
    let _seven_label_rect = harness.get_by_label("count: 7").rect();
    assert!(
        harness.query_by_label("count: 0").is_none(),
        "old `count: 0` label must be gone after the counter moved to 7"
    );

    // Pixel-level proof: the two frames must differ -- rules out the failure where the rsx block
    // captured `count` at first-frame time (move-bug) and ignored later mutations.
    assert_ne!(
        img_zero.as_raw(),
        img_seven.as_raw(),
        "the counter must visibly change between frames (0 -> 7)"
    );

    // 15: the increment button must ALSO mutate the Mutable when clicked. This exercises the
    // closure path: `onclick: move || counter.set(count + 1)` -- the closure captured `counter`
    // by reference (the &Mutable<i32>) and `count` by value (the snapshot at frame start). Click
    // -> handler fires -> counter goes from 7 to 8 -> next frame shows 8.
    harness.get_by_label("increment").click();
    harness.run();
    let _eight_label_rect = harness.get_by_label("count: 8").rect();
    let img_eight = harness.render().expect("render after click");
    img_eight
        .save(dir.join("15-reactive-clicked.png"))
        .expect("save 15-reactive-clicked");

    assert_ne!(
        img_seven.as_raw(),
        img_eight.as_raw(),
        "clicking the button must increment the counter (7 -> 8)"
    );
}

// --- Lab 8: signal-bound form widgets (checkbox + textinput + slider via Mutable<T>) ---

#[test]
fn forms_scene() {
    // Each widget gets its own Mutable<T>. The macro reads via .get()/.get_cloned() and writes via
    // .set(v) inside the onchange closure. Because Mutable<T> is Clone, every closure captures its
    // own setter -- sidesteps the &mut Vec<Intent> reborrow limit that onclick-on-buttons hits.
    let flag = Mutable::new(false);
    let name = Mutable::new(String::from("alice"));
    let grav = Mutable::new(1500.0);

    let mut harness = Harness::builder()
        .with_size(egui::vec2(360.0, 240.0))
        .wgpu()
        .build_ui(|ui| view_forms(ui, &flag, &name, &grav));

    let dir = screenshots_dir();

    // 16: initial render. All three widgets visible; the summary label reflects current state.
    harness.run();
    let img_init = harness.render().expect("render forms initial");
    img_init.save(dir.join("16-forms-initial.png")).expect("save 16");

    // The checkbox is queryable by its label in the egui widget tree. (The slider's .text("gravity")
    // is part of the slider widget's label, not a separate node -- kittest's get_by_label doesn't
    // index it. The checkbox works because egui::checkbox registers a separate labeled widget.)
    let _cb = harness.get_by_label("Enable gravity tune").rect();

    // 17: toggle the checkbox by clicking it. The widget's `changed()` fires -> the onchange
    // closure runs -> flag.set(true) -> next frame the checkbox shows checked AND the summary
    // reflects it. This is the signal round-trip: widget -> closure -> Mutable -> re-render.
    harness.get_by_label("Enable gravity tune").click();
    harness.run();
    let img_after_check = harness.render().expect("render after checkbox");
    img_after_check
        .save(dir.join("17-forms-checkbox.png"))
        .expect("save 17");
    assert!(
        flag.get(),
        "checkbox onchange closure must have set flag to true"
    );
    assert_ne!(
        img_init.as_raw(),
        img_after_check.as_raw(),
        "toggling checkbox must visibly change the scene"
    );

    // 18: drag the slider. The slider's `changed()` fires each frame of the drag; the onchange
    // closure runs each time, updating grav. Hard to simulate a real drag in kittest; instead
    // set grav externally (the same path a Mutable<SimState>.tune.gravity edit would take from
    // the reducer) and verify the slider + summary reflect the new value next frame.
    grav.set(2800.0);
    harness.run();
    let img_after_grav = harness.render().expect("render after grav change");
    img_after_grav
        .save(dir.join("18-forms-slider.png"))
        .expect("save 18");
    assert_ne!(
        img_after_check.as_raw(),
        img_after_grav.as_raw(),
        "changing grav Mutable between frames must visibly update the slider + summary"
    );

    // 19: type into the textinput. Kittest doesn't ship a keyboard-typing helper as cleanly as
    // clicking, so mutate name externally (same path as reducer-driven name changes via the
    // Store subscriber bridge from the architecture plan).
    name.set(String::from("bob"));
    harness.run();
    let img_after_name = harness.render().expect("render after name change");
    img_after_name
        .save(dir.join("19-forms-textinput.png"))
        .expect("save 19");
    assert_ne!(
        img_after_grav.as_raw(),
        img_after_name.as_raw(),
        "changing name Mutable between frames must visibly update the textinput + summary"
    );
}
