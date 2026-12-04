//! Interfejs: strona główna, odtwarzacz lekcji, paleta poleceń.

pub mod ck_ui;
pub mod ckview;
pub mod ap_ui;
pub mod card;
pub mod cockpit;
pub mod cy_ui;
pub mod dr_ui;
pub mod elec_ui;
pub mod engine_ui;
pub mod flow;
pub mod gl_ui;
pub mod fus_ui;
pub mod home;
pub mod inset;
pub mod ll_ui;
pub mod palette;
pub mod particles;
pub mod player;
pub mod radar_ui;
pub mod rec_ui;
pub mod refuel;
pub mod theme;
pub mod tl_ui;
pub mod wl_ui;

use eframe::egui;

use crate::app::{App, Screen};

/// Skróty klawiszowe całego programu.
pub fn keys(app: &mut App, ctx: &egui::Context) {
    let typing = ctx.wants_keyboard_input();
    let (k, esc, left, right, home, f11, help) = ctx.input_mut(|i| {
        (
            i.consume_key(egui::Modifiers::COMMAND, egui::Key::K),
            i.key_pressed(egui::Key::Escape),
            !typing && i.key_pressed(egui::Key::ArrowLeft),
            !typing && i.key_pressed(egui::Key::ArrowRight),
            !typing && i.key_pressed(egui::Key::Home),
            i.key_pressed(egui::Key::F11),
            !typing && i.key_pressed(egui::Key::F1),
        )
    });
    if k {
        app.palette = if app.palette.is_some() { None } else { Some(Default::default()) };
    }
    if esc {
        app.back();
    }
    if app.palette.is_some() {
        return;
    }
    if app.screen == Screen::Lesson {
        if left {
            app.step(-1);
        }
        if right {
            app.step(1);
        }
        if home {
            app.go(crate::app::Loc { module: None, tab: 0, ..app.loc });
        }
    }
    if help {
        app.help = !app.help;
    }
    if f11 {
        let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
    }
}

/// Pigułka „nowa wersja” (pasek górny i strona główna): pobierz → zainstaluj.
pub fn update_badge(app: &mut App, ui: &mut egui::Ui) {
    use crate::updater::{self, State};
    let st = app.update.lock().unwrap().clone();
    let (text, enabled) = match &st {
        State::Idle => return,
        State::Available { version, .. } => (format!("{}  Nowa wersja {version} – pobierz", theme::icon::DOWNLOAD_SIMPLE), true),
        State::Downloading { done, total, .. } => {
            let pct = if *total > 0 { *done * 100 / *total } else { 0 };
            ui.ctx().request_repaint();
            (format!("{}  Pobieranie… {pct}%", theme::icon::DOWNLOAD_SIMPLE), false)
        }
        State::Ready { version, .. } => (format!("{}  Zainstaluj wersję {version}", theme::icon::ARROW_CIRCLE_UP), true),
        State::Failed(_) => (format!("{}  Aktualizacja nieudana – strona pobierania", theme::icon::WARNING), true),
    };
    let resp = ui.add_enabled(enabled, theme::primary(&text));
    let resp = if let State::Failed(e) = &st { resp.on_hover_text(e.as_str()) } else { resp };
    if resp.clicked() {
        match st {
            State::Available { .. } => updater::download(app.update.clone()),
            State::Ready { path, .. } => {
                if updater::install(&path) {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            State::Failed(_) => {
                let _ = open::that(updater::PAGE);
            }
            _ => {}
        }
    }
}
