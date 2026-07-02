use super::router::{Intent, MenuCtx};
use super::Screen;
use crate::controls::P1_MANUAL;
use crate::ui::themes::Theme;

/// The game manual (display only -- no rebinding). `Nav::default`'s `last_page` lands new players
/// here, so it is the first thing a fresh pause shows: player 1's keyboard + gamepad bindings, read
/// from `controls::P1_MANUAL` (that module owns every raw device read; this screen only renders the
/// static table it exports).
pub struct Controls;

// P2 (couch co-op, keyboard only): WASD move, G jump, Y shorthop, H attack, K shield, L grab, J
// special, S fast-fall. See `controls::mod::p2_key` -- P2 has no named-action table since Godot's
// named actions can't tell two keyboards apart, so it isn't exported as a `ManualRow` list.
const P2: &[(&str, &str)] = &[
    ("WASD", "move"),
    ("G", "jump"),
    ("Y", "shorthop"),
    ("H", "attack"),
    ("K", "shield"),
    ("L", "grab"),
    ("J", "special"),
    ("S", "fast-fall"),
];

impl Screen for Controls {
    fn view<T: Theme>(&self, ui: &mut egui::Ui, _theme: &T, _cx: &MenuCtx, _out: &mut Vec<Intent>) {
        ui.label(egui::RichText::new("Player 1").strong());
        ui.add_space(4.0);
        egui::ScrollArea::vertical()
            .max_height(320.0)
            .show(ui, |ui| {
                egui::Grid::new("p1_manual")
                    .striped(true)
                    .num_columns(3)
                    .spacing([14.0, 6.0])
                    .show(ui, |ui| {
                        for h in ["Action", "Keyboard", "Gamepad"] {
                            ui.label(egui::RichText::new(h).strong().weak());
                        }
                        ui.end_row();

                        for row in P1_MANUAL {
                            ui.label(row.action);
                            ui.label(row.keyboard);
                            ui.label(row.gamepad);
                            ui.end_row();
                        }
                    });
            });

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(6.0);
        ui.label(egui::RichText::new("Player 2 (keyboard, couch co-op)").strong());
        ui.add_space(4.0);
        for (key, action) in P2 {
            ui.label(format!("{key}  -  {action}"));
        }
    }
}
