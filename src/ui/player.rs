//! Odtwarzacz lekcji: scena 3D na całe okno, górny pasek i panel boczny ze szkła (jak w Grani),
//! klikalne podpisy części na modelu, lista scenariuszy i podzespołów, dymek scenariusza.

use eframe::egui::{self, Color32, FontId, RichText, Sense, Stroke};

use super::theme::{self, icon, SIDEBAR_W, TOP_BAR_H};
use crate::app::{App, Loc};
use crate::lesson::{self, Block, Ctl};

pub fn show(app: &mut App, ctx: &egui::Context, frame: &eframe::Frame) {
    let screen = ctx.content_rect();
    let view = egui::Rect::from_min_max(screen.min, egui::pos2(screen.right() - SIDEBAR_W, screen.bottom()));
    egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
        app.draw_scene(ui, frame, view);
        scene_input(app, ui, view);
        overlays(app, ui);
        hint(app, ui);
    });
    top_bar(app, ctx, screen);
    sidebar(app, ctx, screen);
    if app.help {
        help(app, ctx);
    }
}

/// Podpowiedź sterowania kamerą w lewym dolnym rogu sceny – nad paskiem powiadomień, gdy jest pokazany
/// (rysowana po wszystkich powiadomieniach).
fn hint(app: &App, ui: &egui::Ui) {
    let r = app.scene.rect;
    ui.painter().text(
        r.left_bottom() + egui::vec2(16.0, -14.0 - theme::note_height(ui.ctx())),
        egui::Align2::LEFT_BOTTOM,
        format!("{}  obrót · prawy przycisk – przesuwanie · kółko – zbliżenie · ← → poprzedni i następny · F1 pomoc", icon::MOUSE),
        FontId::proportional(12.0),
        Color32::from_white_alpha(130),
    );
}

/// Obracanie, przybliżanie i przesuwanie kamery, wskazywanie i klikanie części.
fn scene_input(app: &mut App, ui: &mut egui::Ui, view: egui::Rect) {
    // zrzuty do dokumentacji: okno nie reaguje na mysz (pojawia się pod kursorem)
    if std::env::var_os("OPENLEARN_SHOT").is_some() {
        return;
    }
    let resp = ui.interact(view, egui::Id::new("scena"), Sense::click_and_drag());
    let (scroll, delta, primary, secondary, middle) = ui.input(|i| (i.smooth_scroll_delta.y, i.pointer.delta(), i.pointer.primary_down(), i.pointer.secondary_down(), i.pointer.middle_down()));
    if resp.dragged() {
        if primary {
            app.scene.cam.orbit(delta.x, delta.y);
        } else if secondary || middle {
            app.scene.cam.pan(delta.x, delta.y, view.height());
        }
    }
    if resp.hovered() && scroll.abs() > 0.0 {
        app.scene.cam.zoom(scroll / 60.0);
    }
    // wskazywanie części tylko tam, gdzie wolno kliknąć (widok całości i podzespół, nie zbliżenie części)
    app.hover = None;
    if app.module_home() && app.element.is_none() && !resp.dragged() {
        if let Some(pos) = resp.hover_pos() {
            // części otwartego podzespołu nie podświetlają się pod kursorem – i tak już tu jesteśmy
            let here = app.loc.module;
            let part = app.pick(pos).filter(|&p| here.is_none() || app.topic().module_of(p) != here);
            app.hover = part;
        }
    }
    if let Some(part) = app.hover {
        let target = app.topic().module_of(part);
        let current = app.loc.module.is_some() && target == app.loc.module;
        let name = part.name();
        let tip = if target.is_some() && !current { format!("{name} – kliknij, żeby zobaczyć z bliska") } else { name.to_string() };
        if !current && target.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.clone().on_hover_text_at_pointer(tip);
        if resp.clicked() && !current {
            if let Some(m) = target {
                app.open_module(m);
            }
        }
    }
}

fn overlays(app: &mut App, ui: &mut egui::Ui) {
    let p = ui.painter().clone();
    // poświata świateł (silniejsza nocą)
    let night = app.night;
    for (pos, rgb, nd) in app.scene.lamps().to_vec() {
        let m = app.scene.nodes[nd as usize];
        if m.determinant().abs() <= 1e-9 {
            continue;
        }
        let pos = m.transform_point3(pos);
        let Some(s) = app.project(pos) else { continue };
        let dist = (app.scene.cam.eye() - pos).length().max(1.0);
        let r = (180.0 / dist).clamp(3.0, 40.0) * (0.5 + night * 1.2);
        for k in 0..5 {
            let f = 1.0 - k as f32 / 5.0;
            let a = (0.06 + 0.12 * night) * (1.0 - f * 0.6);
            p.circle_filled(s, r * f * 2.2, Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], (a * 255.0) as u8));
        }
    }
    if app.module_home() {
        let taken = elements(app, ui, &p);
        // przy zbliżeniu części zostają tylko podpisy tego podzespołu
        if app.element.is_none() {
            links(app, ui, &p, &taken);
        }
    }
    super::lab::draw(app, ui);
    caption(app, &p);
}

/// Podpisy wszystkich części podzespołu; kliknięty przybliża część i pokazuje jej opis w dymku.
fn elements(app: &mut App, ui: &mut egui::Ui, p: &egui::Painter) -> Vec<egui::Rect> {
    let Some(m) = app.loc.module else { return Vec::new() };
    let els = app.topic().modules[m].elements.clone();
    let accent = theme::rgb(app.topic().accent);
    let mut items: Vec<(usize, egui::Pos2, egui::Rect, std::sync::Arc<egui::Galley>)> = Vec::new();
    for (i, e) in els.iter().enumerate() {
        let Some(s) = app.project(e.at) else { continue };
        if !app.scene.rect.contains(s) {
            continue;
        }
        let g = p.layout_no_wrap(e.name.to_string(), FontId::proportional(12.5), theme::PAPER);
        // wybrana część stoi pośrodku widoku: jej podpis z opisem jest wyżej, żeby jej nie zasłaniać
        let up = if app.element == Some(i) { app.scene.rect.height() * 0.2 } else { 0.0 };
        let r = egui::Rect::from_center_size(s - egui::vec2(0.0, up), g.size() + egui::vec2(16.0, 8.0));
        items.push((i, s, r, g));
    }
    spread_labels(&mut items.iter_mut().map(|it| &mut it.2).collect::<Vec<_>>());
    let taken: Vec<egui::Rect> = items.iter().map(|it| it.2).collect();
    let (mut open, mut click) = (None, None);
    for (i, s, r, g) in items {
        if !r.expand(2.0).contains(s) {
            let end = r.center() + (s - r.center()).clamp(-r.size() / 2.0, r.size() / 2.0);
            p.line_segment([s, end], Stroke::new(1.0_f32, accent.gamma_multiply(0.7)));
        }
        p.circle_filled(s, 2.5, accent);
        let resp = ui.interact(r, egui::Id::new(("element", i)), Sense::click());
        let on = app.element == Some(i) || resp.hovered();
        p.rect_filled(r, r.height() / 2.0, if on { accent.gamma_multiply(0.45) } else { Color32::from_rgba_premultiplied(16, 18, 22, 210) });
        p.galley(r.center() - g.size() / 2.0, g, theme::PAPER);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            click = Some((app.element != Some(i)).then_some(i));
        }
        if app.element == Some(i) {
            open = Some((r, i));
        }
    }
    if let Some((r, i)) = open {
        let e = els[i];
        bubble(ui.ctx(), r, e.desc, app.scene.rect);
    }
    if let Some(i) = click {
        app.zoom_element(i);
    }
    taken
}

/// Dymek z opisem przy klikniętym podpisie (zamiast ramki w panelu bocznym): nad podpisem, a gdy brak miejsca –
/// pod nim, w granicach sceny, ze strzałką do podpisu. Rysowany nad wszystkimi podpisami.
fn bubble(ctx: &egui::Context, anchor: egui::Rect, desc: &str, scene: egui::Rect) {
    // bez tytułu (nazwa jest na samym podpisie), tekst wyjustowany, tło lekko przezroczyste
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("dymek-podpisu")));
    let w = 300.0f32;
    let spans = [lesson::Span { text: desc.to_string(), bold: false }];
    let tw = w - 24.0;
    let th = justify_paint(&p, &spans, tw, 13.0, Some(theme::PAPER_2), None);
    let h = th + 20.0;
    let below = anchor.top() - 10.0 - h < scene.top() + TOP_BAR_H + 8.0;
    let x = (anchor.center().x - w / 2.0).clamp(scene.left() + 8.0, (scene.right() - w - 8.0).max(scene.left() + 8.0));
    let y = if below { anchor.bottom() + 10.0 } else { anchor.top() - 10.0 - h };
    let rect = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, h));
    let ax = anchor.center().x.clamp(rect.left() + 14.0, rect.right() - 14.0);
    let tip = if below {
        [egui::pos2(ax - 7.0, rect.top()), egui::pos2(ax + 7.0, rect.top()), egui::pos2(ax, anchor.bottom() + 2.0)]
    } else {
        [egui::pos2(ax - 7.0, rect.bottom()), egui::pos2(ax + 7.0, rect.bottom()), egui::pos2(ax, anchor.top() - 2.0)]
    };
    let fill = Color32::from_rgba_unmultiplied(22, 25, 31, 225);
    // bez obramowania: samo tło i strzałka do podpisu
    p.rect_filled(rect, 10.0, fill);
    p.add(egui::Shape::convex_polygon(tip.to_vec(), fill, Stroke::NONE));
    justify_paint(&p, &spans, tw, 13.0, Some(theme::PAPER_2), Some(rect.min + egui::vec2(12.0, 10.0)));
}

/// Podpisy-odnośniki części samolotu do innych podzespołów (widok całości i podzespół).
fn links(app: &mut App, ui: &mut egui::Ui, p: &egui::Painter, taken: &[egui::Rect]) {
    let mut taken = taken.to_vec();
    // podpisy-odnośniki części (inne moduły)
    let labels = app.topic().labels.clone();
    for (part, at) in labels {
        let target = app.topic().module_of(part);
        // tylko odnośniki do innych, istniejących modułów
        if target.is_none() || target == app.loc.module {
            continue;
        }
        let Some(s) = app.project(at) else { continue };
        if !app.scene.rect.contains(s) {
            continue;
        }
        // na stronie głównej modułu odnośnik do innego modułu wygląda inaczej niż podpis elementu tego modułu:
        // prostokąt z małym zaokrągleniem i przygaszony tekst; każdy odnośnik do modułu ma lupkę
        let away = app.loc.module.is_some();
        let text = format!("{}  {}", icon::MAGNIFYING_GLASS, part.name());
        let g = p.layout_no_wrap(text, FontId::proportional(if away { 12.0 } else { 13.0 }), if away { theme::PAPER_2 } else { theme::PAPER });
        let mut r = egui::Rect::from_center_size(s, g.size() + if away { egui::vec2(14.0, 8.0) } else { egui::vec2(18.0, 10.0) });
        // odnośnik nie zasłania podpisów elementów – zsuwa się niżej
        for _ in 0..6 {
            if !taken.iter().any(|t| t.expand(2.0).intersects(r)) {
                break;
            }
            r = r.translate(egui::vec2(0.0, r.height() + 4.0));
        }
        taken.push(r);
        let resp = ui.interact(r, egui::Id::new(("podpis", part.key())), Sense::click());
        let hot = resp.hovered() || app.hover == Some(part);
        let round = if away { 4.0 } else { r.height() / 2.0 };
        let fill = if hot {
            theme::BRASS_DIM
        } else if away {
            Color32::from_rgba_premultiplied(40, 44, 52, 150)
        } else {
            Color32::from_rgba_premultiplied(16, 18, 22, 200)
        };
        p.rect_filled(r, round, fill);
        p.rect_stroke(r, round, Stroke::new(1.0_f32, if hot { theme::BRASS } else if away { Color32::from_white_alpha(70) } else { Color32::from_white_alpha(30) }), egui::StrokeKind::Inside);
        p.galley(r.center() - g.size() / 2.0, g, if hot { theme::PAPER } else if away { theme::PAPER_2 } else { theme::PAPER });
        if let Some(m) = target {
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                app.open_module(m);
            }
        }
    }
}

/// Dymek scenariusza (na pasku u dołu sceny).
fn caption(app: &App, p: &egui::Painter) {
    let r = app.scene.rect;
    if let Some(c) = app.caption {
        theme::bottom_note(p, r, theme::Note::text(c));
    }
}

fn top_bar(app: &mut App, ctx: &egui::Context, screen: egui::Rect) {
    egui::Area::new(egui::Id::new("gorny-pasek")).fixed_pos(screen.min).order(egui::Order::Middle).show(ctx, |ui| {
        let bar = egui::Rect::from_min_size(screen.min, egui::vec2(screen.width(), TOP_BAR_H));
        // nieprzezroczysty: przez półprzezroczysty pasek prześwitywała krawędź widoku 3D przy panelu bocznym
        ui.painter().rect_filled(bar, 0.0, Color32::from_rgb(20, 23, 29));
        ui.painter().line_segment([bar.left_bottom(), bar.right_bottom()], Stroke::new(1.0_f32, theme::GLASS_EDGE));
        ui.allocate_rect(bar, Sense::hover());
        let inner = bar.shrink2(egui::vec2(12.0, 7.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if theme::icon_button(ui, icon::HOUSE, false, "Strona główna").clicked() {
                app.home();
            }
            ui.add(egui::Image::new(&theme::logo(ctx)).fit_to_exact_size(egui::vec2(24.0, 24.0)));
            ui.label(RichText::new("Open Learn").family(theme::bold()).size(15.0));
            sep(ui);
            let nav = breadcrumb(app, ui);
            if let Some(loc) = nav {
                app.go(loc);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::icon_button(ui, icon::CORNERS_OUT, false, "Pełny ekran (F11)").clicked() {
                    let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
                }
                if theme::icon_button(ui, icon::QUESTION, app.help, "Pomoc (F1)").clicked() {
                    app.help = !app.help;
                }
                // ustawienia widoku wspólne dla całej aplikacji
                if theme::icon_button(ui, icon::ARROW_CLOCKWISE, app.rotate_on, if app.rotate_on { "Wyłącz obracanie widoku" } else { "Włącz obracanie widoku" }).clicked() {
                    app.rotate_on = !app.rotate_on;
                }
                super::update_badge(app, ui);
                if app.replay.is_some() && ui.add(theme::primary(&format!("{}  Jeszcze raz", icon::ARROW_COUNTER_CLOCKWISE))).clicked() {
                    app.do_replay();
                }
                // pole wyszukiwania otwiera paletę
                // szerokość tak, by kreska za polem wypadła dokładnie na lewej krawędzi panelu bocznego
                // (pole kończy się odstęp + pół kreski przed nią)
                let edge = screen.right() - SIDEBAR_W;
                let sw = ui.available_rect_before_wrap().right() - edge - ui.spacing().item_spacing.x - 3.0;
                let (r, resp) = ui.allocate_exact_size(egui::vec2(sw.min(ui.available_width() - 60.0).max(0.0), 36.0), Sense::click());
                // przy wąskim polu (obok przycisku „Jeszcze raz”) – krótszy napis, bez skrótu
                let p = ui.painter().with_clip_rect(r);
                p.rect_filled(r, 10.0, if resp.hovered() { Color32::from_white_alpha(22) } else { Color32::from_white_alpha(12) });
                let wide = r.width() > 250.0;
                let label = if wide { "Szukaj w lekcjach…" } else { "Szukaj…" };
                p.text(r.left_center() + egui::vec2(12.0, 0.0), egui::Align2::LEFT_CENTER, format!("{}   {label}", icon::MAGNIFYING_GLASS), FontId::proportional(14.0), theme::PAPER_3);
                if wide {
                    p.text(r.right_center() - egui::vec2(12.0, 0.0), egui::Align2::RIGHT_CENTER, "Ctrl+K", FontId::proportional(12.0), theme::PAPER_3);
                }
                if resp.clicked() {
                    app.palette = Some(Default::default());
                }
                // kreska między wyszukiwaniem a przyciskiem cząsteczek (na początku prawej grupy)
                ui.add(egui::Separator::default().spacing(6.0));
                if theme::icon_button(ui, icon::WIND, app.particles_on, if app.particles_on { "Wyłącz cząsteczki (przepływy)" } else { "Włącz cząsteczki (przepływy)" }).clicked() {
                    app.particles_on = !app.particles_on;
                }
            });
        });
    });
}

/// Ścieżka: temat › podzespół albo temat › kategoria › scenariusz. Każde ogniwo ma rozwijak z sąsiednimi
/// pozycjami, a na widoku całości ostatnia strzałka prowadzi do podzespołów.
fn breadcrumb(app: &mut App, ui: &mut egui::Ui) -> Option<Loc> {
    let loc = app.loc;
    let k = loc.topic;
    let mut nav = None;
    let mut open_cat = None;
    let topic = app.topic();
    let topics: Vec<(&str, bool)> = app.topics.iter().enumerate().map(|(i, t)| (t.title, i == k)).collect();
    if crumb(ui, topic.title, loc == Loc::whole(k)) {
        nav = Some(Loc::whole(k));
    }
    if let Some(i) = menu(ui, "temat", &topics) {
        nav = Some(Loc::whole(i));
    }
    let mods: Vec<(&str, bool)> = topic.modules.iter().enumerate().map(|(i, m)| (m.title, Some(i) == loc.module)).collect();
    if let Some((c, i)) = loc.scene {
        let cat = &topic.scenarios[c];
        sep(ui);
        if crumb(ui, cat.title, false) {
            open_cat = Some(c);
        }
        let cats: Vec<(&str, bool)> = topic.scenarios.iter().enumerate().map(|(j, x)| (x.title, j == c)).collect();
        if let Some(j) = menu(ui, "kategoria", &cats) {
            nav = Some(Loc::scene(k, (j, 0)));
        }
        sep(ui);
        crumb(ui, cat.items[i].tab.title, true);
        let list: Vec<(&str, bool)> = cat.items.iter().enumerate().map(|(j, x)| (x.tab.title, j == i)).collect();
        if let Some(j) = menu(ui, "scenariusz", &list) {
            nav = Some(Loc::scene(k, (c, j)));
        }
    } else if let Some(m) = loc.module {
        sep(ui);
        if crumb(ui, topic.modules[m].title, true) {
            nav = Some(loc);
        }
        if let Some(i) = menu(ui, "podzespół", &mods) {
            nav = Some(Loc::module(k, i));
        }
    } else if let Some(i) = menu(ui, "dalej", &mods) {
        nav = Some(Loc::module(k, i));
    }
    if let Some(c) = open_cat {
        (app.open_cat, app.reveal) = (Some(c), 3);
    }
    nav
}

/// Strzałka między ogniwami ścieżki (jednakowa wszędzie, z równymi odstępami).
fn sep(ui: &mut egui::Ui) {
    ui.add_space(2.0);
    ui.label(RichText::new(icon::CARET_RIGHT).size(12.0).color(theme::PAPER_3));
    ui.add_space(2.0);
}

/// Ogniwo ścieżki: kliknięcie prowadzi na ten poziom. Wąskie marginesy – rozwijak przylega do tekstu.
fn crumb(ui: &mut egui::Ui, text: &str, strong: bool) -> bool {
    let t = RichText::new(text).size(14.5).color(if strong { theme::PAPER } else { theme::PAPER_2 });
    let pad = std::mem::replace(&mut ui.spacing_mut().button_padding, egui::vec2(4.0, 4.0));
    let c = ui.add(egui::Button::new(if strong { t.family(theme::bold()) } else { t }).fill(Color32::TRANSPARENT).stroke(Stroke::NONE).min_size(egui::vec2(0.0, 32.0))).clicked();
    ui.spacing_mut().button_padding = pad;
    c
}

/// Rozwijak przy ogniwie: lista pozycji (bieżąca wyróżniona). Zwraca numer wybranej pozycji.
fn menu(ui: &mut egui::Ui, id: &str, items: &[(&str, bool)]) -> Option<usize> {
    let glyph = if id == "dalej" { icon::CARET_RIGHT } else { icon::CARET_DOWN };
    // tuż przy tekście ogniwa (bez zwykłego odstępu między elementami paska)
    if id != "dalej" {
        ui.add_space(-ui.spacing().item_spacing.x);
    }
    let pad = std::mem::replace(&mut ui.spacing_mut().button_padding, egui::vec2(2.0, 4.0));
    let resp = ui.push_id(id, |ui| ui.add(egui::Button::new(RichText::new(glyph).size(11.0).color(theme::PAPER_3)).fill(Color32::TRANSPARENT).stroke(Stroke::NONE).min_size(egui::vec2(14.0, 32.0)))).inner;
    ui.spacing_mut().button_padding = pad;
    let resp = resp.on_hover_text(match id {
        "temat" => "Inne tematy",
        "podzespół" => "Inne podzespoły",
        "kategoria" => "Inne grupy scenariuszy",
        "scenariusz" => "Inne scenariusze",
        _ => "Podzespoły",
    });
    let mut out = None;
    egui::Popup::menu(&resp).width(260.0).show(|ui| {
        ui.set_min_width(240.0);
        for (k, (name, on)) in items.iter().enumerate() {
            let t = RichText::new(*name).size(14.0).color(if *on { theme::BRASS } else { theme::PAPER });
            if ui.add(egui::Button::new(if *on { t.family(theme::bold()) } else { t }).fill(Color32::TRANSPARENT).min_size(egui::vec2(0.0, 28.0))).clicked() {
                out = Some(k);
                ui.close();
            }
        }
    });
    out
}

fn sidebar(app: &mut App, ctx: &egui::Context, screen: egui::Rect) {
    let pos = egui::pos2(screen.right() - SIDEBAR_W, screen.top() + TOP_BAR_H);
    let h = screen.height() - TOP_BAR_H;
    egui::Area::new(egui::Id::new("panel")).fixed_pos(pos).order(egui::Order::Middle).show(ctx, |ui| {
        let rect = egui::Rect::from_min_size(pos, egui::vec2(SIDEBAR_W, h));
        ui.painter().rect_filled(rect, 0.0, theme::GLASS_FILL);
        ui.painter().line_segment([rect.left_top(), rect.left_bottom()], Stroke::new(1.0_f32, theme::GLASS_EDGE));
        let inner = rect.shrink2(egui::vec2(20.0, 16.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)), |ui| {
            ui.set_width(inner.width().max(0.0));
            ui.set_height(inner.height().max(0.0));
            // bez nagłówka modułu (ikona, nazwa, opis, „Cały samolot”) – to samo jest w ścieżce w górnym pasku
            let footer_h = 52.0;
            let mut area = egui::ScrollArea::vertical().id_salt("tresc").auto_shrink([false, false]).max_height(ui.available_height() - footer_h);
            // podzespół i widok całości zaczynają się od góry; do scenariusza lista przewija się sama
            if app.reveal > 0 && app.loc.scene.is_none() {
                area = area.vertical_scroll_offset(0.0);
            }
            area.show(ui, |ui| {
                ui.set_width(inner.width() - 12.0);
                body(app, ui);
            });
            app.reveal = app.reveal.saturating_sub(1);
            footer(app, ui);
        });
    });
}

/// Treść panelu: opis podzespołu albo całego modelu, a pod nim dwie rozwijane listy – scenariusze i podzespoły.
fn body(app: &mut App, ui: &mut egui::Ui) {
    if app.loc.scene.is_none() {
        let title = app.tab().title;
        ui.vertical_centered(|ui| ui.label(RichText::new(title).size(24.0).family(theme::bold())));
        ui.add_space(6.0);
        lesson_text(app, ui);
        ui.add_space(12.0);
    }
    ui.label(theme::kicker("Scenariusze"));
    ui.add_space(2.0);
    scenario_list(app, ui);
    ui.add_space(12.0);
    let n = app.topic().modules.len();
    if fold_row(ui, icon::CUBE, "Podzespoły", n, app.open_parts, false).clicked() {
        app.open_parts = !app.open_parts;
    }
    if app.open_parts {
        for i in 0..n {
            let (ic, title) = (app.topic().modules[i].icon, app.topic().modules[i].title);
            if item_row(ui, ic, title, app.loc.module == Some(i)).clicked() {
                app.open_module(i);
            }
        }
    }
}

/// Kaskadowa lista scenariuszy: kategoria rozwija się w miejscu, a wybrany scenariusz pokazuje pod sobą treść.
fn scenario_list(app: &mut App, ui: &mut egui::Ui) {
    let at = app.loc.scene;
    let mut go = None;
    for c in 0..app.topic().scenarios.len() {
        let (ic, title, n) = {
            let k = &app.topic().scenarios[c];
            (k.icon, k.title, k.items.len())
        };
        let open = app.open_cat == Some(c);
        if fold_row(ui, ic, title, n, open, at.is_some_and(|s| s.0 == c)).clicked() {
            app.open_cat = (!open).then_some(c);
        }
        if !open {
            continue;
        }
        let mut last = "";
        for i in 0..n {
            let (sub, name) = {
                let s = &app.topic().scenarios[c].items[i];
                (s.sub, s.tab.title)
            };
            if !sub.is_empty() && sub != last {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add_space(42.0);
                    ui.label(RichText::new(sub).size(12.0).color(theme::PAPER_3));
                });
                last = sub;
            }
            let on = at == Some((c, i));
            let resp = item_row(ui, "", name, on);
            if !on {
                if resp.clicked() {
                    go = Some(Loc::scene(app.loc.topic, (c, i)));
                }
                continue;
            }
            if app.reveal > 0 {
                resp.scroll_to_me(Some(egui::Align::Min));
            }
            ui.add_space(8.0);
            lesson_text(app, ui);
            ui.add_space(10.0);
        }
        ui.add_space(6.0);
    }
    if let Some(l) = go {
        app.go(l);
    }
}

/// Nagłówek rozwijanej grupy: ikona, nazwa, liczba pozycji i strzałka.
fn fold_row(ui: &mut egui::Ui, glyph: &str, text: &str, n: usize, open: bool, here: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), Sense::click());
    theme::focus_ring(ui, &resp, r, 10.0);
    let p = ui.painter();
    p.rect_filled(r, 10.0, Color32::from_white_alpha(if resp.hovered() { 20 } else if open { 13 } else { 6 }));
    let c = if here { theme::BRASS } else { theme::PAPER };
    p.text(r.left_center() + egui::vec2(21.0, 0.0), egui::Align2::CENTER_CENTER, glyph, FontId::proportional(18.0), c);
    p.text(r.left_center() + egui::vec2(42.0, 0.0), egui::Align2::LEFT_CENTER, text, FontId::new(14.5, theme::bold()), c);
    p.text(r.right_center() - egui::vec2(34.0, 0.0), egui::Align2::RIGHT_CENTER, n.to_string(), FontId::proportional(12.5), theme::PAPER_3);
    p.text(r.right_center() - egui::vec2(18.0, 0.0), egui::Align2::CENTER_CENTER, if open { icon::CARET_DOWN } else { icon::CARET_RIGHT }, FontId::proportional(12.0), theme::PAPER_3);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Pozycja rozwiniętej grupy, wcięta pod nagłówkiem; wybrana – na jaśniejszym tle.
fn item_row(ui: &mut egui::Ui, glyph: &str, text: &str, on: bool) -> egui::Response {
    let (full, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), Sense::click());
    let r = egui::Rect::from_min_max(full.min + egui::vec2(30.0, 0.0), full.max);
    theme::focus_ring(ui, &resp, r, 8.0);
    let p = ui.painter();
    if on || resp.hovered() {
        p.rect_filled(r, 8.0, if on { theme::BRASS_DIM } else { Color32::from_white_alpha(14) });
    }
    let c = if on { theme::BRASS } else { theme::PAPER_2 };
    let mut x = 12.0;
    if !glyph.is_empty() {
        p.text(r.left_center() + egui::vec2(18.0, 0.0), egui::Align2::CENTER_CENTER, glyph, FontId::proportional(15.0), c);
        x = 36.0;
    }
    p.text(r.left_center() + egui::vec2(x, 0.0), egui::Align2::LEFT_CENTER, text, if on { FontId::new(14.0, theme::bold()) } else { FontId::proportional(14.0) }, c);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Ramki z wynikami, tekst i kontrolki bieżącego miejsca lekcji.
fn lesson_text(app: &mut App, ui: &mut egui::Ui) {
    let accent = theme::rgb(app.topic().accent);
    let (text, controls) = {
        let t = app.tab();
        (t.text, t.controls.clone())
    };
    // ramki z wynikami i wykresami nakładek modułu – pod tytułem, na całą szerokość
    super::card::show(ui);
    let w = ui.available_width();
    for b in lesson::parse(text) {
        match b {
            Block::Para(sp) => {
                justified(ui, &sp, w, 15.0, None);
                ui.add_space(8.0);
            }
            Block::Bullet(sp) => {
                ui.horizontal_top(|ui| {
                    ui.add_space(4.0);
                    ui.label(RichText::new("•").size(15.0).color(accent));
                    justified(ui, &sp, w - 24.0, 15.0, None);
                });
            }
            Block::Link(id) => {
                if let Some(m) = app.topic().module(&id) {
                    let mt = app.topic().modules[m].title;
                    let mi = app.topic().modules[m].icon;
                    ui.add_space(2.0);
                    let label = format!("{mi}  Zobacz: {}  {}", mt.to_lowercase(), icon::ARROW_RIGHT);
                    if ui.add(theme::primary(&label)).clicked() {
                        app.open_module(m);
                    }
                    ui.add_space(8.0);
                }
            }
        }
    }
    // przyciski startu nie są pokazywane (scenariusze ruszają same)
    let controls: Vec<Ctl> = controls.into_iter().filter(|c| !matches!(c, Ctl::Play { .. } | Ctl::Run { field: lesson::Field::E(lesson::EP::Run), .. })).collect();
    if !controls.is_empty() {
        ui.add_space(6.0);
        ui.label(theme::kicker("Sterowanie"));
        ui.add_space(2.0);
        egui::Frame::new().fill(Color32::from_white_alpha(6)).corner_radius(12).inner_margin(12).show(ui, |ui| {
            ui.set_width(ui.available_width());
            for c in &controls {
                control(app, ui, c);
            }
        });
    }
}

/// Akapit wyjustowany (do obu krawędzi): słowa łamane w wiersze o szerokości `width`, odstępy w każdym wierszu
/// poza ostatnim rozciągnięte tak, by wiersz kończył się równo z prawą krawędzią. Pogrubienia jak w `job`.
pub fn justified(ui: &mut egui::Ui, spans: &[lesson::Span], width: f32, size: f32, color: Option<Color32>) {
    let p = ui.painter().clone();
    let h = justify_paint(&p, spans, width, size, color, None);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, h), egui::Sense::hover());
    justify_paint(&p, spans, width, size, color, Some(rect.min));
}

/// Układa akapit wyjustowany i (gdy podano `at`) rysuje go od tego punktu; zwraca wysokość.
pub fn justify_paint(p: &egui::Painter, spans: &[lesson::Span], width: f32, size: f32, color: Option<Color32>, at: Option<egui::Pos2>) -> f32 {
    let line_h = (size * 23.0 / 15.0).round();
    let font = |bold: bool| if bold { FontId::new(size, theme::bold()) } else { FontId::proportional(size) };
    let col = |bold: bool| color.unwrap_or(if bold { theme::PAPER } else { theme::PAPER_2 });
    // słowa: kawałki tekstu bez spacji (słowo może mieć część pogrubioną i zwykłą, np. „**74 m**,”)
    let mut words: Vec<Vec<(String, bool)>> = Vec::new();
    let mut glue = false;
    for sp in spans {
        let mut first = true;
        for (i, part) in sp.text.split(' ').enumerate() {
            if i > 0 {
                glue = false;
            }
            if !part.is_empty() {
                match words.last_mut() {
                    Some(w) if glue && first => w.push((part.to_string(), sp.bold)),
                    _ => words.push(vec![(part.to_string(), sp.bold)]),
                }
                glue = true;
            }
            first = false;
        }
        glue = !sp.text.ends_with(' ') && glue;
    }
    let galleys: Vec<Vec<std::sync::Arc<egui::Galley>>> = words.iter().map(|w| w.iter().map(|(t, b)| p.layout_no_wrap(t.clone(), font(*b), col(*b))).collect()).collect();
    let wid = |g: &Vec<std::sync::Arc<egui::Galley>>| g.iter().map(|x| x.size().x).sum::<f32>();
    let space = p.layout_no_wrap("a a".into(), font(false), Color32::WHITE).size().x - p.layout_no_wrap("aa".into(), font(false), Color32::WHITE).size().x;
    // wiersze (zachłannie)
    let mut lines: Vec<(usize, usize)> = Vec::new();
    let (mut a, mut lw) = (0usize, 0.0f32);
    for (i, g) in galleys.iter().enumerate() {
        let gw = wid(g);
        if i > a && lw + space + gw > width {
            lines.push((a, i));
            a = i;
            lw = gw;
        } else {
            lw += if i > a { space + gw } else { gw };
        }
    }
    if a < galleys.len() {
        lines.push((a, galleys.len()));
    }
    let height = line_h * lines.len() as f32;
    let Some(origin) = at else { return height };
    let rect = egui::Rect::from_min_size(origin, egui::vec2(width, height));
    for (li, &(a, b)) in lines.iter().enumerate() {
        let sum: f32 = galleys[a..b].iter().map(wid).sum();
        let last = li + 1 == lines.len();
        let gap = if last || b - a < 2 { space } else { (width - sum) / (b - a - 1) as f32 };
        let mut x = rect.left();
        let y = rect.top() + line_h * li as f32;
        for g in &galleys[a..b] {
            for part in g {
                p.galley(egui::pos2(x, y + (line_h - part.size().y) / 2.0), part.clone(), Color32::WHITE);
                x += part.size().x;
            }
            x += gap;
        }
    }
    height
}

/// Akapit z pogrubieniami.
#[allow(dead_code)]
fn job(spans: &[lesson::Span], width: f32, color: Option<Color32>) -> egui::text::LayoutJob {
    let mut j = egui::text::LayoutJob::default();
    j.wrap.max_width = width;
    for s in spans {
        let font = if s.bold { FontId::new(15.0, theme::bold()) } else { FontId::proportional(15.0) };
        let c = color.unwrap_or(if s.bold { theme::PAPER } else { theme::PAPER_2 });
        j.append(&s.text, 0.0, egui::TextFormat { font_id: font, color: c, line_height: Some(23.0), ..Default::default() });
    }
    j
}

fn control(app: &mut App, ui: &mut egui::Ui, c: &Ctl) {
    match c {
        Ctl::Slider { field, label, min, max, unit, scale } => {
            let mut v = field.get(&app.target);
            ui.horizontal(|ui| {
                ui.label(RichText::new(*label).size(13.5).color(theme::PAPER_2));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let shown = v * scale;
                    let dec = if (max - min) * scale <= 2.5 { 2 } else if (max - min) * scale <= 20.0 { 1 } else { 0 };
                    ui.label(RichText::new(format!("{shown:.dec$} {unit}")).size(13.5).family(theme::bold()));
                });
            });
            ui.spacing_mut().slider_width = ui.available_width() - 8.0;
            if ui.add(egui::Slider::new(&mut v, *min..=*max).show_value(false)).changed() {
                app.running = None;
                app.caption = None;
                field.set(&mut app.target, v);
            }
            ui.add_space(6.0);
        }
        Ctl::Steps { field, label, options } => {
            let v = field.get(&app.target);
            ui.label(RichText::new(*label).size(13.5).color(theme::PAPER_2));
            let names: Vec<&str> = options.iter().map(|o| o.0).collect();
            let sel = options.iter().position(|o| (o.1 - v).abs() < 0.01);
            if let Some(i) = theme::segments(ui, &names, sel) {
                app.running = None;
                app.caption = None;
                field.set(&mut app.target, options[i].1);
            }
            ui.add_space(6.0);
        }
        Ctl::Toggle { field, label } => {
            let mut on = field.get(&app.target) > 0.5;
            if theme::switch(ui, &mut on, label).changed() {
                app.running = None;
                app.caption = None;
                field.set(&mut app.target, if on { 1.0 } else { 0.0 });
            }
        }
        Ctl::Choice { field, label, options } => {
            let v = field.get(&app.target);
            ui.label(RichText::new(*label).size(13.5).color(theme::PAPER_2));
            let cur = options.iter().find(|o| (o.1 - v).abs() < 0.01).map(|o| o.0).unwrap_or("–");
            egui::ComboBox::from_id_salt(("lista", *label)).width(ui.available_width() - 8.0).selected_text(cur).show_ui(ui, |ui| {
                for (name, val) in options.iter() {
                    if ui.selectable_label((val - v).abs() < 0.01, *name).clicked() {
                        field.set(&mut app.target, *val);
                    }
                }
            });
            ui.add_space(6.0);
        }
        Ctl::Run { field: lesson::Field::E(lesson::EP::Run), .. } | Ctl::Play { .. } => {}
        Ctl::Run { field, label, label_on } => {
            let on = field.get(&app.target) > 0.5;
            let text = if on { format!("{}  {label_on}", icon::STOP) } else { format!("{}  {label}", icon::PLAY) };
            if ui.add_sized([ui.available_width(), 36.0], theme::primary(&text)).clicked() {
                field.set(&mut app.target, if on { 0.0 } else { 1.0 });
            }
            ui.add_space(4.0);
        }
    }
}

fn footer(app: &mut App, ui: &mut egui::Ui) {
    let name = |l: Option<Loc>| {
        let t = app.topic();
        l.map(|l| match (l.scene.and_then(|s| t.scenario(s)), l.module) {
            (Some(s), _) => s.tab.title,
            (_, Some(m)) => t.modules[m].title,
            _ => "Cały samolot",
        })
    };
    let (prev, next) = (name(app.beside(-1)), name(app.beside(1)));
    ui.add_space(6.0);
    ui.columns(2, |c| {
        if let Some(t) = prev {
            if c[0].add_sized([c[0].available_width(), 40.0], egui::Button::new(RichText::new(format!("{}  {t}", icon::ARROW_LEFT)).size(13.0)).truncate()).clicked() {
                app.step(-1);
            }
        }
        if let Some(t) = next {
            if c[1].add_sized([c[1].available_width(), 40.0], egui::Button::new(RichText::new(format!("{t}  {}", icon::ARROW_RIGHT)).size(13.0).color(theme::ON_ACCENT)).fill(theme::BRASS).truncate()).clicked() {
                app.step(1);
            }
        }
    });
}

fn help(app: &mut App, ctx: &egui::Context) {
    let mut open = true;
    egui::Window::new("Pomoc").open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        ui.set_width(360.0);
        let rows = [
            ("Lewy przycisk + przeciągnij", "obrót kamery"),
            ("Prawy przycisk + przeciągnij", "przesuwanie"),
            ("Kółko myszy", "zbliżenie i oddalenie"),
            ("Kliknięcie części", "podzespół z podpisami"),
            ("Kliknięcie podpisu", "zbliżenie części i jej opis"),
            ("← →", "poprzedni i następny scenariusz albo podzespół"),
            ("Esc", "wstecz"),
            ("Home", "cały model"),
            ("Ctrl+K", "szukaj w lekcjach"),
            ("F11", "pełny ekran"),
        ];
        egui::Grid::new("skroty").num_columns(2).spacing([16.0, 8.0]).show(ui, |ui| {
            for (k, v) in rows {
                ui.label(RichText::new(k).family(theme::bold()).size(13.5));
                ui.label(RichText::new(v).size(13.5).color(theme::PAPER_2));
                ui.end_row();
            }
        });
    });
    if !open {
        app.help = false;
    }
}


/// Rozsuwa nachodzące na siebie prostokąty podpisów (w pionie, z lekkim odsunięciem w poziomie).
fn spread_labels(rs: &mut [&mut egui::Rect]) {
    const GAP: f32 = 3.0;
    for _ in 0..40 {
        let mut moved = false;
        for i in 0..rs.len() {
            for j in (i + 1)..rs.len() {
                let (a, b) = (*rs[i], *rs[j]);
                let a2 = a.expand(GAP / 2.0);
                let b2 = b.expand(GAP / 2.0);
                if !a2.intersects(b2) {
                    continue;
                }
                let ox = a2.max.x.min(b2.max.x) - a2.min.x.max(b2.min.x);
                let oy = a2.max.y.min(b2.max.y) - a2.min.y.max(b2.min.y);
                if ox <= 0.0 || oy <= 0.0 {
                    continue;
                }
                // przesuwamy wzdłuż krótszego nachodzenia, po połowie na każdy
                let d = if oy <= ox {
                    let s = if a.center().y <= b.center().y { -1.0 } else { 1.0 };
                    egui::vec2(0.0, s * (oy / 2.0 + 0.5))
                } else {
                    let s = if a.center().x <= b.center().x { -1.0 } else { 1.0 };
                    egui::vec2(s * (ox / 2.0 + 0.5), 0.0)
                };
                *rs[i] = a.translate(d);
                *rs[j] = b.translate(-d);
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
}
