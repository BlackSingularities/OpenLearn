//! ND – wyświetlacz nawigacyjny A350 w trybie ARC: róża kursów, okręgi zasięgu, trasa i punkty trasy,
//! prędkości i wiatr w rogach, symbol samolotu, a pod spodem obraz radaru pogodowego (odświeżany pasem
//! za wiązką anteny) i profil pionowy (VD).

use eframe::egui::{self, Align2, Color32, ColorImage, Rect, TextureHandle, TextureOptions};

use super::{col, wrap360, Scr};
use crate::radar::{self, Ac, Cell, Opts};

pub const W: f32 = 360.0;
pub const H: f32 = 330.0;
pub const VD_H: f32 = 112.0;
const CX: f32 = 180.0;
const CY: f32 = 292.0;
const R: f32 = 230.0;
const VX0: f32 = 44.0;
const VX1: f32 = 348.0;
const VY0: f32 = H + 16.0;
const VY1: f32 = H + VD_H - 12.0;

/// Punkt trasy.
#[derive(Clone, Copy, Debug)]
pub struct Wpt {
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
}

/// Dane ekranu ND.
#[derive(Clone, Debug)]
pub struct Nd {
    pub ac: Ac,
    /// Kurs na róży przy kursie początkowym (°).
    pub base_hdg: f32,
    pub range: f32,
    pub gs: f32,
    pub tas: f32,
    pub wind: (f32, f32),
    pub target: &'static str,
    pub route: Vec<(f32, f32)>,
    pub off_route: bool,
    pub wpts: Vec<Wpt>,
    pub mora: Option<i32>,
    pub vor: Option<[(&'static str, i32); 2]>,
    /// Ikona uskoku wiatru: [w prawo, do przodu] (NM).
    pub ws: Option<(f32, f32)>,
    /// Radar: tryb (napisy w rogu) i czy rysować profil pionowy.
    pub radar: Option<Opts>,
    pub vd: bool,
    /// Kurs wybrany na FCU (°) – niebieski trójkąt na róży w trybie HDG.
    pub hdg_sel: Option<f32>,
}

impl Default for Nd {
    fn default() -> Self {
        Self {
            ac: Ac { x: 0.0, y: 0.0, hdg: 0.0, alt: 35000.0 },
            base_hdg: 84.0,
            range: 80.0,
            gs: 480.0,
            tas: 470.0,
            wind: (270.0, 45.0),
            target: "HDG",
            route: Vec::new(),
            off_route: false,
            wpts: Vec::new(),
            mora: None,
            vor: None,
            ws: None,
            radar: None,
            vd: false,
            hdg_sel: None,
        }
    }
}

/// Szum pikseli (0–1) – stały dla miejsca ekranu.
fn speck(i: i32, j: i32) -> f32 {
    let mut h = (i as u32).wrapping_mul(374761393).wrapping_add((j as u32).wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    (h ^ (h >> 16)) as f32 / 4294967295.0
}

/// Obraz radaru na ND: pełny obraz liczony po zmianie ustawień (albo kilka razy na sekundę w locie) i obraz
/// pokazywany, uzupełniany klinem tam, gdzie właśnie przeszła wiązka.
pub struct WxLayer {
    full: Vec<[u8; 4]>,
    disp: Vec<[u8; 4]>,
    w: usize,
    h: usize,
    key: String,
    last_az: f32,
    last_t: f64,
    tex: Option<TextureHandle>,
    dirty: bool,
}

impl Default for WxLayer {
    fn default() -> Self {
        let (w, h) = (W as usize, (H + VD_H) as usize);
        Self { full: vec![[0; 4]; w * h], disp: vec![[0; 4]; w * h], w, h, key: String::new(), last_az: 0.0, last_t: -1.0, tex: None, dirty: true }
    }
}

impl WxLayer {
    fn compute(&mut self, cells: &[Cell], o: &Opts, ac: &Ac, range: f32, vd: bool) {
        let px = R / range;
        let s = 2usize;
        for p in self.full.iter_mut() {
            *p = [0; 4];
        }
        let w = self.w;
        let mut j = (CY - R) as usize;
        while j < CY as usize {
            let mut i = (CX - R) as usize;
            while i < (CX + R) as usize {
                let (dx, dy) = (i as f32 + 1.0 - CX, CY - (j as f32 + 1.0));
                let rp = (dx * dx + dy * dy).sqrt();
                let az = dx.atan2(dy).to_degrees();
                if rp <= R && rp >= 2.0 && az.abs() <= 80.0 {
                    let e = radar::sample(cells, o, ac, rp / px, az);
                    if let Some(c) = radar::level_of(e.v + (speck(i as i32, j as i32) - 0.5) * 6.0) {
                        let hatch = e.below && ((i + j) / s) % 4 > 1;
                        if !hatch {
                            let c = if e.turb { [255, 79, 216] } else { c };
                            for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                                if let Some(px) = self.full.get_mut((j + b) * w + i + a) {
                                    *px = [c[0], c[1], c[2], 255];
                                }
                            }
                        }
                    }
                }
                i += s;
            }
            j += s;
        }
        if vd {
            let h_max = (ac.alt + 8000.0).max(45000.0);
            let mut i = VX0 as usize;
            while i < VX1 as usize {
                let r = (i as f32 + 1.0 - VX0) / (VX1 - VX0) * range;
                let (x, y) = radar::world_at(ac, r, 0.0);
                let mut j = VY0 as usize;
                while j < VY1 as usize {
                    let hh = (VY1 - (j as f32 + 1.0)) / (VY1 - VY0) * h_max;
                    if let Some(c) = radar::level_of(radar::field_dbz(cells, x, y, hh).0) {
                        for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            if let Some(px) = self.full.get_mut((j + b) * w + i + a) {
                                *px = [c[0], c[1], c[2], 255];
                            }
                        }
                    }
                    j += s;
                }
                i += s;
            }
        }
    }

    /// Krok: przelicza obraz, gdy trzeba, i odsłania klin za wiązką (`az` – kąt anteny).
    pub fn update(&mut self, cells: &[Cell], nd: &Nd, az: f32, moving: bool, time: f64) {
        let Some(o) = nd.radar else { return };
        let key = format!("{:?}|{:?}|{}|{}|{}", cells.len(), o, nd.range, nd.vd, cells.first().map(|c| c.seed).unwrap_or(0.0));
        let fresh = key != self.key;
        if fresh || (moving && time - self.last_t > 0.18) {
            self.key = key;
            self.last_t = time;
            self.compute(cells, &o, &nd.ac, nd.range, nd.vd);
            let split = (H as usize) * self.w;
            // profil pionowy i (w locie) cały obraz – od razu
            self.disp[split..].copy_from_slice(&self.full[split..]);
            if moving {
                self.disp[..split].copy_from_slice(&self.full[..split]);
            }
            if fresh && !moving {
                // nowe ustawienia: obraz ND „domalowuje się” za anteną od zera
                for p in self.disp[..split].iter_mut() {
                    *p = [0; 4];
                }
            }
            self.dirty = true;
        }
        if !moving {
            let (a0, a1) = (self.last_az.min(az) - 1.5, self.last_az.max(az) + 1.5);
            if a1 - a0 > 1.6 {
                for j in 0..(H as usize) {
                    for i in 0..self.w {
                        let (dx, dy) = (i as f32 + 0.5 - CX, CY - (j as f32 + 0.5));
                        let a = dx.atan2(dy).to_degrees();
                        if a >= a0 && a <= a1 && (dx * dx + dy * dy).sqrt() <= R + 4.0 {
                            let k = j * self.w + i;
                            self.disp[k] = self.full[k];
                        }
                    }
                }
                self.dirty = true;
            }
        }
        self.last_az = az;
    }

    fn texture(&mut self, ctx: &egui::Context) -> &TextureHandle {
        if self.dirty || self.tex.is_none() {
            let pixels: Vec<Color32> = self.disp.iter().map(|p| Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3])).collect();
            let img = ColorImage::new([self.w, self.h], pixels);
            match &mut self.tex {
                Some(t) => t.set(img, TextureOptions::NEAREST),
                None => self.tex = Some(ctx.load_texture("nd-radar", img, TextureOptions::NEAREST)),
            }
            self.dirty = false;
        }
        self.tex.as_ref().expect("tekstura radaru")
    }
}

impl Nd {
    /// Wysokość ekranu (wirtualnie) – z profilem pionowym dłuższa.
    pub fn height(&self) -> f32 {
        if self.vd && self.radar.is_some() { H + VD_H } else { H }
    }

    pub fn draw(&self, p: &egui::Painter, r: Rect, wx: Option<&mut WxLayer>) {
        let th = self.height();
        let s = Scr::new(p, r, W, th);
        if let (Some(wx), Some(_)) = (wx, self.radar) {
            let tex = wx.texture(p.ctx());
            let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, th / (H + VD_H)));
            s.p.image(tex.id(), s.r(0.0, 0.0, W, th), uv, Color32::WHITE);
        }
        let v = &self.ac;
        let hdg = (self.base_hdg + v.hdg).rem_euclid(360.0);
        let px = R / self.range;
        let a = v.hdg.to_radians();
        let to_scr = |x: f32, y: f32| -> (f32, f32) {
            let (dx, dy) = (x - v.x, y - v.y);
            let f = dx * a.sin() + dy * a.cos();
            let rr = dx * a.cos() - dy * a.sin();
            (CX + rr * px, CY - f * px)
        };
        let view = s.clip(0.0, 0.0, W, H);
        // trasa
        if self.route.len() > 1 {
            for w in self.route.windows(2) {
                let (p0, p1) = (to_scr(w[0].0, w[0].1), to_scr(w[1].0, w[1].1));
                if self.off_route {
                    view.dashed(p0.0, p0.1, p1.0, p1.1, 2.0, col::GREEN, 8.0, 6.0);
                } else {
                    view.line(p0.0, p0.1, p1.0, p1.1, 2.0, col::GREEN);
                }
            }
        }
        let fwd = |w: &Wpt| (w.x - v.x) * a.sin() + (w.y - v.y) * a.cos() > 0.5;
        let to_wpt = self.wpts.iter().find(|w| fwd(w)).copied();
        for w in &self.wpts {
            let (x, y) = to_scr(w.x, w.y);
            let to = to_wpt.is_some_and(|t| t.name == w.name);
            let c = if to { col::WHITE } else { col::GREEN };
            view.poly(&[(x, y - 5.0), (x + 5.0, y), (x, y + 5.0), (x - 5.0, y)], 1.5, c, true);
            view.text(x + 8.0, y, w.name, 10.0, c, Align2::LEFT_CENTER);
        }
        // okręgi zasięgu
        for f in [0.25f32, 0.5, 0.75] {
            view.arc_dashed(CX, CY, R * f, -90.0, 90.0, 1.0, col::WHITE.gamma_multiply(0.75), 2.2);
            let lbl = (self.range * f * 10.0).round() / 10.0;
            let t = if lbl.fract() == 0.0 { format!("{lbl:.0}") } else { format!("{lbl:.1}") };
            view.text_halo(CX - R * f * 0.72 - 6.0, CY - R * f * 0.7 + 6.0, t, 10.0, col::CYAN, Align2::RIGHT_CENTER);
        }
        // róża kursów
        view.arc(CX, CY, R, -90.0, 90.0, 1.4, col::WHITE);
        let mut d = 0;
        while d < 360 {
            let rel = (d as f32 - hdg + 540.0).rem_euclid(360.0) - 180.0;
            if rel.abs() <= 92.0 {
                let t = rel.to_radians();
                let big = d % 10 == 0;
                let r2 = R + if big { 10.0 } else { 6.0 };
                view.line(CX + R * t.sin(), CY - R * t.cos(), CX + r2 * t.sin(), CY - r2 * t.cos(), 1.2, col::WHITE);
                if big {
                    let (lx, ly) = (CX + (R + 20.0) * t.sin(), CY - (R + 20.0) * t.cos());
                    view.text(lx, ly, (d / 10).to_string(), if d % 30 == 0 { 15.0 } else { 10.0 }, col::WHITE, Align2::CENTER_CENTER);
                }
            }
            d += 5;
        }
        // kurs wybrany na FCU: niebieski trójkąt na róży, a poza widocznym łukiem – liczba przy krawędzi
        if let Some(hs) = self.hdg_sel {
            let rel = (hs - hdg + 540.0).rem_euclid(360.0) - 180.0;
            if rel.abs() <= 88.0 {
                let t = rel.to_radians();
                let pt = |r: f32, da: f32| (CX + r * (t + da).sin(), CY - r * (t + da).cos());
                view.poly(&[pt(R, 0.0), pt(R + 13.0, -0.026), pt(R + 13.0, 0.026)], 2.0, col::CYAN, true);
            } else {
                let (x, al) = if rel < 0.0 { (8.0, Align2::LEFT_CENTER) } else { (W - 8.0, Align2::RIGHT_CENTER) };
                s.text_halo(x, CY - 30.0, format!("{:03}", wrap360(hs)), 12.0, col::CYAN, al);
            }
        }
        // ikona uskoku wiatru (PWS)
        if let Some((wx_, wy)) = self.ws {
            let (x, y) = (CX + wx_ * px, CY - wy * px);
            for k in 0..3 {
                let rr = (0.35 + k as f32 * 0.28) * px;
                view.arc(x, y, rr, -35.0, 35.0, 4.0, Color32::BLACK);
                view.arc_dashed(x, y, rr, -35.0, 35.0, 4.0, col::RED, 6.0);
            }
        }
        // znacznik kursu i symbol samolotu
        s.line(CX, CY - R - 14.0, CX, CY - R + 6.0, 2.6, col::YELLOW);
        s.line(CX, CY - 16.0, CX, CY + 14.0, 3.0, col::YELLOW);
        s.line(CX - 15.0, CY - 6.0, CX + 15.0, CY - 6.0, 3.0, col::YELLOW);
        s.line(CX - 6.0, CY + 11.0, CX + 6.0, CY + 11.0, 3.0, col::YELLOW);
        // rogi: prędkości, wiatr, punkt trasy
        s.text_halo(10.0, 14.0, "GS", 10.0, col::WHITE, Align2::LEFT_CENTER);
        s.text_halo(28.0, 14.0, format!("{:.0}", self.gs), 14.0, col::GREEN, Align2::LEFT_CENTER);
        s.text_halo(66.0, 14.0, "TAS", 10.0, col::WHITE, Align2::LEFT_CENTER);
        s.text_halo(90.0, 14.0, format!("{:.0}", self.tas), 14.0, col::GREEN, Align2::LEFT_CENTER);
        s.text_halo(10.0, 30.0, format!("{:03}/{:.0}", wrap360(self.wind.0), self.wind.1), 11.0, col::GREEN, Align2::LEFT_CENTER);
        let base = self.base_hdg;
        match to_wpt {
            Some(w) => {
                let dist = ((w.x - v.x).powi(2) + (w.y - v.y).powi(2)).sqrt();
                let brg = (base + (w.x - v.x).atan2(w.y - v.y).to_degrees()).rem_euclid(360.0);
                s.text_halo(W - 52.0, 14.0, w.name, 11.0, col::WHITE, Align2::RIGHT_CENTER);
                s.text_halo(W - 10.0, 14.0, format!("{:03}°", wrap360(brg)), 14.0, col::GREEN, Align2::RIGHT_CENTER);
                s.text_halo(W - 30.0, 30.0, format!("{dist:.0}"), 13.0, col::GREEN, Align2::RIGHT_CENTER);
                s.text_halo(W - 10.0, 30.0, "NM", 9.0, col::CYAN, Align2::RIGHT_CENTER);
                let m = 11.0 * 60.0 + 2.0 + dist / self.gs.max(60.0) * 60.0;
                s.text_halo(W - 10.0, 44.0, format!("{:02}:{:02}", (m / 60.0) as i32 % 24, (m % 60.0) as i32), 12.0, col::GREEN, Align2::RIGHT_CENTER);
            }
            None => {
                s.text_halo(W - 52.0, 14.0, self.target, 11.0, col::WHITE, Align2::RIGHT_CENTER);
                s.text_halo(W - 10.0, 14.0, format!("{:03}°", wrap360(hdg)), 14.0, col::GREEN, Align2::RIGHT_CENTER);
            }
        }
        if let Some(m) = self.mora {
            s.text_halo(10.0, CY - 26.0, "40NM MORA", 10.0, col::MAGENTA, Align2::LEFT_CENTER);
            s.text_halo(10.0, CY - 13.0, m.to_string(), 12.0, col::MAGENTA, Align2::LEFT_CENTER);
        }
        if let Some(vor) = self.vor {
            for (k, (name, dist)) in vor.iter().enumerate() {
                let (x, al) = if k == 0 { (8.0, Align2::LEFT_CENTER) } else { (W - 8.0, Align2::RIGHT_CENTER) };
                s.text_halo(x, H - 30.0, if k == 0 { "VOR1" } else { "VOR2" }, 9.5, col::WHITE, al);
                s.text_halo(x, H - 19.0, name, 9.5, col::WHITE, al);
                s.text_halo(x, H - 8.0, format!("{dist} NM"), 9.5, col::GREEN, al);
            }
        }
        if let Some(o) = self.radar {
            s.text_halo(W - 10.0, CY - 40.0, if o.turb { "WX+T" } else { "WX" }, 11.0, col::GREEN, Align2::RIGHT_CENTER);
            if !o.auto {
                s.text_halo(W - 10.0, CY - 26.0, format!("MAN {}{:.1}°", if o.tilt > 0.0 { "+" } else { "" }, o.tilt), 10.0, col::CYAN, Align2::RIGHT_CENTER);
                if o.gcs {
                    s.text_halo(W - 10.0, CY - 54.0, "GCS", 9.0, col::CYAN, Align2::RIGHT_CENTER);
                }
            }
            if self.vd {
                self.draw_vd(&s, &o);
            }
        }
    }

    fn draw_vd(&self, s: &Scr, o: &Opts) {
        let v = &self.ac;
        let h_max = (v.alt + 8000.0).max(45000.0);
        let range = self.range;
        let vy = |h: f32| VY1 - h.max(0.0) / h_max * (VY1 - VY0);
        let vx = |r: f32| VX0 + r / range * (VX1 - VX0);
        s.line(0.0, H + 2.0, W, H + 2.0, 1.0, col::WHITE.gamma_multiply(0.6));
        s.frame(VX0, VY0, VX1 - VX0, VY1 - VY0, 1.0, col::WHITE);
        for f in [0.0f32, 0.25, 0.5, 0.75, 1.0] {
            if f > 0.0 && f < 1.0 {
                s.dashed(vx(range * f), VY0, vx(range * f), VY1, 0.8, col::WHITE.gamma_multiply(0.6), 3.0, 4.0);
            }
            s.text(vx(range * f), VY0 - 6.0, format!("{:.0}", range * f), 8.5, col::CYAN, Align2::CENTER_CENTER);
        }
        for h in [10000.0f32, 20000.0, 30000.0, 40000.0] {
            if h < h_max {
                s.line(VX0 - 4.0, vy(h), VX0, vy(h), 1.0, col::WHITE);
                s.text(VX0 - 6.0, vy(h), format!("{:.0}", h / 100.0), 8.0, col::WHITE, Align2::RIGHT_CENTER);
            }
        }
        s.text(6.0, VY0 + 6.0, "FL", 8.0, col::WHITE, Align2::LEFT_CENTER);
        s.line(VX0, VY1 - 1.0, VX1, VY1 - 1.0, 3.0, Color32::from_rgb(194, 102, 45));
        let vc = s.clip(VX0, VY0, VX1 - VX0, VY1 - VY0);
        if o.auto {
            vc.line(VX0, vy(v.alt), VX1, vy(v.alt), 1.4, col::GREEN);
            for sg in [1.0f32, -1.0] {
                let h = v.alt + sg * radar::PATH_BAND;
                vc.dashed(VX0, vy(h), VX1, vy(h), 0.8, col::WHITE.gamma_multiply(0.7), 5.0, 4.0);
            }
        } else {
            for (t, w, dash) in [(o.tilt, 1.2, false), (o.tilt + radar::BEAM_HALF, 0.8, true), (o.tilt - radar::BEAM_HALF, 0.8, true)] {
                let pts: Vec<(f32, f32)> = (0..=20).map(|k| {
                    let r = k as f32 / 20.0 * range;
                    (vx(r), vy(radar::beam_center(v.alt, r, t)).clamp(VY0, VY1))
                }).collect();
                if dash {
                    for (i, w2) in pts.windows(2).enumerate() {
                        if i % 2 == 0 {
                            vc.line(w2[0].0, w2[0].1, w2[1].0, w2[1].1, w, col::CYAN);
                        }
                    }
                } else {
                    vc.poly(&pts, w, col::CYAN, false);
                }
            }
        }
        s.fill(&[(VX0 - 2.0, vy(v.alt)), (VX0 - 12.0, vy(v.alt) - 4.0), (VX0 - 12.0, vy(v.alt) + 4.0)], col::YELLOW);
    }
}
