//! Items page. Lists the spawnable roster from `core`'s `MENU_ITEMS` and offers a direct spawn plus
//! a two-player confirm-dialog spawn. Will grow its own submodules (drop tables, per-item config).

use super::router::{Intent, MenuCtx};
use super::Screen;
use crate::sim::MENU_ITEMS;
use crate::ui::themes::Theme;
use egui_rsx_macro::egui_rsx;

pub struct Items;

impl Screen for Items {
    fn view<T: Theme>(&self, ui: &mut egui::Ui, theme: &T, cx: &MenuCtx, out: &mut Vec<Intent>) {
        let on_stage = cx.state.items.iter().filter(|i| i.active()).count();
        egui_rsx! {
            stylesheet: "xp.css",
            div { class: "groupbox",
                label { class: "legend", "Spawn items onto the stage. ({on_stage} live)" }
                for card in MENU_ITEMS {
                    div { class: "card",
                        label { "{card.name} -- {card.blurb}" }
                        {
                            // theme.button (per-widget scope) + click-in-loop: bypasses the
                            // closure-capture limit by staying imperative. The rsx grammar would
                            // need an intent-channel primitive (Solid's createSignal) to express
                            // this as `button { onclick: ... }` cleanly.
                            if theme.button(ui, "Spawn").clicked() {
                                out.push(Intent::SpawnItem(card.kind, card.tool, card.stroke));
                            }
                        }
                    }
                }
                {
                    if theme.button(ui, "Clear field").clicked() {
                        out.push(Intent::ClearItems);
                    }
                }
            }
        }
    }
}
