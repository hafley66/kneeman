use super::router::{Dialog, Intent, MenuCtx};
use super::Screen;
use crate::sim::ZoneMode;
use crate::ui::themes::Theme;

/// Match rules. For now: the blast-zone mode plus a reset-feel confirm. Grows into items on/off,
/// spawn interval, knockback, i-frames (mirrors the debug panel's "rules" group).
pub struct Rules;

impl Screen for Rules {
    fn view<T: Theme>(&self, ui: &mut egui::Ui, theme: &T, cx: &MenuCtx, out: &mut Vec<Intent>) {
        ui.label("Match rules.");
        ui.add_space(8.0);

        ui.label("Blast zone:");
        let mode = cx.tune.zone_mode;
        ui.horizontal(|ui| {
            for (m, label) in [
                (ZoneMode::Static, "Static"),
                (ZoneMode::InkExtends, "Ink extends"),
                (ZoneMode::Off, "Off"),
            ] {
                if ui.selectable_label(mode == m, label).clicked() && mode != m {
                    out.push(Intent::SetZoneMode(m));
                }
            }
        });
        ui.add_space(8.0);

        if theme.button(ui, "Reset feel…").clicked() {
            out.push(Intent::OpenDialog(Dialog::ConfirmReset));
        }
    }
}
