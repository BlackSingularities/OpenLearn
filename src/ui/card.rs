//! Ramki z wynikami (liczby, wykresy, paski) w panelu bocznym, pod tytułem zakładki, na całą szerokość.
//!
//! Nakładki modułów liczą się przed panelem bocznym – rysują więc ramkę na osobnej warstwie, w miejscu daleko
//! poza ekranem (`alloc`). Panel boczny w tej samej klatce zabiera te kształty z warstwy, przesuwa je na
//! zarezerwowane miejsce pod tytułem i dodaje do siebie (`show`) – bez opóźnienia o klatkę, przycięte do
//! przewijanej treści panelu.

use std::cell::RefCell;

use eframe::egui::{self, pos2, vec2, Pos2, Rect};

use super::theme;

thread_local! {
    /// Wysokości ramek tej klatki (w kolejności rysowania).
    static CARDS: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
}

/// Odstęp między ramkami.
const GAP: f32 = 10.0;
/// Miejsce rysowania poza ekranem.
const AWAY: Pos2 = pos2(-20000.0, -20000.0);

fn layer() -> egui::LayerId {
    egui::LayerId::new(egui::Order::Background, egui::Id::new("ramki w panelu bocznym"))
}

/// Szerokość ramki: cała szerokość treści panelu bocznego.
pub fn width() -> f32 {
    theme::SIDEBAR_W - 40.0 - 12.0
}

/// Początek klatki: bez ramek.
pub fn begin() {
    CARDS.with(|c| c.borrow_mut().clear());
}

/// Nowa ramka o wysokości `h`: malarz i prostokąt, w którym ją narysować (przeniesie ją panel boczny).
pub fn alloc(ctx: &egui::Context, h: f32) -> (egui::Painter, Rect) {
    let y = CARDS.with(|c| {
        let mut c = c.borrow_mut();
        let y: f32 = c.iter().map(|h| h + GAP).sum();
        c.push(h);
        y
    });
    (egui::Painter::new(ctx.clone(), layer(), Rect::EVERYTHING), Rect::from_min_size(AWAY + vec2(0.0, y), vec2(width(), h)))
}

/// Ramki tej klatki w panelu bocznym (w bieżącym miejscu układu).
pub fn show(ui: &mut egui::Ui) {
    let shapes: Vec<egui::epaint::ClippedShape> = ui.ctx().graphics_mut(|g| {
        let l = g.entry(layer());
        let v = l.all_entries().cloned().collect();
        *l = Default::default();
        v
    });
    let total = CARDS.with(|c| {
        let c = c.borrow();
        c.iter().sum::<f32>() + GAP * c.len().saturating_sub(1) as f32
    });
    if total <= 0.0 {
        return;
    }
    let (r, _) = ui.allocate_exact_size(vec2(width().min(ui.available_width()), total), egui::Sense::hover());
    let d = r.min - AWAY;
    let p = ui.painter();
    for cs in shapes {
        let mut s = cs.shape;
        s.translate(d);
        p.add(s);
    }
    ui.add_space(12.0);
}
