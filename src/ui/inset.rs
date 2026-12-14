//! Drugi ekran: jeden wyświetlacz kokpitu 3D (prawdziwy ekran w kokpicie, nie rysunek 2D), renderowany do
//! osobnego obrazu i pokazywany w okienku nad sceną we wszystkich modułach. Który ekran – zależy od sytuacji:
//! strona ECAM tematu (APU, elektryka, silnik, drzwi, podwozie, klapy…), mapa i radar na ND, sztuczny horyzont
//! na PFD w locie. Gdy na ekranach dzieje się coś ważnego (prośba modułu o spojrzenie na PFD, ND albo ECAM),
//! okienko na chwilę rośnie na środek sceny z podpisem, potem wraca do rogu. Kliknięcie w okienko w rogu powiększa je, a ikonka w rogu powiększonego chowa je z powrotem.

use eframe::egui::{self, Color32, FontId, Stroke};
use glam::{Mat4, Vec3};

use super::theme::{self, TOP_BAR_H};
use crate::app::App;
use crate::ckdir::Spot;
use crate::model::cockpit::{du_point, DUS};

/// Jak długo okienko zostaje powiększone (s).
const HOLD: f32 = 4.5;
/// Czas powiększania i zmniejszania (s).
const GROW: f32 = 0.6;
/// Kąt widzenia kamery przed ekranem (prawie prostopadle, mała perspektywa).
const FOV: f32 = 0.35;

#[derive(Default)]
pub struct Inset {
    /// 0 – w rogu, 1 – powiększone.
    pub k: f32,
    /// Ile jeszcze zostać powiększonym (s).
    hold: f32,
    /// Ekran z prośby modułu (ważna chwila) i podpis.
    focus: Option<Spot>,
    say: Option<&'static str>,
    /// Ekrany pokazywane teraz.
    cur: Option<View>,
    /// Widoczność (pojawianie się i znikanie).
    pub vis: f32,
    /// Obraz z ostatniej klatki.
    pub tex: Option<egui::TextureId>,
}

impl Inset {
    /// Nowa zakładka: okienko w rogu, pojawia się od nowa.
    pub fn reset(&mut self) {
        *self = Self { tex: self.tex, ..Default::default() };
    }

    /// Prośba o powiększenie (ekran i podpis).
    pub fn show(&mut self, spot: Spot, say: &'static str) {
        self.focus = Some(spot);
        self.say = Some(say);
        self.hold = HOLD;
    }
}

/// Czy w tej chwili jest drugi ekran: wszystkie moduły z samolotem w scenie; bez modułu kokpitu (kamera
/// i tak jest w kabinie) i bez widoku całości.
pub fn wanted(app: &App) -> bool {
    // kamera w kabinie pasażerskiej (np. fotel przy dekompresji) – okienko też, bo samych ekranów stamtąd nie widać
    let seat = app.tab().view.inside && app.tab().story.is_some();
    // strona główna modułu (zakładka „0”) bez przebiegu – sam przekrój z podpisami, ekrany nic tu nie mówią
    let home = app.module_home() && app.tab().story.is_none();
    !home && app.screen == crate::app::Screen::Lesson && app.loc.module.is_some() && app.plane_visible() && app.tab().ck.is_none() && !app.dir.in_ck && (!app.scene.cam.inside || seat)
}

/// Co widać w okienku: jeden wyświetlacz albo kilka obok siebie – tyle, ile mówi o sytuacji.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum View {
    Pfd,
    Nd,
    Ecam,
    /// PFD i ND pilota obok siebie (lot: położenie, prędkość, wysokość i droga).
    Flight,
    /// PFD, ND i ECAM w jednym pasie (ekran pilota i środkowy leżą w jednej płaszczyźnie): lot i systemy
    /// naraz – ciśnienie w kabinie obok wysokości samolotu.
    FlightEcam,
}

impl View {
    fn of(s: Spot) -> Self {
        match s {
            Spot::Pfd => Self::Pfd,
            Spot::Nd => Self::Nd,
            _ => Self::Ecam,
        }
    }
}

/// Ekrany, które najlepiej pokazują, co się teraz dzieje.
fn situation(app: &App) -> View {
    let tab = app.tab();
    if tab.radar.is_some_and(|m| m != crate::radar::RMode::Home) {
        return View::Nd;
    }
    if tab.tl == Some(crate::tl::TlMode::Roll) {
        return View::Pfd;
    }
    // dekompresja: od zniżania awaryjnego wysokość samolotu (PFD, ND) obok ciśnienia w kabinie (ECAM)
    if let Some(crate::story::Story::Fus(fm)) = tab.story {
        use crate::fus::FusMode;
        let run = app.target.on(crate::lesson::EP::Run);
        let t = if run { app.story_t } else { -1.0 };
        match fm {
            FusMode::Decomp if t > crate::fus::DES0 - 1.0 || !run => return View::FlightEcam,
            _ => {}
        }
    }
    if super::ckview::tab_page(app).is_some() || tab.refuel || app.engine_mode().is_some() {
        return View::Ecam;
    }
    // cykl lotu i pozostałe zakładki: w powietrzu – PFD z ND, na ziemi – ECAM (drzwi, stan systemów)
    let air = app.cy.map(|s| s.flight).unwrap_or(app.live.plane.air > 0.5);
    if air {
        View::Flight
    } else {
        View::Ecam
    }
}

/// Krok: prośby reżysera, wybór ekranu, powiększanie i zmniejszanie, pojawianie się.
pub fn tick(app: &mut App, dt: f32) {
    let req = app.dir.show.take();
    let want = wanted(app);
    let sit = situation(app);
    let i = &mut app.inset;
    if let Some((spot, say)) = req {
        i.show(spot, say);
    }
    let v = if want { 1.0 } else { 0.0 };
    i.vis += (v - i.vis).clamp(-dt * 3.0, dt * 3.0);
    if !want {
        // ukryte okienko nie rośnie; prośba czeka, aż kamera wyjdzie z kokpitu
        i.k = 0.0;
        i.cur = Some(i.focus.map(View::of).unwrap_or(sit));
        return;
    }
    let big = i.hold > 0.0;
    let step = dt / GROW;
    i.k = (i.k + if big { step } else { -step }).clamp(0.0, 1.0);
    if big && i.k > 0.98 {
        i.hold -= dt;
    }
    if !big && i.k <= 0.0 {
        i.focus = None;
        i.say = None;
    }
    i.cur = Some(i.focus.map(View::of).unwrap_or(sit));
}

/// Wycinek pulpitu: wyświetlacz, środek (u, v) i rozmiar (m) w jego płaszczyźnie – PFD i ND to połówki
/// ekranu pilota (razem – cały ekran pilota), E/WD (ECAM) – lewa połowa ekranu środkowego.
fn area(s: View) -> (usize, f32, f32, f32, f32) {
    match s {
        View::Pfd => (1, -0.094, 0.036, 0.184, 0.142),
        View::Nd => (1, 0.094, 0.036, 0.184, 0.142),
        View::Flight => (1, 0.0, 0.036, 0.372, 0.142),
        View::Ecam => (2, -0.094, 0.0, 0.184, 0.214),
        // od lewej krawędzi PFD (ekran pilota) do prawej krawędzi E/WD (ekran środkowy, 0,47 m dalej)
        View::FlightEcam => (1, 0.141, 0.0, 0.654, 0.214),
    }
}

fn name(s: View) -> &'static str {
    match s {
        View::Pfd => "PFD – SZTUCZNY HORYZONT I PRĘDKOŚĆ",
        View::Nd => "ND – MAPA I RADAR",
        View::Flight => "PFD I ND – LOT I DROGA",
        View::Ecam => "ECAM – SILNIKI I SYSTEMY",
        View::FlightEcam => "PFD, ND I ECAM – LOT I CIŚNIENIE",
    }
}

fn aspect(s: View) -> f32 {
    let a = area(s);
    a.3 / a.4
}

/// Prostokąt okienka w scenie: w rogu i powiększony, przejście płynne.
fn rect_at(r: egui::Rect, s: View, k: f32) -> egui::Rect {
    let asp = aspect(s);
    let top = r.top() + TOP_BAR_H + 16.0;
    // w rogu: wyraźnie czytelny, ale nie zasłania sceny
    // szerokie pasy kilku ekranów mogą zająć do połowy szerokości sceny (inaczej byłyby za niskie)
    let wmax = if asp > 2.8 { 0.5 } else { 0.34 };
    let sh = (r.height() * 0.42).clamp(230.0, 380.0).min(r.width() * wmax / asp);
    let small = egui::Rect::from_min_size(egui::pos2(r.right() - 16.0 - sh * asp, top), egui::vec2(sh * asp, sh));
    // powiększony: na środku sceny, nieco niżej; pod nim tabliczka i podpis
    // (na dole sceny zostaje miejsce na kartę z opisem kroku)
    let below = 70.0;
    let floor = r.bottom() - 170.0 - below;
    let avail = floor - top;
    let bh = (avail * 0.94).min(r.width() * 0.8 / asp).max(sh);
    let cy = (r.center().y + 30.0).clamp(top + bh / 2.0, (floor - bh / 2.0).max(top + bh / 2.0));
    let big = egui::Rect::from_center_size(egui::pos2(r.center().x, cy), egui::vec2(bh * asp, bh));
    let t = crate::story::sm(k);
    egui::Rect::from_min_max(small.min.lerp(big.min, t), small.max.lerp(big.max, t))
}

/// Rozmiar obrazu (piksele): powiększony – według dużego okienka, w rogu – według małego (ostre napisy).
pub fn image_size(app: &App, ppp: f32) -> [u32; 2] {
    let s = app.inset.cur.unwrap_or(View::Ecam);
    let r = rect_at(app.scene.rect, s, if app.inset.k > 0.02 { 1.0 } else { 0.0 });
    [(r.width() * ppp).round() as u32, (r.height() * ppp).round() as u32]
}

/// Macierz widok×rzut i oko (świat): kamera na wprost wybranego ekranu, kadr dokładnie na jego obraz.
pub fn view(app: &App) -> (Mat4, Vec3) {
    let world = app.scene.nodes[crate::model::a350::node::STATIC as usize];
    let s = app.inset.cur.unwrap_or(View::Ecam);
    let (du, cx, cy, w, h) = area(s);
    let d = &DUS[du];
    let c = du_point(d, cx, cy, 0.0);
    let n = (du_point(d, cx, cy, 0.1) - c).normalize();
    let up = (du_point(d, cx, cy + 0.1, 0.0) - c).normalize();
    // odległość, z której wycinek (z marginesem) wypełnia kadr
    let dist = (h * 0.5 * 1.04) / (FOV * 0.5).tan();
    let (e, t) = (world.transform_point3(c + n * dist), world.transform_point3(c));
    let up = world.transform_vector3(up).normalize_or(Vec3::Y);
    (Mat4::perspective_infinite_reverse_rh(FOV, w / h, 0.05) * Mat4::look_at_rh(e, t, up), e)
}

/// Okienko nad sceną (po nakładkach modułów) i jego obsługa myszą.
pub fn paint(app: &mut App, ui: &mut egui::Ui) {
    let vis = app.inset.vis;
    let (Some(tex), Some(s)) = (app.inset.tex.filter(|_| vis > 0.01), app.inset.cur) else { return };
    let r = rect_at(app.scene.rect, s, app.inset.k);
    let k = crate::story::sm(app.inset.k);
    let p = ui.painter().clone();
    let a = |c: Color32, m: f32| c.gamma_multiply(m * vis);
    // podkładka (ramka ekranu), obraz, obwódka
    p.rect_filled(r.expand(6.0), 12.0, a(Color32::from_rgb(28, 32, 38), 1.0));
    egui::Image::from_texture((tex, r.size())).corner_radius(6).tint(Color32::WHITE.gamma_multiply(vis)).paint_at(ui, r);
    p.rect_stroke(r.expand(6.0), 12.0, Stroke::new(1.5_f32, a(theme::BRASS, 0.45 + 0.55 * k)), egui::StrokeKind::Inside);
    // tabliczka pod ekranem: który to ekran
    let tag = p.layout_no_wrap(name(s).into(), FontId::new(10.5 + 1.5 * k, theme::bold()), a(theme::BRASS, 1.0));
    let tb = egui::Rect::from_center_size(egui::pos2(r.center().x, r.bottom() + 6.0), tag.size() + egui::vec2(14.0, 6.0));
    p.rect_filled(tb, 6.0, a(theme::GLASS_FILL, 1.0));
    p.galley(tb.center() - tag.size() / 2.0, tag, theme::BRASS);
    // podpis pod tabliczką powiększonego okienka
    if let Some(say) = app.inset.say.filter(|_| k > 0.05) {
        let g = p.layout(say.to_string(), FontId::new(15.0, theme::bold()), a(theme::PAPER, k), (app.scene.rect.width() - 120.0).min(620.0));
        let b = egui::Rect::from_center_size(egui::pos2(r.center().x, tb.bottom() + 12.0 + g.size().y / 2.0 + 10.0), g.size() + egui::vec2(32.0, 20.0));
        p.rect_filled(b, 12.0, a(theme::GLASS_FILL, k));
        p.galley(b.center() - g.size() / 2.0, g, theme::PAPER);
    }
    // kliknięcie: powiększ albo schowaj do rogu
    if std::env::var_os("OPENLEARN_SHOT").is_some() {
        return;
    }
    let big = app.inset.hold > 0.0 || k > 0.5;
    if big {
        // powiększony: tylko ikonka w prawym górnym rogu chowa ekran do rogu
        let b = egui::Rect::from_center_size(r.right_top() + egui::vec2(-20.0, 20.0), egui::vec2(28.0, 28.0));
        let resp = ui.interact(b, egui::Id::new("drugi ekran – schowaj"), egui::Sense::click());
        let bg = if resp.hovered() { 0.92 } else { 0.7 };
        p.rect_filled(b, 8.0, a(Color32::from_rgb(28, 32, 38), bg));
        p.rect_stroke(b, 8.0, Stroke::new(1.0_f32, a(theme::BRASS, if resp.hovered() { 1.0 } else { 0.6 })), egui::StrokeKind::Inside);
        p.text(b.center(), egui::Align2::CENTER_CENTER, theme::icon::ARROWS_IN_SIMPLE, FontId::proportional(16.0), a(if resp.hovered() { theme::BRASS } else { theme::PAPER }, 1.0));
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            app.inset.hold = 0.0;
        }
        return;
    }
    // w rogu: kliknięcie powiększa
    let resp = ui.interact(r, egui::Id::new("drugi ekran"), egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.on_hover_text("Kliknij, żeby powiększyć ekran z kokpitu").clicked() {
        app.inset.say = None;
        app.inset.hold = 8.0;
    }
}
