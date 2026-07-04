// GENERATED -- real macro expansion of every STYLED egui_rsx! block in demo/src/lib.rs. Regenerate:
//   rm -f expanded.rs && touch demo/src/lib.rs && EGUI_RSX_DUMP="$PWD/expanded.rs" cargo build -p egui-rsx-demo
// Each styled view is dumped as its own fn so the file reads top-to-bottom as one Rust source.
// styles.css views come first (truncate + banner), other stylesheets append. Same-stem dumps get
// a numeric suffix so the file is always valid (no duplicate fn names).

fn view_styles_1(ui: &mut egui::Ui) {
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

fn view_xp_1(ui: &mut egui::Ui) {
    {
        let __ir = egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(236u8, 233u8, 216u8, 255u8))
            .inner_margin(egui::Margin::same(3i8))
            .show(
                ui,
                |ui| {
                    let _egui_rsx_class = "window";
                    {
                        let __bg = ui.painter().add(egui::Shape::Noop);
                        let __ir = egui::Frame::new()
                            .inner_margin(egui::Margin::same(4i8))
                            .show(
                                ui,
                                |ui| {
                                    let _egui_rsx_class = "title-bar";
                                    ui.label(
                                        egui::RichText::new("My XP Window")
                                            .color(
                                                egui::Color32::from_rgba_unmultiplied(
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                ),
                                            )
                                            .size(13f32),
                                    );
                                },
                            );
                        let __r = __ir.response.rect;
                        let mut __mesh = egui::Mesh::default();
                        {
                            let __y0 = __r.top() + 0f32 * __r.height();
                            let __y1 = __r.top() + 0.08f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        9u8,
                                        151u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        9u8,
                                        151u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.08f32 * __r.height();
                            let __y1 = __r.top() + 0.4f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.4f32 * __r.height();
                            let __y1 = __r.top() + 0.88f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.88f32 * __r.height();
                            let __y1 = __r.top() + 0.95f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.95f32 * __r.height();
                            let __y1 = __r.top() + 0.96f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.96f32 * __r.height();
                            let __y1 = __r.top() + 1f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        ui.painter().set(__bg, __mesh);
                    }
                    egui::Frame::new()
                        .inner_margin(egui::Margin::same(8i8))
                        .show(
                            ui,
                            |ui| {
                                let _egui_rsx_class = "window-body";
                                ui.label(
                                    egui::RichText::new("A raised 3D button:")
                                        .color(
                                            egui::Color32::from_rgba_unmultiplied(
                                                34u8,
                                                34u8,
                                                34u8,
                                                255u8,
                                            ),
                                        )
                                        .size(12f32),
                                );
                                {
                                    let __prev_visuals = ui.visuals().clone();
                                    ui.visuals_mut().widgets.inactive.weak_bg_fill = egui::Color32::from_rgba_unmultiplied(
                                        223u8,
                                        223u8,
                                        223u8,
                                        255u8,
                                    );
                                    ui.visuals_mut().widgets.inactive.bg_fill = egui::Color32::from_rgba_unmultiplied(
                                        223u8,
                                        223u8,
                                        223u8,
                                        255u8,
                                    );
                                    ui.visuals_mut().widgets.hovered.weak_bg_fill = egui::Color32::from_rgba_unmultiplied(
                                        232u8,
                                        232u8,
                                        224u8,
                                        255u8,
                                    );
                                    ui.visuals_mut().widgets.hovered.bg_fill = egui::Color32::from_rgba_unmultiplied(
                                        232u8,
                                        232u8,
                                        224u8,
                                        255u8,
                                    );
                                    ui.visuals_mut().widgets.active.weak_bg_fill = egui::Color32::from_rgba_unmultiplied(
                                        214u8,
                                        210u8,
                                        202u8,
                                        255u8,
                                    );
                                    ui.visuals_mut().widgets.active.bg_fill = egui::Color32::from_rgba_unmultiplied(
                                        214u8,
                                        210u8,
                                        202u8,
                                        255u8,
                                    );
                                    ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::NONE;
                                    ui.visuals_mut().widgets.inactive.corner_radius = egui::CornerRadius::ZERO;
                                    ui.visuals_mut().widgets.inactive.expansion = 0.0;
                                    ui.visuals_mut().widgets.hovered.bg_stroke = egui::Stroke::NONE;
                                    ui.visuals_mut().widgets.hovered.corner_radius = egui::CornerRadius::ZERO;
                                    ui.visuals_mut().widgets.hovered.expansion = 0.0;
                                    ui.visuals_mut().widgets.active.bg_stroke = egui::Stroke::NONE;
                                    ui.visuals_mut().widgets.active.corner_radius = egui::CornerRadius::ZERO;
                                    ui.visuals_mut().widgets.active.expansion = 0.0;
                                    let __resp = ui
                                        .button(
                                            egui::RichText::new("OK")
                                                .color(
                                                    egui::Color32::from_rgba_unmultiplied(
                                                        34u8,
                                                        34u8,
                                                        34u8,
                                                        255u8,
                                                    ),
                                                ),
                                        );
                                    let __r = __resp.rect;
                                    if __resp.is_pointer_button_down_on() {
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.top()),
                                                    egui::pos2(__r.left() + 2f32, __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    128u8,
                                                    128u8,
                                                    128u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.top()),
                                                    egui::pos2(__r.right(), __r.top() + 2f32),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    128u8,
                                                    128u8,
                                                    128u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.right() + -2f32, __r.top()),
                                                    egui::pos2(__r.right(), __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    223u8,
                                                    223u8,
                                                    223u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.bottom() + -2f32),
                                                    egui::pos2(__r.right(), __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    223u8,
                                                    223u8,
                                                    223u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.top()),
                                                    egui::pos2(__r.left() + 1f32, __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    10u8,
                                                    10u8,
                                                    10u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.top()),
                                                    egui::pos2(__r.right(), __r.top() + 1f32),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    10u8,
                                                    10u8,
                                                    10u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.right() + -1f32, __r.top()),
                                                    egui::pos2(__r.right(), __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.bottom() + -1f32),
                                                    egui::pos2(__r.right(), __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                ),
                                            );
                                    } else if __resp.hovered() {
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.top()),
                                                    egui::pos2(__r.left() + 2f32, __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    223u8,
                                                    223u8,
                                                    223u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.top()),
                                                    egui::pos2(__r.right(), __r.top() + 2f32),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    223u8,
                                                    223u8,
                                                    223u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.right() + -2f32, __r.top()),
                                                    egui::pos2(__r.right(), __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    128u8,
                                                    128u8,
                                                    128u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.bottom() + -2f32),
                                                    egui::pos2(__r.right(), __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    128u8,
                                                    128u8,
                                                    128u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.top()),
                                                    egui::pos2(__r.left() + 1f32, __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.top()),
                                                    egui::pos2(__r.right(), __r.top() + 1f32),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.right() + -1f32, __r.top()),
                                                    egui::pos2(__r.right(), __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    10u8,
                                                    10u8,
                                                    10u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.bottom() + -1f32),
                                                    egui::pos2(__r.right(), __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    10u8,
                                                    10u8,
                                                    10u8,
                                                    255u8,
                                                ),
                                            );
                                    } else {
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.top()),
                                                    egui::pos2(__r.left() + 2f32, __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    223u8,
                                                    223u8,
                                                    223u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.top()),
                                                    egui::pos2(__r.right(), __r.top() + 2f32),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    223u8,
                                                    223u8,
                                                    223u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.right() + -2f32, __r.top()),
                                                    egui::pos2(__r.right(), __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    128u8,
                                                    128u8,
                                                    128u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.bottom() + -2f32),
                                                    egui::pos2(__r.right(), __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    128u8,
                                                    128u8,
                                                    128u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.top()),
                                                    egui::pos2(__r.left() + 1f32, __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.top()),
                                                    egui::pos2(__r.right(), __r.top() + 1f32),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.right() + -1f32, __r.top()),
                                                    egui::pos2(__r.right(), __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    10u8,
                                                    10u8,
                                                    10u8,
                                                    255u8,
                                                ),
                                            );
                                        ui.painter()
                                            .rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(__r.left(), __r.bottom() + -1f32),
                                                    egui::pos2(__r.right(), __r.bottom()),
                                                ),
                                                egui::CornerRadius::ZERO,
                                                egui::Color32::from_rgba_unmultiplied(
                                                    10u8,
                                                    10u8,
                                                    10u8,
                                                    255u8,
                                                ),
                                            );
                                    }
                                    let _ = __resp;
                                    *ui.visuals_mut() = __prev_visuals;
                                }
                                {
                                    let __ir = egui::Frame::new()
                                        .fill(
                                            egui::Color32::from_rgba_unmultiplied(
                                                236u8,
                                                233u8,
                                                216u8,
                                                255u8,
                                            ),
                                        )
                                        .inner_margin(egui::Margin::same(8i8))
                                        .show(
                                            ui,
                                            |ui| {
                                                let _egui_rsx_class = "groupbox";
                                                ui.label(
                                                    egui::RichText::new("Options")
                                                        .color(
                                                            egui::Color32::from_rgba_unmultiplied(
                                                                0u8,
                                                                60u8,
                                                                116u8,
                                                                255u8,
                                                            ),
                                                        )
                                                        .size(12f32),
                                                );
                                                ui.label(
                                                    egui::RichText::new("item one")
                                                        .color(
                                                            egui::Color32::from_rgba_unmultiplied(
                                                                34u8,
                                                                34u8,
                                                                34u8,
                                                                255u8,
                                                            ),
                                                        )
                                                        .size(12f32),
                                                );
                                                ui.label(
                                                    egui::RichText::new("item two")
                                                        .color(
                                                            egui::Color32::from_rgba_unmultiplied(
                                                                34u8,
                                                                34u8,
                                                                34u8,
                                                                255u8,
                                                            ),
                                                        )
                                                        .size(12f32),
                                                );
                                            },
                                        );
                                    let __r = __ir.response.rect;
                                    ui.painter()
                                        .rect_filled(
                                            egui::Rect::from_min_max(
                                                egui::pos2(__r.left(), __r.top()),
                                                egui::pos2(__r.left() + 1f32, __r.bottom()),
                                            ),
                                            egui::CornerRadius::ZERO,
                                            egui::Color32::from_rgba_unmultiplied(
                                                128u8,
                                                128u8,
                                                128u8,
                                                255u8,
                                            ),
                                        );
                                    ui.painter()
                                        .rect_filled(
                                            egui::Rect::from_min_max(
                                                egui::pos2(__r.left(), __r.top()),
                                                egui::pos2(__r.right(), __r.top() + 1f32),
                                            ),
                                            egui::CornerRadius::ZERO,
                                            egui::Color32::from_rgba_unmultiplied(
                                                128u8,
                                                128u8,
                                                128u8,
                                                255u8,
                                            ),
                                        );
                                    ui.painter()
                                        .rect_filled(
                                            egui::Rect::from_min_max(
                                                egui::pos2(__r.right() + -1f32, __r.top()),
                                                egui::pos2(__r.right(), __r.bottom()),
                                            ),
                                            egui::CornerRadius::ZERO,
                                            egui::Color32::from_rgba_unmultiplied(
                                                255u8,
                                                255u8,
                                                255u8,
                                                255u8,
                                            ),
                                        );
                                    ui.painter()
                                        .rect_filled(
                                            egui::Rect::from_min_max(
                                                egui::pos2(__r.left(), __r.bottom() + -1f32),
                                                egui::pos2(__r.right(), __r.bottom()),
                                            ),
                                            egui::CornerRadius::ZERO,
                                            egui::Color32::from_rgba_unmultiplied(
                                                255u8,
                                                255u8,
                                                255u8,
                                                255u8,
                                            ),
                                        );
                                }
                            },
                        );
                },
            );
        let __r = __ir.response.rect;
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.left() + 2f32, __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.right(), __r.top() + 2f32),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.right() + -2f32, __r.top()),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.bottom() + -2f32),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.left() + 1f32, __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(223u8, 223u8, 223u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.right(), __r.top() + 1f32),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(223u8, 223u8, 223u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.right() + -1f32, __r.top()),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(10u8, 10u8, 10u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.bottom() + -1f32),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(10u8, 10u8, 10u8, 255u8),
            );
    }
}

fn view_flex_1(ui: &mut egui::Ui) {
    {
        let __ir = egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(236u8, 233u8, 216u8, 255u8))
            .stroke(
                egui::Stroke::new(
                    1f32,
                    egui::Color32::from_rgba_unmultiplied(119u8, 119u8, 119u8, 255u8),
                ),
            )
            .corner_radius(egui::CornerRadius::same(4u8))
            .inner_margin(egui::Margin::same(8i8))
            .show(
                ui,
                |ui| {
                    let _egui_rsx_class = "flex-root";
                    egui_flex::Flex::new()
                        .direction(egui_flex::FlexDirection::Vertical)
                        .gap(egui::vec2(8f32, 8f32))
                        .w_full()
                        .show(
                            ui,
                            |__flex| {
                                __flex
                                    .add_ui(
                                        egui_flex::item()
                                            .frame(
                                                egui::Frame::new()
                                                    .fill(
                                                        egui::Color32::from_rgba_unmultiplied(
                                                            0u8,
                                                            84u8,
                                                            227u8,
                                                            255u8,
                                                        ),
                                                    )
                                                    .inner_margin(egui::Margin::same(6i8)),
                                            ),
                                        |ui| {
                                            let _egui_rsx_class = "header";
                                            ui.label(
                                                egui::RichText::new("flex: column -> row -> grow")
                                                    .color(
                                                        egui::Color32::from_rgba_unmultiplied(
                                                            34u8,
                                                            34u8,
                                                            34u8,
                                                            255u8,
                                                        ),
                                                    ),
                                            );
                                        },
                                    );
                                __flex
                                    .add_flex(
                                        egui_flex::item()
                                            .frame(
                                                egui::Frame::new()
                                                    .fill(
                                                        egui::Color32::from_rgba_unmultiplied(
                                                            240u8,
                                                            240u8,
                                                            234u8,
                                                            255u8,
                                                        ),
                                                    )
                                                    .inner_margin(egui::Margin::same(6i8)),
                                            ),
                                        egui_flex::Flex::new().gap(egui::vec2(8f32, 8f32)).w_full(),
                                        |__flex| {
                                            __flex
                                                .add_ui(
                                                    egui_flex::item(),
                                                    |ui| {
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
                                                                240u8,
                                                                240u8,
                                                                234u8,
                                                                255u8,
                                                            );
                                                            ui.visuals_mut().widgets.hovered.bg_fill = egui::Color32::from_rgba_unmultiplied(
                                                                240u8,
                                                                240u8,
                                                                234u8,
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
                                                                    egui::RichText::new("Cut")
                                                                        .color(
                                                                            egui::Color32::from_rgba_unmultiplied(
                                                                                34u8,
                                                                                34u8,
                                                                                34u8,
                                                                                255u8,
                                                                            ),
                                                                        ),
                                                                );
                                                            let _ = __resp;
                                                            *ui.visuals_mut() = __prev_visuals;
                                                        }
                                                    },
                                                );
                                            __flex
                                                .add_ui(
                                                    egui_flex::item(),
                                                    |ui| {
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
                                                                240u8,
                                                                240u8,
                                                                234u8,
                                                                255u8,
                                                            );
                                                            ui.visuals_mut().widgets.hovered.bg_fill = egui::Color32::from_rgba_unmultiplied(
                                                                240u8,
                                                                240u8,
                                                                234u8,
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
                                                                    egui::RichText::new("Copy")
                                                                        .color(
                                                                            egui::Color32::from_rgba_unmultiplied(
                                                                                34u8,
                                                                                34u8,
                                                                                34u8,
                                                                                255u8,
                                                                            ),
                                                                        ),
                                                                );
                                                            let _ = __resp;
                                                            *ui.visuals_mut() = __prev_visuals;
                                                        }
                                                    },
                                                );
                                            __flex
                                                .add_ui(
                                                    egui_flex::item(),
                                                    |ui| {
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
                                                                240u8,
                                                                240u8,
                                                                234u8,
                                                                255u8,
                                                            );
                                                            ui.visuals_mut().widgets.hovered.bg_fill = egui::Color32::from_rgba_unmultiplied(
                                                                240u8,
                                                                240u8,
                                                                234u8,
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
                                                                    egui::RichText::new("Paste")
                                                                        .color(
                                                                            egui::Color32::from_rgba_unmultiplied(
                                                                                34u8,
                                                                                34u8,
                                                                                34u8,
                                                                                255u8,
                                                                            ),
                                                                        ),
                                                                );
                                                            let _ = __resp;
                                                            *ui.visuals_mut() = __prev_visuals;
                                                        }
                                                    },
                                                );
                                        },
                                    );
                                __flex
                                    .add_flex(
                                        egui_flex::item()
                                            .frame(
                                                egui::Frame::new()
                                                    .fill(
                                                        egui::Color32::from_rgba_unmultiplied(
                                                            255u8,
                                                            255u8,
                                                            255u8,
                                                            255u8,
                                                        ),
                                                    )
                                                    .inner_margin(egui::Margin::same(6i8)),
                                            ),
                                        egui_flex::Flex::new().gap(egui::vec2(8f32, 8f32)).w_full(),
                                        |__flex| {
                                            __flex
                                                .add_ui(
                                                    egui_flex::item()
                                                        .frame(
                                                            egui::Frame::new()
                                                                .fill(
                                                                    egui::Color32::from_rgba_unmultiplied(
                                                                        216u8,
                                                                        232u8,
                                                                        255u8,
                                                                        255u8,
                                                                    ),
                                                                )
                                                                .stroke(
                                                                    egui::Stroke::new(
                                                                        1f32,
                                                                        egui::Color32::from_rgba_unmultiplied(
                                                                            64u8,
                                                                            128u8,
                                                                            192u8,
                                                                            255u8,
                                                                        ),
                                                                    ),
                                                                )
                                                                .inner_margin(egui::Margin::same(6i8)),
                                                        ),
                                                    |ui| {
                                                        let _egui_rsx_class = "fixed";
                                                        ui.label(
                                                            egui::RichText::new("fixed 100px")
                                                                .color(
                                                                    egui::Color32::from_rgba_unmultiplied(
                                                                        34u8,
                                                                        34u8,
                                                                        34u8,
                                                                        255u8,
                                                                    ),
                                                                ),
                                                        );
                                                    },
                                                );
                                            __flex
                                                .add_ui(
                                                    egui_flex::item()
                                                        .frame(
                                                            egui::Frame::new()
                                                                .fill(
                                                                    egui::Color32::from_rgba_unmultiplied(
                                                                        255u8,
                                                                        247u8,
                                                                        224u8,
                                                                        255u8,
                                                                    ),
                                                                )
                                                                .stroke(
                                                                    egui::Stroke::new(
                                                                        1f32,
                                                                        egui::Color32::from_rgba_unmultiplied(
                                                                            208u8,
                                                                            192u8,
                                                                            96u8,
                                                                            255u8,
                                                                        ),
                                                                    ),
                                                                )
                                                                .inner_margin(egui::Margin::same(6i8)),
                                                        )
                                                        .grow(1f32),
                                                    |ui| {
                                                        let _egui_rsx_class = "grow";
                                                        ui.label(
                                                            egui::RichText::new("grows to fill")
                                                                .color(
                                                                    egui::Color32::from_rgba_unmultiplied(
                                                                        34u8,
                                                                        34u8,
                                                                        34u8,
                                                                        255u8,
                                                                    ),
                                                                ),
                                                        );
                                                    },
                                                );
                                        },
                                    );
                            },
                        );
                },
            );
        let __r = __ir.response.rect;
    }
}

fn view_xp_2(ui: &mut egui::Ui) {
    {
        let __ir = egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(236u8, 233u8, 216u8, 255u8))
            .inner_margin(egui::Margin::same(3i8))
            .show(
                ui,
                |ui| {
                    let _egui_rsx_class = "window";
                    {
                        let __bg = ui.painter().add(egui::Shape::Noop);
                        let __ir = egui::Frame::new()
                            .inner_margin(egui::Margin::same(4i8))
                            .show(
                                ui,
                                |ui| {
                                    let _egui_rsx_class = "title-bar";
                                    ui.label(
                                        egui::RichText::new("SVG glyph demo")
                                            .color(
                                                egui::Color32::from_rgba_unmultiplied(
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                ),
                                            )
                                            .size(13f32),
                                    );
                                },
                            );
                        let __r = __ir.response.rect;
                        let mut __mesh = egui::Mesh::default();
                        {
                            let __y0 = __r.top() + 0f32 * __r.height();
                            let __y1 = __r.top() + 0.08f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        9u8,
                                        151u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        9u8,
                                        151u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.08f32 * __r.height();
                            let __y1 = __r.top() + 0.4f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.4f32 * __r.height();
                            let __y1 = __r.top() + 0.88f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.88f32 * __r.height();
                            let __y1 = __r.top() + 0.95f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.95f32 * __r.height();
                            let __y1 = __r.top() + 0.96f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.96f32 * __r.height();
                            let __y1 = __r.top() + 1f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        ui.painter().set(__bg, __mesh);
                    }
                    egui::Frame::new()
                        .inner_margin(egui::Margin::same(8i8))
                        .show(
                            ui,
                            |ui| {
                                let _egui_rsx_class = "window-body";
                                {
                                    let __img_slot = ui.painter().add(egui::Shape::Noop);
                                    let __ir = egui::Frame::new()
                                        .show(
                                            ui,
                                            |ui| {
                                                ui.set_min_size(egui::vec2(28f32, 28f32));
                                                let _egui_rsx_class = "check";
                                            },
                                        );
                                    let __r = __ir.response.rect;
                                    static __egui_rsx_tex_0: std::sync::OnceLock<
                                        egui::TextureHandle,
                                    > = std::sync::OnceLock::new();
                                    let __handle = __egui_rsx_tex_0
                                        .get_or_init(|| {
                                            const __egui_rsx_tex_bytes_0: &[u8] = &[
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                0u8,
                                            ];
                                            ui.ctx()
                                                .load_texture(
                                                    "egui_rsx_svg_0",
                                                    egui::ColorImage::from_rgba_unmultiplied(
                                                        [28usize, 28usize],
                                                        __egui_rsx_tex_bytes_0,
                                                    ),
                                                    egui::TextureOptions::LINEAR,
                                                )
                                        });
                                    let mut __mesh = egui::Mesh::with_texture(__handle.id());
                                    __mesh
                                        .add_rect_with_uv(
                                            __r,
                                            egui::Rect::from_min_max(
                                                egui::pos2(0.0, 0.0),
                                                egui::pos2(1.0, 1.0),
                                            ),
                                            egui::Color32::WHITE,
                                        );
                                    ui.painter()
                                        .set(
                                            __img_slot,
                                            egui::Shape::Mesh(std::sync::Arc::new(__mesh)),
                                        );
                                }
                                ui.label(
                                    egui::RichText::new("Enable XP look")
                                        .color(
                                            egui::Color32::from_rgba_unmultiplied(
                                                34u8,
                                                34u8,
                                                34u8,
                                                255u8,
                                            ),
                                        )
                                        .size(12f32),
                                );
                            },
                        );
                },
            );
        let __r = __ir.response.rect;
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.left() + 2f32, __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.right(), __r.top() + 2f32),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.right() + -2f32, __r.top()),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.bottom() + -2f32),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.left() + 1f32, __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(223u8, 223u8, 223u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.right(), __r.top() + 1f32),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(223u8, 223u8, 223u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.right() + -1f32, __r.top()),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(10u8, 10u8, 10u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.bottom() + -1f32),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(10u8, 10u8, 10u8, 255u8),
            );
    }
}

fn view_xp_3(ui: &mut egui::Ui) {
    {
        let __ir = egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(236u8, 233u8, 216u8, 255u8))
            .inner_margin(egui::Margin::same(3i8))
            .show(
                ui,
                |ui| {
                    let _egui_rsx_class = "window";
                    {
                        let __bg = ui.painter().add(egui::Shape::Noop);
                        let __ir = egui::Frame::new()
                            .inner_margin(egui::Margin::same(4i8))
                            .show(
                                ui,
                                |ui| {
                                    let _egui_rsx_class = "title-bar";
                                    ui.label(
                                        egui::RichText::new("Pseudo-element demo")
                                            .color(
                                                egui::Color32::from_rgba_unmultiplied(
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                ),
                                            )
                                            .size(13f32),
                                    );
                                },
                            );
                        let __r = __ir.response.rect;
                        let mut __mesh = egui::Mesh::default();
                        {
                            let __y0 = __r.top() + 0f32 * __r.height();
                            let __y1 = __r.top() + 0.08f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        9u8,
                                        151u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        9u8,
                                        151u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.08f32 * __r.height();
                            let __y1 = __r.top() + 0.4f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.4f32 * __r.height();
                            let __y1 = __r.top() + 0.88f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.88f32 * __r.height();
                            let __y1 = __r.top() + 0.95f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.95f32 * __r.height();
                            let __y1 = __r.top() + 0.96f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.96f32 * __r.height();
                            let __y1 = __r.top() + 1f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        ui.painter().set(__bg, __mesh);
                    }
                    egui::Frame::new()
                        .inner_margin(egui::Margin::same(8i8))
                        .show(
                            ui,
                            |ui| {
                                let _egui_rsx_class = "window-body";
                                {
                                    let __ir = egui::Frame::new()
                                        .show(
                                            ui,
                                            |ui| {
                                                let _egui_rsx_class = "checkbox";
                                                {
                                                    let __ir = egui::Frame::new()
                                                        .fill(
                                                            egui::Color32::from_rgba_unmultiplied(
                                                                255u8,
                                                                255u8,
                                                                255u8,
                                                                255u8,
                                                            ),
                                                        )
                                                        .show(
                                                            ui,
                                                            |ui| {
                                                                ui.set_min_size(egui::vec2(13f32, 13f32));
                                                            },
                                                        );
                                                    let __r = __ir.response.rect;
                                                    ui.painter()
                                                        .rect_filled(
                                                            egui::Rect::from_min_max(
                                                                egui::pos2(__r.left(), __r.top()),
                                                                egui::pos2(__r.left() + 2f32, __r.bottom()),
                                                            ),
                                                            egui::CornerRadius::ZERO,
                                                            egui::Color32::from_rgba_unmultiplied(
                                                                10u8,
                                                                10u8,
                                                                10u8,
                                                                255u8,
                                                            ),
                                                        );
                                                    ui.painter()
                                                        .rect_filled(
                                                            egui::Rect::from_min_max(
                                                                egui::pos2(__r.left(), __r.top()),
                                                                egui::pos2(__r.right(), __r.top() + 2f32),
                                                            ),
                                                            egui::CornerRadius::ZERO,
                                                            egui::Color32::from_rgba_unmultiplied(
                                                                10u8,
                                                                10u8,
                                                                10u8,
                                                                255u8,
                                                            ),
                                                        );
                                                    ui.painter()
                                                        .rect_filled(
                                                            egui::Rect::from_min_max(
                                                                egui::pos2(__r.right() + -2f32, __r.top()),
                                                                egui::pos2(__r.right(), __r.bottom()),
                                                            ),
                                                            egui::CornerRadius::ZERO,
                                                            egui::Color32::from_rgba_unmultiplied(
                                                                223u8,
                                                                223u8,
                                                                223u8,
                                                                255u8,
                                                            ),
                                                        );
                                                    ui.painter()
                                                        .rect_filled(
                                                            egui::Rect::from_min_max(
                                                                egui::pos2(__r.left(), __r.bottom() + -2f32),
                                                                egui::pos2(__r.right(), __r.bottom()),
                                                            ),
                                                            egui::CornerRadius::ZERO,
                                                            egui::Color32::from_rgba_unmultiplied(
                                                                223u8,
                                                                223u8,
                                                                223u8,
                                                                255u8,
                                                            ),
                                                        );
                                                    ui.painter()
                                                        .rect_filled(
                                                            egui::Rect::from_min_max(
                                                                egui::pos2(__r.left(), __r.top()),
                                                                egui::pos2(__r.left() + 1f32, __r.bottom()),
                                                            ),
                                                            egui::CornerRadius::ZERO,
                                                            egui::Color32::from_rgba_unmultiplied(
                                                                128u8,
                                                                128u8,
                                                                128u8,
                                                                255u8,
                                                            ),
                                                        );
                                                    ui.painter()
                                                        .rect_filled(
                                                            egui::Rect::from_min_max(
                                                                egui::pos2(__r.left(), __r.top()),
                                                                egui::pos2(__r.right(), __r.top() + 1f32),
                                                            ),
                                                            egui::CornerRadius::ZERO,
                                                            egui::Color32::from_rgba_unmultiplied(
                                                                128u8,
                                                                128u8,
                                                                128u8,
                                                                255u8,
                                                            ),
                                                        );
                                                    ui.painter()
                                                        .rect_filled(
                                                            egui::Rect::from_min_max(
                                                                egui::pos2(__r.right() + -1f32, __r.top()),
                                                                egui::pos2(__r.right(), __r.bottom()),
                                                            ),
                                                            egui::CornerRadius::ZERO,
                                                            egui::Color32::from_rgba_unmultiplied(
                                                                255u8,
                                                                255u8,
                                                                255u8,
                                                                255u8,
                                                            ),
                                                        );
                                                    ui.painter()
                                                        .rect_filled(
                                                            egui::Rect::from_min_max(
                                                                egui::pos2(__r.left(), __r.bottom() + -1f32),
                                                                egui::pos2(__r.right(), __r.bottom()),
                                                            ),
                                                            egui::CornerRadius::ZERO,
                                                            egui::Color32::from_rgba_unmultiplied(
                                                                255u8,
                                                                255u8,
                                                                255u8,
                                                                255u8,
                                                            ),
                                                        );
                                                }
                                                ui.label(
                                                    egui::RichText::new("Enable XP look")
                                                        .color(
                                                            egui::Color32::from_rgba_unmultiplied(
                                                                34u8,
                                                                34u8,
                                                                34u8,
                                                                255u8,
                                                            ),
                                                        )
                                                        .size(12f32),
                                                );
                                                {
                                                    let __img_slot = ui.painter().add(egui::Shape::Noop);
                                                    let __ir = egui::Frame::new()
                                                        .show(
                                                            ui,
                                                            |ui| {
                                                                ui.set_min_size(egui::vec2(14f32, 14f32));
                                                            },
                                                        );
                                                    let __r = __ir.response.rect;
                                                    static __egui_rsx_tex_1: std::sync::OnceLock<
                                                        egui::TextureHandle,
                                                    > = std::sync::OnceLock::new();
                                                    let __handle = __egui_rsx_tex_1
                                                        .get_or_init(|| {
                                                            const __egui_rsx_tex_bytes_1: &[u8] = &[
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                                0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8,
                                                                0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8, 255u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                                                                0u8, 0u8, 0u8, 0u8, 0u8,
                                                            ];
                                                            ui.ctx()
                                                                .load_texture(
                                                                    "egui_rsx_svg_1",
                                                                    egui::ColorImage::from_rgba_unmultiplied(
                                                                        [14usize, 14usize],
                                                                        __egui_rsx_tex_bytes_1,
                                                                    ),
                                                                    egui::TextureOptions::LINEAR,
                                                                )
                                                        });
                                                    let mut __mesh = egui::Mesh::with_texture(__handle.id());
                                                    __mesh
                                                        .add_rect_with_uv(
                                                            __r,
                                                            egui::Rect::from_min_max(
                                                                egui::pos2(0.0, 0.0),
                                                                egui::pos2(1.0, 1.0),
                                                            ),
                                                            egui::Color32::WHITE,
                                                        );
                                                    ui.painter()
                                                        .set(
                                                            __img_slot,
                                                            egui::Shape::Mesh(std::sync::Arc::new(__mesh)),
                                                        );
                                                }
                                            },
                                        );
                                    let __r = __ir.response.rect;
                                }
                            },
                        );
                },
            );
        let __r = __ir.response.rect;
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.left() + 2f32, __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.right(), __r.top() + 2f32),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.right() + -2f32, __r.top()),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.bottom() + -2f32),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.left() + 1f32, __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(223u8, 223u8, 223u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.right(), __r.top() + 1f32),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(223u8, 223u8, 223u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.right() + -1f32, __r.top()),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(10u8, 10u8, 10u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.bottom() + -1f32),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(10u8, 10u8, 10u8, 255u8),
            );
    }
}

fn view_xp_4(ui: &mut egui::Ui) {
    {
        let __ir = egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(236u8, 233u8, 216u8, 255u8))
            .inner_margin(egui::Margin::same(3i8))
            .show(
                ui,
                |ui| {
                    let _egui_rsx_class = "window";
                    {
                        let __bg = ui.painter().add(egui::Shape::Noop);
                        let __ir = egui::Frame::new()
                            .inner_margin(egui::Margin::same(4i8))
                            .show(
                                ui,
                                |ui| {
                                    let _egui_rsx_class = "title-bar";
                                    ui.label(
                                        egui::RichText::new(::std::format!("{0:}", props.title))
                                            .color(
                                                egui::Color32::from_rgba_unmultiplied(
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                    255u8,
                                                ),
                                            )
                                            .size(13f32),
                                    );
                                },
                            );
                        let __r = __ir.response.rect;
                        let mut __mesh = egui::Mesh::default();
                        {
                            let __y0 = __r.top() + 0f32 * __r.height();
                            let __y1 = __r.top() + 0.08f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        9u8,
                                        151u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        9u8,
                                        151u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.08f32 * __r.height();
                            let __y1 = __r.top() + 0.4f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        83u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.4f32 * __r.height();
                            let __y1 = __r.top() + 0.88f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        80u8,
                                        238u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.88f32 * __r.height();
                            let __y1 = __r.top() + 0.95f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        102u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.95f32 * __r.height();
                            let __y1 = __r.top() + 0.96f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        91u8,
                                        255u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        {
                            let __y0 = __r.top() + 0.96f32 * __r.height();
                            let __y1 = __r.top() + 1f32 * __r.height();
                            let __b = __mesh.vertices.len() as u32;
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y0),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.right(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh
                                .colored_vertex(
                                    egui::pos2(__r.left(), __y1),
                                    egui::Color32::from_rgba_unmultiplied(
                                        0u8,
                                        61u8,
                                        215u8,
                                        255u8,
                                    ),
                                );
                            __mesh.add_triangle(__b, __b + 1, __b + 2);
                            __mesh.add_triangle(__b, __b + 2, __b + 3);
                        }
                        ui.painter().set(__bg, __mesh);
                    }
                    egui::Frame::new()
                        .inner_margin(egui::Margin::same(8i8))
                        .show(
                            ui,
                            |ui| {
                                let _egui_rsx_class = "window-body";
                                { children(ui) };
                            },
                        );
                },
            );
        let __r = __ir.response.rect;
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.left() + 2f32, __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.right(), __r.top() + 2f32),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.right() + -2f32, __r.top()),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.bottom() + -2f32),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.left() + 1f32, __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(223u8, 223u8, 223u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.right(), __r.top() + 1f32),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(223u8, 223u8, 223u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.right() + -1f32, __r.top()),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(10u8, 10u8, 10u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.bottom() + -1f32),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(10u8, 10u8, 10u8, 255u8),
            );
    }
}

fn view_xp_5(ui: &mut egui::Ui) {
    {
        let __prev_visuals = ui.visuals().clone();
        ui.visuals_mut().widgets.inactive.weak_bg_fill = egui::Color32::from_rgba_unmultiplied(
            223u8,
            223u8,
            223u8,
            255u8,
        );
        ui.visuals_mut().widgets.inactive.bg_fill = egui::Color32::from_rgba_unmultiplied(
            223u8,
            223u8,
            223u8,
            255u8,
        );
        ui.visuals_mut().widgets.hovered.weak_bg_fill = egui::Color32::from_rgba_unmultiplied(
            232u8,
            232u8,
            224u8,
            255u8,
        );
        ui.visuals_mut().widgets.hovered.bg_fill = egui::Color32::from_rgba_unmultiplied(
            232u8,
            232u8,
            224u8,
            255u8,
        );
        ui.visuals_mut().widgets.active.weak_bg_fill = egui::Color32::from_rgba_unmultiplied(
            214u8,
            210u8,
            202u8,
            255u8,
        );
        ui.visuals_mut().widgets.active.bg_fill = egui::Color32::from_rgba_unmultiplied(
            214u8,
            210u8,
            202u8,
            255u8,
        );
        ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::NONE;
        ui.visuals_mut().widgets.inactive.corner_radius = egui::CornerRadius::ZERO;
        ui.visuals_mut().widgets.inactive.expansion = 0.0;
        ui.visuals_mut().widgets.hovered.bg_stroke = egui::Stroke::NONE;
        ui.visuals_mut().widgets.hovered.corner_radius = egui::CornerRadius::ZERO;
        ui.visuals_mut().widgets.hovered.expansion = 0.0;
        ui.visuals_mut().widgets.active.bg_stroke = egui::Stroke::NONE;
        ui.visuals_mut().widgets.active.corner_radius = egui::CornerRadius::ZERO;
        ui.visuals_mut().widgets.active.expansion = 0.0;
        let __resp = ui
            .button(
                egui::RichText::new(::std::format!("{0:}", props.label))
                    .color(
                        egui::Color32::from_rgba_unmultiplied(34u8, 34u8, 34u8, 255u8),
                    ),
            );
        let __r = __resp.rect;
        if __resp.is_pointer_button_down_on() {
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.top()),
                        egui::pos2(__r.left() + 2f32, __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.top()),
                        egui::pos2(__r.right(), __r.top() + 2f32),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.right() + -2f32, __r.top()),
                        egui::pos2(__r.right(), __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(223u8, 223u8, 223u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.bottom() + -2f32),
                        egui::pos2(__r.right(), __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(223u8, 223u8, 223u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.top()),
                        egui::pos2(__r.left() + 1f32, __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(10u8, 10u8, 10u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.top()),
                        egui::pos2(__r.right(), __r.top() + 1f32),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(10u8, 10u8, 10u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.right() + -1f32, __r.top()),
                        egui::pos2(__r.right(), __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.bottom() + -1f32),
                        egui::pos2(__r.right(), __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
                );
        } else if __resp.hovered() {
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.top()),
                        egui::pos2(__r.left() + 2f32, __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(223u8, 223u8, 223u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.top()),
                        egui::pos2(__r.right(), __r.top() + 2f32),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(223u8, 223u8, 223u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.right() + -2f32, __r.top()),
                        egui::pos2(__r.right(), __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.bottom() + -2f32),
                        egui::pos2(__r.right(), __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.top()),
                        egui::pos2(__r.left() + 1f32, __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.top()),
                        egui::pos2(__r.right(), __r.top() + 1f32),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.right() + -1f32, __r.top()),
                        egui::pos2(__r.right(), __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(10u8, 10u8, 10u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.bottom() + -1f32),
                        egui::pos2(__r.right(), __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(10u8, 10u8, 10u8, 255u8),
                );
        } else {
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.top()),
                        egui::pos2(__r.left() + 2f32, __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(223u8, 223u8, 223u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.top()),
                        egui::pos2(__r.right(), __r.top() + 2f32),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(223u8, 223u8, 223u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.right() + -2f32, __r.top()),
                        egui::pos2(__r.right(), __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.bottom() + -2f32),
                        egui::pos2(__r.right(), __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.top()),
                        egui::pos2(__r.left() + 1f32, __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.top()),
                        egui::pos2(__r.right(), __r.top() + 1f32),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.right() + -1f32, __r.top()),
                        egui::pos2(__r.right(), __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(10u8, 10u8, 10u8, 255u8),
                );
            ui.painter()
                .rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(__r.left(), __r.bottom() + -1f32),
                        egui::pos2(__r.right(), __r.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(10u8, 10u8, 10u8, 255u8),
                );
        }
        let _ = __resp;
        *ui.visuals_mut() = __prev_visuals;
    }
}

fn view_xp_6(ui: &mut egui::Ui) {
    {
        let __ir = egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(236u8, 233u8, 216u8, 255u8))
            .inner_margin(egui::Margin::same(8i8))
            .show(
                ui,
                |ui| {
                    let _egui_rsx_class = "groupbox";
                    ui.label(
                        egui::RichText::new(::std::format!("{0:}", props.legend))
                            .color(
                                egui::Color32::from_rgba_unmultiplied(
                                    0u8,
                                    60u8,
                                    116u8,
                                    255u8,
                                ),
                            )
                            .size(12f32),
                    );
                    { children(ui) };
                },
            );
        let __r = __ir.response.rect;
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.left() + 1f32, __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.top()),
                    egui::pos2(__r.right(), __r.top() + 1f32),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(128u8, 128u8, 128u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.right() + -1f32, __r.top()),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
            );
        ui.painter()
            .rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(__r.left(), __r.bottom() + -1f32),
                    egui::pos2(__r.right(), __r.bottom()),
                ),
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(255u8, 255u8, 255u8, 255u8),
            );
    }
}

fn view_xp_7(ui: &mut egui::Ui) {
    xp_window(
        ui,
        XpWindowProps {
            title: "Component scene",
            ..::core::default::Default::default()
        },
        |ui: &mut egui::Ui| {
            xp_group_box(
                ui,
                XpGroupBoxProps {
                    legend: "Buttons",
                    ..::core::default::Default::default()
                },
                |ui: &mut egui::Ui| {
                    xp_button(
                        ui,
                        XpButtonProps {
                            label: "OK",
                            ..::core::default::Default::default()
                        },
                        |ui: &mut egui::Ui| {},
                    );
                    xp_button(
                        ui,
                        XpButtonProps {
                            label: "Cancel",
                            ..::core::default::Default::default()
                        },
                        |ui: &mut egui::Ui| {},
                    );
                },
            );
        },
    );
}
