//! Items page. Lists the spawnable roster from `core`'s `MENU_ITEMS` and offers a direct spawn plus
//! a two-player confirm-dialog spawn. Will grow its own submodules (drop tables, per-item config).

use super::router::{Intent, MenuCtx};
use super::Screen;
use crate::sim::MENU_ITEMS;
use crate::ui::themes::Theme;
use egui_rsx_macro::egui_rsx;

pub struct Items;

impl Screen for Items {
    fn view<T: Theme>(&self, ui: &mut egui::Ui, _theme: &T, cx: &MenuCtx, out: &mut Vec<Intent>) {
        let on_stage = cx.state.items.iter().filter(|i| i.active()).count();
        egui_rsx! {
            stylesheet: "xp.css",
            div { class: "groupbox",
                label { class: "legend", "Spawn items onto the stage. ({on_stage} live)" }
                for card in MENU_ITEMS {
                    div { class: "card",
                        label { "{card.name} -- {card.blurb}" }
                        {
                            // Click handler in a loop body: each iteration would need its own
                            // `&mut Vec<Intent>` capture, which the borrow checker rejects (the
                            // closures outlive the iteration). Imperative check sidesteps this;
                            // the rsx grammar would need a built-in intent-channel primitive
                            // (like Solid's createSignal for actions) to express this cleanly.
                            if ui.button("Spawn").clicked() {
                                out.push(Intent::SpawnItem(card.kind, card.tool, card.stroke));
                            }
                        }
                    }
                }
                button { onclick: move || out.push(Intent::ClearItems), "Clear field" }
            }
        }
    }
}
