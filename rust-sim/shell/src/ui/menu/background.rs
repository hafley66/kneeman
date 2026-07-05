use super::router::{Dialog, Intent, MenuCtx};
use super::Screen;
use crate::ui::themes::Theme;
use egui_rsx_macro::egui_rsx;

/// Stage background page. The GIF library + import land here (see plans/gif-background-library.md).
pub struct Background;

impl Screen for Background {
    fn view<T: Theme>(&self, ui: &mut egui::Ui, _theme: &T, _cx: &MenuCtx, out: &mut Vec<Intent>) {
        egui_rsx! {
            stylesheet: "xp.css",
            div { class: "groupbox",
                label { class: "legend", "Stage background" }
                label { "GIF library + import land here (see plans/gif-background-library.md)." }
                { ui.add_space(8.0); }
                button { onclick: move || out.push(Intent::OpenDialog(Dialog::GifImport)), "Import GIF…" }
            }
        }
    }
}
