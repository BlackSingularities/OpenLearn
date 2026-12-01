//! Interfejs: strona główna, odtwarzacz lekcji, paleta poleceń.

pub mod home;
pub mod palette;
pub mod player;
pub mod theme;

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
