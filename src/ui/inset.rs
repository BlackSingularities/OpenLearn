//! Drugi ekran: jeden wyświetlacz kokpitu 3D (prawdziwy ekran w kokpicie, nie rysunek 2D), renderowany do
//! osobnego obrazu i pokazywany w okienku nad sceną we wszystkich modułach. Który ekran – zależy od sytuacji:
//! strona ECAM tematu (APU, elektryka, silnik, drzwi, podwozie, klapy…), mapa i radar na ND, sztuczny horyzont
//! na PFD w locie. Gdy na ekranach dzieje się coś ważnego (prośba modułu o spojrzenie na PFD, ND albo ECAM),
//! okienko na chwilę rośnie na środek sceny z podpisem, potem wraca do rogu. Kliknięcie – powiększ albo schowaj.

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
    /// Ekran pokazywany teraz.
    cur: Option<Spot>,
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
    app.screen == crate::app::Screen::Lesson && app.loc.module.is_some() && app.plane_visible() && app.tab().ck.is_none() && !app.dir.in_ck && !app.scene.cam.inside
}

/// Ekran, który najlepiej pokazuje, co się teraz dzieje.
fn situation(app: &App) -> Spot {
    let tab = app.tab();
    if tab.radar.is_some_and(|m| m != crate::radar::RMode::Home) {
        return Spot::Nd;
    }
    if tab.tl == Some(crate::tl::TlMode::Roll) {
        return Spot::Pfd;
    }
    if super::ckview::tab_page(app).is_some() || tab.refuel || app.engine_mode().is_some() {
        return Spot::Ecam;
    }
    // cykl lotu i pozostałe zakładki: w powietrzu – PFD, na ziemi – ECAM (drzwi, stan systemów)
    let air = app.cy.map(|s| s.flight).unwrap_or(app.live.plane.air > 0.5);
    if air {
        Spot::Pfd
    } else {
        Spot::Ecam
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
        i.cur = i.focus.or(Some(sit));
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
    i.cur = i.focus.or(Some(sit));
}

/// Wycinek ekranu: wyświetlacz, środek (u, v) i rozmiar (m) – PFD i ND to połówki ekranu pilota,
/// E/WD (ECAM) – lewa połowa ekranu środkowego.
fn area(s: Spot) -> (usize, f32, f32, f32, f32) {
    match s {
        Spot::Pfd => (1, -0.094, 0.036, 0.184, 0.142),
        Spot::Nd => (1, 0.094, 0.036, 0.184, 0.142),
        _ => (2, -0.094, 0.0, 0.184, 0.214),
    }
}

fn name(s: Spot) -> &'static str {
    match s {
        Spot::Pfd => "PFD – SZTUCZNY HORYZONT I PRĘDKOŚĆ",
        Spot::Nd => "ND – MAPA I RADAR",
        _ => "ECAM – SILNIKI I SYSTEMY",
    }
}

fn aspect(s: Spot) -> f32 {
    let a = area(s);
    a.3 / a.4
}

/// Prostokąt okienka w scenie: w rogu i powiększony, przejście płynne.
fn rect_at(r: egui::Rect, s: Spot, k: f32) -> egui::Rect {
    let asp = aspect(s);
    let top = r.top() + TOP_BAR_H + 16.0;
    let sh = (r.height() * 0.3).clamp(170.0, 250.0);
    let small = egui::Rect::from_min_size(egui::pos2(r.right() - 16.0 - sh * asp, top), egui::vec2(sh * asp, sh));
    let bh = (r.height() * 0.5).max(sh);
    let big = egui::Rect::from_min_size(egui::pos2(r.center().x - bh * asp / 2.0, top + 14.0), egui::vec2(bh * asp, bh));
    let t = crate::story::sm(k);
    egui::Rect::from_min_max(small.min.lerp(big.min, t), small.max.lerp(big.max, t))
}

/// Rozmiar obrazu (piksele): powiększony – według dużego okienka, w rogu – według małego (ostre napisy).
pub fn image_size(app: &App, ppp: f32) -> [u32; 2] {
    let s = app.inset.cur.unwrap_or(Spot::Ecam);
    let r = rect_at(app.scene.rect, s, if app.inset.k > 0.02 { 1.0 } else { 0.0 });
    [(r.width() * ppp).round() as u32, (r.height() * ppp).round() as u32]
}

/// Macierz widok×rzut i oko (świat): kamera na wprost wybranego ekranu, kadr dokładnie na jego obraz.
pub fn view(app: &App) -> (Mat4, Vec3) {
    let world = app.scene.nodes[crate::model::a350::node::STATIC as usize];
    let s = app.inset.cur.unwrap_or(Spot::Ecam);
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
    // tabliczka: który to ekran
    let tag = p.layout_no_wrap(name(s).into(), FontId::new(10.5, theme::bold()), a(theme::BRASS, 1.0));
    let tb = egui::Rect::from_center_size(egui::pos2(r.center().x, r.top() - 6.0), tag.size() + egui::vec2(14.0, 6.0));
    p.rect_filled(tb, 6.0, a(theme::GLASS_FILL, 1.0));
    p.galley(tb.center() - tag.size() / 2.0, tag, theme::BRASS);
    // podpis pod powiększonym okienkiem
    if let Some(say) = app.inset.say.filter(|_| k > 0.05) {
        let g = p.layout(say.to_string(), FontId::new(15.0, theme::bold()), a(theme::PAPER, k), (app.scene.rect.width() - 120.0).min(620.0));
        let b = egui::Rect::from_center_size(egui::pos2(r.center().x, r.bottom() + 22.0 + g.size().y / 2.0), g.size() + egui::vec2(32.0, 20.0));
        p.rect_filled(b, 12.0, a(theme::GLASS_FILL, k));
        p.galley(b.center() - g.size() / 2.0, g, theme::PAPER);
    }
    // kliknięcie: powiększ albo schowaj do rogu
    if std::env::var_os("OPENLEARN_SHOT").is_some() {
        return;
    }
    let resp = ui.interact(r, egui::Id::new("drugi ekran"), egui::Sense::click());
    let big = app.inset.hold > 0.0;
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let resp = resp.on_hover_text(if big { "Kliknij, żeby schować ekran do rogu" } else { "Kliknij, żeby powiększyć ekran z kokpitu" });
    if resp.clicked() {
        if big {
            app.inset.hold = 0.0;
        } else {
            app.inset.say = None;
            app.inset.hold = 8.0;
        }
    }
}
