//! Odtwarzacz lekcji: scena 3D na całe okno, górny pasek i panel boczny ze szkła (jak w Grani),
//! podpisy części i numery zakładek na modelu, dymek scenariusza.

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
        super::inset::paint(app, ui);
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
        format!("{}  obrót · prawy przycisk – przesuwanie · kółko – zbliżenie · ← → zakładki · F1 pomoc", icon::MOUSE),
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
    // wskazywanie części tylko tam, gdzie wolno kliknąć (widok całości i strona główna modułu)
    app.hover = None;
    // scena silnika: każdą część można wskazać i kliknąć (opis w panelu)
    if app.engine_mode().is_some() {
        app.eng.hover = if resp.dragged() { None } else { resp.hover_pos().and_then(|pos| app.pick_engine(pos)) };
        if let Some(part) = app.eng.hover {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            resp.clone().on_hover_text_at_pointer(crate::model::engine::info(part).map(|i| i.0).unwrap_or(""));
            if resp.clicked() {
                app.eng.selected = Some(part);
            }
            return;
        }
        if resp.clicked() {
            app.eng.selected = None;
        }
        // strona główna modułu: reszta samolotu prowadzi do innych modułów
        if !(app.module_home() && app.plane_visible()) {
            return;
        }
    }
    if app.module_home() && !resp.dragged() {
        if let Some(pos) = resp.hover_pos() {
            // części otwartego modułu nie podświetlają się pod kursorem – i tak już tu jesteśmy
            let here = app.loc.module;
            let part = app.pick(pos).filter(|&p| here.is_none() || app.topic().module_of(p) != here);
            app.hover = part;
        }
    }
    if let Some(part) = app.hover {
        let target = app.topic().module_of(part);
        let current = app.loc.module.is_some() && target == app.loc.module;
        let name = part.name();
        let tip = match target {
            Some(_) if current => format!("{name} – ten moduł"),
            Some(m) => format!("{name} – kliknij, żeby otworzyć moduł „{}”", app.topic().modules[m].title),
            None => format!("{name} – moduł w przygotowaniu"),
        };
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
    // ekrany kokpitu liczone przez moduły od nowa w każdej klatce
    *app.sink.borrow_mut() = Default::default();
    // kamera w kokpicie: nakładki modułów (strzałki, podpisy przy samolocie) liczą się dalej – zasilają ekrany
    // kokpitu – ale ich nie widać
    let hidden = app.dir.in_ck;
    let mut ui = ui.new_child(egui::UiBuilder::new());
    if hidden {
        ui.set_clip_rect(egui::Rect::NOTHING);
    }
    let ui = &mut ui;
    if app.engine_mode().is_some() {
        super::engine_ui::draw(app, ui);
        // złota zasada: na stronie głównej modułu odnośniki do innych modułów i numery zakładek
        let eng: Vec<egui::Rect> = ui.ctx().data(|d| d.get_temp(egui::Id::new(super::engine_ui::LABELS_TAKEN))).unwrap_or_default();
        let taken = if app.module_home() && app.plane_visible() { links(app, ui, &p, &eng) } else { eng };
        if app.module_home() {
            numbers(app, ui, &p, &taken);
        }
        caption(app, &p);
        return;
    }
    if app.tab().refuel {
        super::refuel::draw(app, ui);
    }
    if app.tab().flow {
        super::flow::draw(app, ui);
    }
    if app.tab().radar.is_some() {
        super::radar_ui::draw(app, ui);
    }
    match app.tab().story {
        Some(crate::story::Story::Elec(_)) => super::elec_ui::draw(app, ui),
        Some(crate::story::Story::Rec(_)) => super::rec_ui::draw(app, ui),
        Some(crate::story::Story::Fus(_)) => super::fus_ui::draw(app, ui),
        Some(crate::story::Story::Door(_)) => super::dr_ui::draw(app, ui),
        None => {}
    }
    if app.tab().cy == Some(crate::lesson::CyMode::Cycle) {
        super::cy_ui::draw(app, ui);
    }
    if app.tab().ck.is_some() {
        super::ck_ui::draw(app, ui);
    }
    if app.tab().tl.is_some() {
        super::tl_ui::draw(app, ui);
    }
    // poświata świateł (silniejsza nocą)
    let night = app.night;
    for (pos, rgb, nd) in if hidden { Vec::new() } else { app.scene.plane.lamps.clone() } {
        let m = app.scene.nodes[nd as usize];
        if m.determinant().abs() <= 1e-9 {
            continue;
        }
        let tip = pos.z.abs() >= crate::model::a350::W_TIP;
        let axis = if tip && crate::model::a350::wing_lights::aft(pos) { glam::Vec3::X } else {
            glam::Vec3::new(-1.0, -0.12, 0.65 * pos.z.signum()).normalize()
        };
        let m = m * crate::model::a350::flex_mat(pos.z, app.live.plane.flex);
        let pos = m.transform_point3(pos);
        let Some(s) = app.project(pos) else { continue };
        let dist = (app.scene.cam.eye() - pos).length().max(1.0);
        let r = (180.0 / dist).clamp(3.0, 40.0) * (0.5 + night * 1.2);
        if tip {
            let view = (app.scene.cam.eye() - pos).normalize_or_zero();
            let facing = m.transform_vector3(axis).normalize_or_zero().dot(view);
            let flash = nd == crate::model::a350::node::STROBE;
            let gain = (facing * 1.6).clamp(0.0, 1.0) * (0.18 + 0.82 * night);
            if gain > 0.0 {
                wing_glare(&p, s, rgb, r * if flash { 1.65 } else { 1.0 }, gain);
            }
            continue;
        }
        if nd == crate::model::a350::node::LANDING {
            let axis = m.transform_vector3(glam::Vec3::new(-1.0, -0.1, 0.0)).normalize();
            let facing = axis.dot((app.scene.cam.eye() - pos).normalize_or_zero()).max(0.0);
            let gain = facing.powi(8) * (0.32 + night * 0.68) * (0.56 + 0.44 * (6.0 / dist).min(1.0));
            let radius = r.max(9.0 + night * 10.0);
            for k in 1..=28 {
                let t = k as f32 / 28.0;
                let alpha = (gain * 60.0 * (1.0 - t).powi(3)) as u8;
                p.circle_filled(s, radius * 2.4 * t, Color32::from_rgba_unmultiplied(255, 248, 224, alpha));
            }
            for k in 0..12 {
                let a = k as f32 * std::f32::consts::PI / 6.0 + 0.13;
                let ray = egui::vec2(a.cos(), a.sin()) * radius * if k % 2 == 0 { 2.2 } else { 1.4 };
                for i in 0..12 {
                    let t = i as f32 / 12.0;
                    let alpha = (gain * 170.0 * (1.0 - t).powi(2)) as u8;
                    p.line_segment([s + ray * t, s + ray * (t + 1.0 / 12.0)], Stroke::new(1.3_f32, Color32::from_rgba_unmultiplied(255, 248, 230, alpha)));
                }
            }
            continue;
        }
        for k in 0..5 {
            let f = 1.0 - k as f32 / 5.0;
            let a = (0.06 + 0.12 * night) * (1.0 - f * 0.6);
            p.circle_filled(s, r * f * 2.2, Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], (a * 255.0) as u8));
        }
    }
    if app.module_home() {
        let taken = elements(app, ui, &p);
        let taken = links(app, ui, &p, &taken);
        numbers(app, ui, &p, &taken);
    }
    caption(app, &p);
}

/// Podpisy wszystkich elementów modułu (złota zasada: tylko na stronie głównej modułu); kliknięty – opis w panelu.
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
        let mut r = egui::Rect::from_center_size(s, g.size() + egui::vec2(16.0, 8.0));
        if e.at.z.abs() >= crate::model::a350::W_TIP && (app.scene.cam.eye() - e.at).length() < 12.0 {
            let dy = if s.y > app.scene.rect.top() + 130.0 { -100.0 } else { 100.0 };
            r = r.translate(egui::vec2(0.0, dy));
        }
        items.push((i, s, r, g));
    }
    super::engine_ui::spread_labels(&mut items.iter_mut().map(|it| &mut it.2).collect::<Vec<_>>());
    let taken: Vec<egui::Rect> = items.iter().map(|it| it.2).collect();
    let mut open = None;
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
            app.element = if app.element == Some(i) { None } else { Some(i) };
            // naraz tylko jeden dymek: wybór podpisu zamyka dymek części silnika
            app.eng.selected = None;
        }
        if app.element == Some(i) {
            open = Some((r, i));
        }
    }
    if let Some((r, i)) = open {
        let e = els[i];
        bubble(ui.ctx(), r, e.name, e.desc, accent, app.scene.rect);
    }
    taken
}

/// Dymek z opisem przy klikniętym podpisie (zamiast ramki w panelu bocznym): pod podpisem, a gdy brak miejsca –
/// nad nim, w granicach sceny, ze strzałką do podpisu. Rysowany nad wszystkimi podpisami.
pub fn bubble(ctx: &egui::Context, anchor: egui::Rect, _title: &str, desc: &str, col: Color32, scene: egui::Rect) {
    // bez tytułu (nazwa jest na samym podpisie), tekst wyjustowany, tło lekko przezroczyste
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("dymek-podpisu")));
    let w = 300.0f32;
    let spans = [lesson::Span { text: desc.to_string(), bold: false }];
    let tw = w - 24.0;
    let th = justify_paint(&p, &spans, tw, 13.0, Some(theme::PAPER_2), None);
    let h = th + 20.0;
    let below = anchor.bottom() + 10.0 + h < scene.bottom() - 8.0;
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
    let _ = col;
    p.rect_filled(rect, 10.0, fill);
    p.add(egui::Shape::convex_polygon(tip.to_vec(), fill, Stroke::NONE));
    justify_paint(&p, &spans, tw, 13.0, Some(theme::PAPER_2), Some(rect.min + egui::vec2(12.0, 10.0)));
}

/// Podpisy-odnośniki części samolotu do innych modułów (widok całości i strona główna modułu).
fn links(app: &mut App, ui: &mut egui::Ui, p: &egui::Painter, taken: &[egui::Rect]) -> Vec<egui::Rect> {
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
    taken
}

/// Numery zakładek modułu na modelu – każdy przy części, o której jest zakładka (strona główna modułu). Numer
/// ma obok tytuł zakładki: wypełniona tabliczka z numerem w kółku – inna niż ciemne podpisy elementów z lupką.
fn numbers(app: &mut App, ui: &mut egui::Ui, p: &egui::Painter, taken: &[egui::Rect]) {
    let Some(m) = app.loc.module else { return };
    let mut taken = taken.to_vec();
    let spots: Vec<(usize, glam::Vec3, &'static str)> = app.topic().modules[m].tabs.iter().enumerate().filter_map(|(i, t)| Some((i, t.spot?, t.title))).filter(|s| s.0 != 0).collect();
    // zero (strona główna modułu) nie ma znacznika – to zakładka, na której te znaczniki widać
    for (i, at, title) in spots {
        let Some(s) = app.project(at) else { continue };
        if !app.scene.rect.contains(s) {
            continue;
        }
        let g = p.layout_no_wrap(title.to_string(), FontId::new(12.5, theme::bold()), theme::ON_ACCENT);
        const D: f32 = 22.0;
        let size = egui::vec2(4.0 + D + 7.0 + g.size().x + 10.0, D + 6.0);
        // tabliczka zaczyna się kółkiem z numerem w punkcie części; gdy zasłania inny podpis – zsuwa się niżej
        let mut r = egui::Rect::from_min_size(s - egui::vec2(4.0 + D / 2.0, size.y / 2.0), size);
        for _ in 0..8 {
            if !taken.iter().any(|t| t.expand(2.0).intersects(r)) {
                break;
            }
            r = r.translate(egui::vec2(0.0, r.height() + 3.0));
        }
        taken.push(r);
        let resp = ui.interact(r, egui::Id::new(("numer", i)), Sense::click());
        let on = app.loc.tab == i;
        let hot = resp.hovered() || on;
        let c = r.left_center() + egui::vec2(4.0 + D / 2.0, 0.0);
        if c.distance(s) > 3.0 {
            p.line_segment([s, c], Stroke::new(1.0_f32, theme::BRASS.gamma_multiply(0.7)));
            p.circle_filled(s, 2.5, theme::BRASS);
        }
        // tabliczka wypełniona barwą akcentu, numer w ciemnym kółku – podpisy elementów są ciemne z obwódką
        p.rect_filled(r, 5.0, if hot { theme::PAPER } else { theme::BRASS });
        p.circle_filled(c, D / 2.0, Color32::from_rgb(16, 18, 22));
        p.text(c, egui::Align2::CENTER_CENTER, i.to_string(), FontId::new(13.0, theme::bold()), theme::BRASS);
        p.galley(egui::pos2(c.x + D / 2.0 + 7.0, r.center().y - g.size().y / 2.0), g, theme::ON_ACCENT);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            app.go(Loc { tab: i, ..app.loc });
        }
    }
}

/// Dymek scenariusza; w kokpicie – opis czynności załogi (na pasku u dołu sceny).
fn caption(app: &App, p: &egui::Painter) {
    let r = app.scene.rect;
    if let Some(say) = &app.dir.say {
        theme::bottom_note(p, r, theme::Note { title: Some("W KOKPICIE".into()), ..theme::Note::text(say) });
        return;
    }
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
                let p = ui.painter();
                p.rect_filled(r, 10.0, if resp.hovered() { Color32::from_white_alpha(22) } else { Color32::from_white_alpha(12) });
                p.text(r.left_center() + egui::vec2(12.0, 0.0), egui::Align2::LEFT_CENTER, format!("{}   Szukaj w lekcjach…", icon::MAGNIFYING_GLASS), FontId::proportional(14.0), theme::PAPER_3);
                p.text(r.right_center() - egui::vec2(12.0, 0.0), egui::Align2::RIGHT_CENTER, "Ctrl+K", FontId::proportional(12.0), theme::PAPER_3);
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

/// Ścieżka: temat › moduł › zakładka. Zakładka „0” to strona główna poziomu wyżej, więc nie ma własnego
/// ogniwa. Każde ogniwo ma rozwijak z sąsiednimi pozycjami, a ostatnie – strzałkę z tym, co jest poziom niżej.
fn breadcrumb(app: &App, ui: &mut egui::Ui) -> Option<Loc> {
    let loc = app.loc;
    let topic = app.topic();
    let mut nav = None;
    let tabs = topic.tabs(loc.module);
    let has_tab = loc.tab > 0;
    // temat
    let topics: Vec<(&str, bool)> = app.topics.iter().enumerate().map(|(k, t)| (t.title, k == loc.topic)).collect();
    let last = loc.module.is_none() && !has_tab;
    if crumb(ui, topic.title, last) {
        nav = Some(Loc { module: None, tab: 0, ..loc });
    }
    if let Some(k) = menu(ui, "temat", &topics, None) {
        nav = Some(Loc { topic: k, module: None, tab: 0 });
    }
    // moduł
    if let Some(m) = loc.module {
        sep(ui);
        if crumb(ui, topic.modules[m].title, !has_tab) {
            nav = Some(Loc { tab: 0, ..loc });
        }
        let mods: Vec<(&str, bool)> = topic.modules.iter().enumerate().map(|(k, md)| (md.title, k == m)).collect();
        if let Some(k) = menu(ui, "moduł", &mods, None) {
            nav = Some(Loc { module: Some(k), tab: 0, ..loc });
        }
    }
    // zakładki (od 1 – zero to strona główna poziomu)
    let list: Vec<(&str, bool)> = tabs.iter().enumerate().skip(1).map(|(k, t)| (t.title, k == loc.tab)).collect();
    if has_tab {
        sep(ui);
        crumb(ui, tabs[loc.tab].title, true);
        if let Some(k) = menu(ui, "zakładka", &list, None) {
            nav = Some(Loc { tab: k + 1, ..loc });
        }
    } else if !list.is_empty() {
        // poziom niżej: zakładki, a w spacerze dookoła modelu także moduły
        let mods: Vec<(&str, bool)> = if loc.module.is_none() { topic.modules.iter().map(|md| (md.title, false)).collect() } else { vec![] };
        let mut all = list.clone();
        all.extend(mods.iter().copied());
        if let Some(k) = menu(ui, "dalej", &all, Some(list.len())) {
            nav = Some(if k < list.len() { Loc { tab: k + 1, ..loc } } else { Loc { module: Some(k - list.len()), tab: 0, ..loc } });
        }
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

/// Rozwijak przy ogniwie: lista pozycji (bieżąca wyróżniona); `split` – od której pozycji zaczyna się druga
/// grupa (oddzielona kreską i podpisem „Moduły”). Zwraca numer wybranej pozycji.
fn menu(ui: &mut egui::Ui, id: &str, items: &[(&str, bool)], split: Option<usize>) -> Option<usize> {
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
        "moduł" => "Inne moduły",
        "zakładka" => "Inne zakładki",
        _ => "Co dalej",
    });
    let mut out = None;
    egui::Popup::menu(&resp).width(260.0).show(|ui| {
        ui.set_min_width(240.0);
        for (k, (name, on)) in items.iter().enumerate() {
            if Some(k) == split && k < items.len() {
                ui.separator();
                ui.label(RichText::new("Moduły").size(11.5).color(theme::PAPER_3));
            }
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
            egui::ScrollArea::vertical().id_salt(("tresc", app.loc.module, app.loc.tab)).auto_shrink([false, false]).max_height(ui.available_height() - footer_h).show(ui, |ui| {
                ui.set_width(inner.width() - 12.0);
                body(app, ui);
            });
            footer(app, ui);
        });
    });
}

fn body(app: &mut App, ui: &mut egui::Ui) {
    let accent = theme::rgb(app.topic().accent);
    let (title, text, controls) = {
        let t = app.tab();
        (t.title, t.text, t.controls.clone())
    };
    ui.vertical_centered(|ui| ui.label(RichText::new(title).size(24.0).family(theme::bold())));
    ui.add_space(6.0);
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
                    let label = format!("{mi}  Otwórz moduł: {}  {}", mt.to_lowercase(), icon::ARROW_RIGHT);
                    if ui.add(theme::primary(&label)).clicked() {
                        app.open_module(m);
                    }
                    ui.add_space(8.0);
                }
            }
        }
    }
    // przyciski startu nie są pokazywane (scenariusze ruszają same)
    let controls: Vec<Ctl> = controls.into_iter().filter(|c| !matches!(c, Ctl::Play { .. } | Ctl::Run { field: crate::lesson::Field::E(crate::lesson::EP::Run), .. })).collect();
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
    // opis klikniętego podpisu (element modułu albo część silnika) jest w dymku przy podpisie, nie tutaj
    if app.loc.module.is_none() {
        ui.add_space(14.0);
        ui.label(theme::kicker("Podzespoły – kliknij albo wybierz z listy"));
        for i in 0..app.topic().modules.len() {
            let (ic, t, s) = {
                let m = &app.topic().modules[i];
                (m.icon, m.title, m.summary)
            };
            if theme::row(ui, ic, t, Some(s), false).clicked() {
                app.open_module(i);
            }
        }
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
        Ctl::Run { field: crate::lesson::Field::E(crate::lesson::EP::Run), .. } | Ctl::Play { .. } => {}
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
    let tabs = app.topic().tabs(app.loc.module);
    let n = tabs.len();
    let i = app.loc.tab;
    let prev = (i > 0).then(|| tabs[i - 1].title);
    let next = (i + 1 < n).then(|| tabs[i + 1].title);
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
            ("Kliknięcie części", "moduł podzespołu (widok całości i zakładka 0)"),
            ("← →", "poprzednia i następna zakładka"),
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


// Poświata addytywna z łagodnym zanikiem i smużką obiektywu.
fn wing_glare(p: &egui::Painter, s: egui::Pos2, rgb: [u8; 3], radius: f32, gain: f32) {
    let mut mesh = egui::Mesh::default();
    let mut ellipse = |angle: f32, length: f32, width: f32, color: [u8; 3], power: f32| {
        let u = egui::Vec2::angled(angle) * radius;
        let v = u.rot90();
        let base = mesh.vertices.len() as u32;
        let [r, g, b] = color.map(|x| (x as f32 * gain * power) as u8);
        mesh.colored_vertex(s, Color32::from_rgb_additive(r, g, b));
        for j in 0..32 {
            let a = j as f32 * std::f32::consts::TAU / 32.0;
            mesh.colored_vertex(s + u * (a.cos() * length) + v * (a.sin() * width), Color32::TRANSPARENT);
            mesh.add_triangle(base, base + 1 + j, base + 1 + (j + 1) % 32);
        }
    };
    for (size, power) in [(3.4, 0.08), (2.1, 0.14), (1.2, 0.35), (0.65, 0.7), (0.32, 0.9)] {
        ellipse(0.0, size, size, rgb, power);
    }
    ellipse(0.0, 4.5, 0.055, rgb, 0.34);
    for j in 0..6 {
        let a = j as f32 * std::f32::consts::PI / 6.0 + 0.12;
        ellipse(a, if j % 2 == 0 { 1.55 } else { 0.92 }, 0.05, rgb, 0.19);
    }
    ellipse(0.0, 0.26, 0.21, [255; 3], 1.0);
    p.add(egui::Shape::mesh(mesh));
}
