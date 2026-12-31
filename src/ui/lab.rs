//! Nakładki laboratoriów: strzałki sił przyklejone do samolotu, podpisy w pigułkach i ramka z opisem, liczbami
//! i wykresami w panelu bocznym. Zakładki skrzydła rysuje `wl_ui`, usterzenia – `tail_ui`, podwozia – `gear_ui`, świateł – `lights_ui`, drzwi – `doors_ui`, APU – `apu_ui`, kadłuba – `air_ui`, elektryki – `elec_ui`, kokpitu – `ck_ui`.

use std::sync::Arc;

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Galley, Painter, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use super::theme;
use crate::app::App;
use crate::model::a320::node;
use crate::tl::{Params, TlMode};

pub(crate) const C_ROLL: Color32 = Color32::from_rgb(248, 113, 113);
pub(crate) const C_PITCH: Color32 = Color32::from_rgb(74, 222, 128);
pub(crate) const C_YAW: Color32 = Color32::from_rgb(56, 189, 248);
pub(crate) const ORANGE: Color32 = Color32::from_rgb(251, 146, 60);
pub(crate) const YELLOW: Color32 = Color32::from_rgb(250, 204, 21);
pub(crate) const PURPLE: Color32 = Color32::from_rgb(192, 132, 252);
pub(crate) const SKY: Color32 = Color32::from_rgb(125, 211, 252);
/// Środek ciężkości – oś obrotu samolotu w locie (układ programu, ok. 25% średniej cięciwy skrzydła).
pub(crate) const CG: Vec3 = Vec3::new(-2.5, -0.4, 0.0);

/// Liczba z przecinkiem dziesiętnym.
pub(crate) fn f(v: f32, dec: usize) -> String {
    format!("{v:.dec$}").replace('.', ",").replace('-', "−")
}

pub(crate) fn txt(p: &Painter, at: Pos2, a: Align2, s: impl ToString, size: f32, c: Color32) {
    p.text(at, a, s.to_string(), FontId::proportional(size), c);
}

fn bold(p: &Painter, at: Pos2, a: Align2, s: impl ToString, size: f32, c: Color32) {
    p.text(at, a, s.to_string(), FontId::new(size, theme::bold()), c);
}

/// Ramka z wynikami w panelu bocznym pod tytułem zakładki (na całą szerokość); zwraca malarza ramki
/// i jej wnętrze. Tytuł taki sam jak tytuł zakładki (tuż nad ramką) – pomijany.
fn panel(app: &App, p: &Painter, h: f32, title: &str) -> (Painter, Rect) {
    let named = app.loc.scene.is_none() || title != app.tab().title;
    let head = if named { 32.0 } else { 14.0 };
    let (cp, rect) = super::card::alloc(p.ctx(), h - 32.0 + head);
    cp.rect_filled(rect, 12.0, Color32::from_white_alpha(9));
    cp.rect_stroke(rect, 12.0, Stroke::new(1.0_f32, Color32::from_white_alpha(22)), egui::StrokeKind::Inside);
    if named {
        bold(&cp, rect.left_top() + vec2(14.0, 10.0), Align2::LEFT_TOP, title, 13.0, theme::PAPER);
    }
    let inner = Rect::from_min_max(rect.min + vec2(14.0, head), rect.max - vec2(14.0, 12.0));
    (cp, inner)
}

/// Rysowanie w układzie samolotu (`pr`, `arrow`, `tag`) albo świata (`pw`, `arrow_w`, `tag_w`).
pub(crate) struct Ctx<'a> {
    pub app: &'a App,
    pub p: Painter,
    pub world: glam::Mat4,
}

impl Ctx<'_> {
    pub fn pr(&self, q: Vec3) -> Option<Pos2> {
        self.app.project(self.world.transform_point3(q))
    }
    pub fn pw(&self, q: Vec3) -> Option<Pos2> {
        self.app.project(q)
    }
    pub fn arrow2(&self, a: Pos2, b: Pos2, c: Color32, w: f32) {
        let d = b - a;
        let l = d.length();
        if l < 3.0 {
            return;
        }
        let u = d / l;
        let n = vec2(-u.y, u.x);
        let head = (w * 3.2).min(l * 0.5);
        let shaft = b - u * head;
        self.p.line_segment([a, shaft], Stroke::new(w, c));
        self.p.add(Shape::convex_polygon(vec![b, shaft + n * head * 0.55, shaft - n * head * 0.55], c, Stroke::NONE));
    }
    /// Strzałka w układzie samolotu: początek i wektor (m).
    pub fn arrow(&self, from: Vec3, v: Vec3, c: Color32, w: f32) {
        if let (Some(a), Some(b)) = (self.pr(from), self.pr(from + v)) {
            self.arrow2(a, b, c, w);
        }
    }
    /// Strzałka w układzie świata.
    pub fn arrow_w(&self, from: Vec3, v: Vec3, c: Color32, w: f32) {
        if let (Some(a), Some(b)) = (self.pw(from), self.pw(from + v)) {
            self.arrow2(a, b, c, w);
        }
    }
    /// Podpis w pigułce.
    pub fn tag_at(&self, s: Pos2, text: &str, c: Color32) {
        let g = self.p.layout_no_wrap(text.to_string(), FontId::new(12.0, theme::bold()), c);
        let r = Rect::from_center_size(s, g.size() + vec2(12.0, 6.0));
        self.p.rect_filled(r, 7.0, Color32::from_rgba_unmultiplied(14, 17, 22, 200));
        self.p.galley(r.min + vec2(6.0, 3.0), g, c);
    }
    pub fn tag(&self, q: Vec3, text: &str, c: Color32) {
        if let Some(s) = self.pr(q) {
            self.tag_at(s, text, c);
        }
    }
    pub fn tag_w(&self, q: Vec3, text: &str, c: Color32) {
        if let Some(s) = self.pw(q) {
            self.tag_at(s, text, c);
        }
    }
    pub fn dashed(&self, a: Vec3, b: Vec3, c: Color32, follow: bool) {
        let pa = if follow { self.pr(a) } else { self.pw(a) };
        let pb = if follow { self.pr(b) } else { self.pw(b) };
        if let (Some(a), Some(b)) = (pa, pb) {
            self.p.add(Shape::dashed_line(&[a, b], Stroke::new(1.5_f32, c), 8.0, 6.0));
        }
    }
}

/* ======================= ramka z opisem ======================= */

enum It {
    G(Arc<Galley>),
    Gap(f32),
    Draw(f32, Box<dyn Fn(&Painter, Rect)>),
}

/// Ramka w panelu bocznym: wiersze tekstu i rysunki (wykresy, paski) jeden pod drugim.
pub(crate) struct Info {
    w: f32,
    items: Vec<It>,
    p: Painter,
}

impl Info {
    pub fn new(p: &Painter) -> Self {
        Self { w: super::card::width(), items: Vec::new(), p: p.clone() }
    }
    pub fn text(&mut self, s: impl ToString, size: f32, c: Color32, strong: bool) {
        let font = if strong { FontId::new(size, theme::bold()) } else { FontId::proportional(size) };
        let g = self.p.layout(s.to_string(), font, c, self.w - 28.0);
        self.items.push(It::G(g));
        self.items.push(It::Gap(3.0));
    }
    pub fn line(&mut self, s: impl ToString, c: Color32) {
        self.text(s, 12.5, c, false);
    }
    pub fn head(&mut self, s: impl ToString, c: Color32) {
        self.text(s, 13.0, c, true);
    }
    pub fn note(&mut self, s: impl ToString) {
        self.text(s, 11.5, theme::PAPER_3, false);
    }
    pub fn draw(&mut self, h: f32, f: impl Fn(&Painter, Rect) + 'static) {
        self.items.push(It::Draw(h, Box::new(f)));
        self.items.push(It::Gap(5.0));
    }
    pub fn show(self, app: &App, title: &str) {
        let h: f32 = self
            .items
            .iter()
            .map(|i| match i {
                It::G(g) => g.size().y,
                It::Gap(g) => *g,
                It::Draw(h, _) => *h,
            })
            .sum();
        let (cp, r) = panel(app, &self.p, h + 46.0, title);
        let mut y = r.top();
        for i in self.items {
            match i {
                It::G(g) => {
                    let gh = g.size().y;
                    cp.galley(pos2(r.left(), y), g, theme::PAPER);
                    y += gh;
                }
                It::Gap(g) => y += g,
                It::Draw(h, f) => {
                    f(&cp, Rect::from_min_size(pos2(r.left(), y), vec2(r.width(), h)));
                    y += h;
                }
            }
        }
    }
}

/* ======================= zakładki ======================= */

pub fn draw(app: &App, ui: &egui::Ui) {
    if app.tab().flow {
        super::wl_ui::wind(app);
    }
    super::eng_ui::draw(app);
    super::gear_ui::labels(&Ctx { app, p: ui.painter().with_clip_rect(app.scene.rect), world: app.scene.nodes[node::WORLD as usize] });
    super::eng_ui::labels(&Ctx { app, p: ui.painter().with_clip_rect(app.scene.rect), world: app.scene.nodes[node::WORLD as usize] });
    let Some(mode) = app.tab().tl else { return };
    let c = Ctx { app, p: ui.painter().with_clip_rect(app.scene.rect), world: app.scene.nodes[node::WORLD as usize] };
    let pr = Params::of(&app.target);
    match mode {
        TlMode::Adverse => super::tail_ui::adverse(&c, &pr),
        TlMode::Balance => super::tail_ui::balance(&c, &pr),
        TlMode::Gust => super::tail_ui::gust(&c, &pr),
        TlMode::Phugoid => super::tail_ui::phugoid(&c, &pr),
        TlMode::Lateral => super::tail_ui::lateral(&c, &pr),
        TlMode::Mass => super::tail_ui::mass(&c),
        TlMode::Lift => super::wl_ui::lift(&c, &pr),
        TlMode::Spoiler => super::wl_ui::spoiler(&c, &pr),
        TlMode::Vortex => super::wl_ui::vortex(&c, &pr),
        TlMode::Turn => super::wl_ui::turn(&c, &pr),
        TlMode::Profile | TlMode::Flow | TlMode::Pressure | TlMode::Stall | TlMode::Flaps => super::wl_ui::slice(&c, &pr, mode),
        TlMode::Roll => super::wl_ui::roll(&c, &pr),
        TlMode::Shock => super::gear_ui::shock(&c, &pr),
        TlMode::Brakes => super::gear_ui::brakes(&c, &pr),
        TlMode::Steer => super::gear_ui::steer(&c, &pr),
        TlMode::LNav => super::lights_ui::nav(&c, &pr),
        TlMode::LAnti => super::lights_ui::anti(&c, &pr),
        TlMode::LLand => super::lights_ui::land(&c),
        TlMode::LTaxi => super::lights_ui::taxi(&c),
        TlMode::LWing => super::lights_ui::wing(&c, &pr),
        TlMode::LLogo => super::lights_ui::logo(&c),
        TlMode::Door(m) => super::doors_ui::draw(&c, m),
        TlMode::Apu(m) => super::apu_ui::draw(&c, &pr, m),
        TlMode::Fus(m) => super::air_ui::draw(&c, m),
        TlMode::Wx(m) => super::wx_ui::draw(&c, &pr, m),
        TlMode::Rec(m) => super::rec_ui::draw(&c, m),
        TlMode::Elec(m) => super::elec_ui::draw(&c, m),
        TlMode::Ck(m) => super::ck_ui::draw(&c, m),
    }
}

/// Lista etapów przebiegu w ramce: paski postępu, kropka w kolorze etapu, bieżący wyróżniony.
pub(crate) fn stage_list(inf: &mut Info, s: &[crate::story::Stage], t: f32, cur: usize) {
    let rows: Vec<(String, Color32, f32)> = s.iter().enumerate().map(|(k, x)| (x.title.to_string(), Color32::from_rgb(x.color[0], x.color[1], x.color[2]), crate::story::in_stage(s, t, k))).collect();
    inf.draw(rows.len() as f32 * 19.0 + 4.0, move |p, r| {
        for (k, (name, cc, prog)) in rows.iter().enumerate() {
            let y = r.top() + k as f32 * 19.0;
            let bar = Rect::from_min_size(pos2(r.left(), y + 3.0), vec2(r.width(), 15.0));
            p.rect_filled(bar, 4.0, Color32::from_white_alpha(if k == cur { 18 } else { 7 }));
            p.rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * prog, bar.height())), 4.0, cc.gamma_multiply(if k == cur { 0.45 } else { 0.22 }));
            p.circle_filled(pos2(bar.left() + 9.0, bar.center().y), 3.5, *cc);
            txt(p, pos2(bar.left() + 19.0, bar.center().y), Align2::LEFT_CENTER, format!("{}. {name}", k + 1), 11.5, if k == cur { theme::PAPER } else { theme::PAPER_3 });
        }
    });
}
