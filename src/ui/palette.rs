//! Paleta (Ctrl+K): wyszukiwanie we wszystkich zakładkach wszystkich modeli – tytuły i treść.

use eframe::egui::{self, Color32, FontId, RichText, Sense};

use super::theme::{self, icon};
use crate::app::{App, Loc};

#[derive(Default)]
pub struct Palette {
    pub query: String,
    pub sel: usize,
}

struct Hit {
    loc: Loc,
    title: &'static str,
    path: String,
    score: i32,
}

/// Porównanie bez wielkości liter i polskich znaków („zaloga” znajdzie „załoga”).
fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            c => c,
        })
        .collect()
}

fn search(app: &App, q: &str) -> Vec<Hit> {
    let words: Vec<String> = fold(q).split_whitespace().map(String::from).collect();
    let mut out = Vec::new();
    for (ti, t) in app.topics.iter().enumerate() {
        let places = std::iter::once((None, t.title)).chain(t.modules.iter().enumerate().map(|(i, m)| (Some(i), m.title)));
        for (module, mtitle) in places {
            for (k, tab) in t.tabs(module).iter().enumerate() {
                let title = fold(tab.title);
                let body = fold(&crate::lesson::plain(tab.text));
                let head = fold(mtitle);
                let mut score = 0;
                let mut ok = true;
                for w in &words {
                    if title.contains(w.as_str()) {
                        score += 10;
                    } else if head.contains(w.as_str()) {
                        score += 6;
                    } else if body.contains(w.as_str()) {
                        score += 2;
                    } else {
                        ok = false;
                    }
                }
                if ok {
                    let path = match module {
                        Some(_) => format!("{} › {}", t.title, mtitle),
                        None => t.title.to_string(),
                    };
                    out.push(Hit { loc: Loc { topic: ti, module, tab: k }, title: tab.title, path, score: score - k as i32 / 4 });
                }
            }
        }
    }
    out.sort_by(|a, b| b.score.cmp(&a.score));
    out
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    let Some(mut pal) = app.palette.take() else { return };
    let hits = search(app, &pal.query);
    let mut go = None;
    let mut close = false;
    // przyciemnienie tła; kliknięcie obok zamyka
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::new("paleta-tlo")).fixed_pos(screen.min).order(egui::Order::Foreground).show(ctx, |ui| {
        let r = ui.allocate_rect(screen, Sense::click());
        ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(120));
        if r.clicked() {
            close = true;
        }
    });
    let (down, up, enter) = ctx.input_mut(|i| (i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown), i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp), i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)));
    if down {
        pal.sel = (pal.sel + 1).min(hits.len().saturating_sub(1));
    }
    if up {
        pal.sel = pal.sel.saturating_sub(1);
    }
    if enter {
        go = hits.get(pal.sel).map(|h| h.loc);
    }
    let w = 620.0f32.min(screen.width() - 40.0);
    egui::Area::new(egui::Id::new("paleta")).order(egui::Order::Foreground).fixed_pos(egui::pos2(screen.center().x - w / 2.0, screen.top() + 90.0)).show(ctx, |ui| {
        egui::Frame::new().fill(theme::POPUP_FILL).stroke(egui::Stroke::new(1.0_f32, Color32::from_white_alpha(28))).corner_radius(16).inner_margin(10).shadow(egui::Shadow { offset: [0, 10], blur: 30, spread: 0, color: Color32::from_black_alpha(140) }).show(ui, |ui| {
            ui.set_width(w);
            ui.horizontal(|ui| {
                ui.label(RichText::new(icon::MAGNIFYING_GLASS).size(20.0).color(theme::PAPER_3));
                let edit = ui.add(egui::TextEdit::singleline(&mut pal.query).hint_text("Szukaj: klapy, ciąg, stroboskopy, kompozyt…").frame(false).font(FontId::proportional(18.0)).desired_width(w - 40.0));
                edit.request_focus();
                if edit.changed() {
                    pal.sel = 0;
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                if hits.is_empty() {
                    ui.label(RichText::new("Nic nie znaleziono.").color(theme::PAPER_3));
                }
                for (i, h) in hits.iter().enumerate().take(60) {
                    let r = theme::row(ui, icon::BOOK_OPEN_TEXT, h.title, Some(&h.path), i == pal.sel);
                    if i == pal.sel && (down || up) {
                        r.scroll_to_me(None);
                    }
                    if r.clicked() {
                        go = Some(h.loc);
                    }
                }
            });
        });
    });
    if let Some(loc) = go {
        app.go(loc);
        return;
    }
    if !close {
        app.palette = Some(pal);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn folds_polish() {
        assert_eq!(super::fold("Załoga ŚWIATŁA"), "zaloga swiatla");
    }
}
