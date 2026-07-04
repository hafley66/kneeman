// GENERATED — real expansion of the STYLED `egui_rsx! { stylesheet: "styles.css", .. }` block in
// demo/src/lib.rs::view_styled. Produced by the macro's built-in debug dump (no cargo-expand):
//   touch demo/src/lib.rs && EGUI_RSX_DUMP="$PWD/expanded.rs" cargo build -p egui-rsx-demo
// prettyplease formats it. What Lab 2 proves is visible here:
//   - The CSS cascade ran AT EXPANSION TIME. Every color/size/radius/margin is a baked literal —
//     no stylesheet, selector, or cascade exists at runtime. `.panel` -> Frame fill #ece9d8
//     (236,233,216) + 1px #0054e3 stroke + radius 4 + margin 8.
//   - Specificity resolved: the `.title` label is white (255) on blue (#0054e3) at size 14 — the
//     `.title` rule (class) beat the `label` rule (element) for `color`.
//   - `:hover`/`:active` baked into scoped `ui.visuals_mut()` widget slots: inactive #f0f0ea
//     (240,240,234), hovered #fff7e0 (255,247,224), restored after the button call.
//   - The UNSTYLED `view` (no header) still expands exactly as Lab 1: `Frame::group(ui.style())`
//     + plain `ui.label(..)`, keeping screenshots 01/02/03 byte-identical.
fn view_styled(ui: &mut egui::Ui, state: &AppState, out: &mut Vec<Msg>) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgba_unmultiplied(236u8, 233u8, 216u8, 255u8))
        .stroke(
            egui::Stroke::new(
                1f32,
                egui::Color32::from_rgba_unmultiplied(0u8, 84u8, 227u8, 255u8),
            ),
        )
        .corner_radius(egui::CornerRadius::same(4u8))
        .inner_margin(egui::Margin::same(8i8))
        .show(
            ui,
            |ui| {
                let _egui_rsx_class = "panel";
                ui.label(
                    egui::RichText::new("rsx + css")
                        .color(
                            egui::Color32::from_rgba_unmultiplied(
                                255u8,
                                255u8,
                                255u8,
                                255u8,
                            ),
                        )
                        .size(14f32)
                        .background_color(
                            egui::Color32::from_rgba_unmultiplied(
                                0u8,
                                84u8,
                                227u8,
                                255u8,
                            ),
                        ),
                );
                ui.label(
                    egui::RichText::new(::std::format!("count: {0:}", state.count))
                        .color(
                            egui::Color32::from_rgba_unmultiplied(
                                51u8,
                                51u8,
                                51u8,
                                255u8,
                            ),
                        ),
                );
                {
                    let __prev_visuals = ui.visuals().clone();
                    ui.visuals_mut().widgets.inactive.weak_bg_fill = egui::Color32::from_rgba_unmultiplied(
                        240u8,
                        240u8,
                        234u8,
                        255u8,
                    );
                    ui.visuals_mut().widgets.inactive.bg_fill = egui::Color32::from_rgba_unmultiplied(
                        240u8,
                        240u8,
                        234u8,
                        255u8,
                    );
                    ui.visuals_mut().widgets.inactive.corner_radius = egui::CornerRadius::same(
                        3u8,
                    );
                    ui.visuals_mut().widgets.hovered.corner_radius = egui::CornerRadius::same(
                        3u8,
                    );
                    ui.visuals_mut().widgets.active.corner_radius = egui::CornerRadius::same(
                        3u8,
                    );
                    ui.visuals_mut().widgets.hovered.weak_bg_fill = egui::Color32::from_rgba_unmultiplied(
                        255u8,
                        247u8,
                        224u8,
                        255u8,
                    );
                    ui.visuals_mut().widgets.hovered.bg_fill = egui::Color32::from_rgba_unmultiplied(
                        255u8,
                        247u8,
                        224u8,
                        255u8,
                    );
                    ui.visuals_mut().widgets.active.weak_bg_fill = egui::Color32::from_rgba_unmultiplied(
                        240u8,
                        240u8,
                        234u8,
                        255u8,
                    );
                    ui.visuals_mut().widgets.active.bg_fill = egui::Color32::from_rgba_unmultiplied(
                        240u8,
                        240u8,
                        234u8,
                        255u8,
                    );
                    let __resp = ui
                        .button(
                            egui::RichText::new("increment")
                                .color(
                                    egui::Color32::from_rgba_unmultiplied(
                                        34u8,
                                        34u8,
                                        34u8,
                                        255u8,
                                    ),
                                ),
                        );
                    if __resp.clicked() {
                        (|| out.push(Msg::Inc))();
                    }
                    *ui.visuals_mut() = __prev_visuals;
                }
                for name in &state.rows {
                    ui.label(
                        egui::RichText::new(::std::format!("{name}"))
                            .color(
                                egui::Color32::from_rgba_unmultiplied(
                                    51u8,
                                    51u8,
                                    51u8,
                                    255u8,
                                ),
                            ),
                    );
                }
                if state.count > 2 {
                    ui.label(
                        egui::RichText::new("high")
                            .color(
                                egui::Color32::from_rgba_unmultiplied(
                                    51u8,
                                    51u8,
                                    51u8,
                                    255u8,
                                ),
                            ),
                    );
                }
            },
        );
}
