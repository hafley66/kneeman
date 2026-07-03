//! Characters page: per-slot roster cycle (writes the charsel cell) + an Edit route per fighter.
//! Will grow its own submodules (skins, attribute editors) -- hence the folder.

use super::router::{Intent, MenuCtx, Route};
use super::Screen;
use crate::identity::Identity;
use crate::roster::roster_names;
use crate::ui::themes::Theme;

pub struct Charss;

impl Screen for Charss {
    fn view<T: Theme>(&self, ui: &mut egui::Ui, theme: &T, cx: &MenuCtx, out: &mut Vec<Intent>) {
        let names = roster_names();
        let n = names.len().max(1) as i64;
        ui.label("Pick each fighter.");
        ui.add_space(6.0);
        // Grid gives buttons in each row defined column rects so egui's geometric directional
        // focus (arrow keys) can navigate L/R across ◀ ▶ Edit within a row and U/D between rows.
        egui::Grid::new("charss_slots")
            .num_columns(5)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                for slot in 0..2usize {
                    let cur = cx.charsel[slot].rem_euclid(n);
                    let name = names.get(cur as usize).map(String::as_str).unwrap_or("?");
                    ui.label(format!("P{}", slot + 1));
                    if theme.button(ui, "◀").clicked() {
                        out.push(Intent::SetChar {
                            slot,
                            idx: (cur - 1).rem_euclid(n),
                        });
                    }
                    ui.label(egui::RichText::new(name).strong());
                    if theme.button(ui, "▶").clicked() {
                        out.push(Intent::SetChar {
                            slot,
                            idx: (cur + 1).rem_euclid(n),
                        });
                    }
                    if theme.button(ui, "Edit").clicked() {
                        out.push(Intent::Nav(Route::CharEdit { slot: slot as u8 }));
                    }
                    ui.end_row();
                }
            });
    }
}

pub struct CharEdit;

impl Screen for CharEdit {
    fn view<T: Theme>(&self, ui: &mut egui::Ui, theme: &T, cx: &MenuCtx, out: &mut Vec<Intent>) {
        let slot = match cx.route {
            Route::CharEdit { slot } => slot as usize,
            _ => 0,
        };
        ui.label(
            egui::RichText::new(format!("P{}", slot + 1))
                .size(16.0)
                .strong(),
        );
        ui.add_space(6.0);

        // Which charsel entry this page edits: offline hotseat maps slot -> charsel[slot] directly;
        // in a net match charsel[0] is always the local pick (the remote slot's pick rides the
        // handshake and isn't editable here). Hoisted above the identity block so the Clear button
        // and the roster cycle below agree on the same target slot.
        let sel = if cx.net.phase == "offline" {
            (slot < 2).then_some(slot)
        } else {
            (slot == cx.local_handle).then_some(0)
        };

        // Name: local slot only (the remote name arrives via the handshake, other slots are bots).
        // Each keystroke pushes SetName; the identity cell round-trips it back next frame.
        if slot == cx.local_handle {
            ui.horizontal(|ui| {
                ui.label("Name");
                let mut name = cx.identity.name.clone();
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut name)
                        .char_limit(16)
                        .desired_width(160.0),
                );
                if resp.changed() {
                    out.push(Intent::SetName(name));
                }
            });
            ui.add_space(6.0);
            // Color: the nametag + sprite tint. Same debounce-free cell round-trip as the name;
            // the debug panel's identity card edits the same cell (they never fight -- one writer
            // per frame, whichever widget changed).
            ui.horizontal(|ui| {
                ui.label("Color");
                let c = cx.identity.color;
                let mut rgb = [c.r, c.g, c.b];
                if ui.color_edit_button_rgb(&mut rgb).changed() {
                    out.push(Intent::SetColor(rgb));
                }
            });
            ui.add_space(6.0);

            // Clear: reset this local player's presentation + roster pick back to defaults, through
            // the same intents the name/color/fighter editors above already push -- no new effect
            // path, so the router needs no reducer change or test for this button.
            if theme.button(ui, "Clear").clicked() {
                let d = Identity::default();
                out.push(Intent::SetName(d.name));
                out.push(Intent::SetColor([d.color.r, d.color.g, d.color.b]));
                if let Some(slot) = sel {
                    out.push(Intent::SetChar {
                        slot,
                        idx: default_char_idx(slot),
                    });
                }
            }
            ui.add_space(6.0);
        }

        // Character: the same roster cycle as the Charss grid, scoped to this slot.
        if let Some(slot) = sel {
            let names = roster_names();
            let n = names.len().max(1) as i64;
            let cur = cx.charsel[slot].rem_euclid(n);
            let name = names.get(cur as usize).map(String::as_str).unwrap_or("?");
            ui.horizontal(|ui| {
                ui.label("Fighter");
                if theme.button(ui, "◀").clicked() {
                    out.push(Intent::SetChar {
                        slot,
                        idx: (cur - 1).rem_euclid(n),
                    });
                }
                ui.label(egui::RichText::new(name).strong());
                if theme.button(ui, "▶").clicked() {
                    out.push(Intent::SetChar {
                        slot,
                        idx: (cur + 1).rem_euclid(n),
                    });
                }
            });
            ui.add_space(8.0);
        }

        if theme.button(ui, "Back").clicked() {
            out.push(Intent::Back);
        }
    }
}

/// Default roster pick per hotseat slot, restored by the Clear button -- mirrors
/// `identity::load_charsel`'s own fallback (`[0, 1]`) so clearing lands on the same fighters a
/// fresh, never-saved profile would.
fn default_char_idx(slot: usize) -> i64 {
    if slot == 1 {
        1
    } else {
        0
    }
}
