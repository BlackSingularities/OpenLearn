//! Ekrany kokpitu Airbusa A350 (PFD, ND, ECAM) rysowane natywnie w egui. Każdy ekran ma własny układ
//! współrzędnych (np. 360 × 330 jak w samolocie) przeliczany na prostokąt na ekranie – rysunek jest ostry
//! przy każdej wielkości okna. Dok ekranów stoi zawsze w tym samym miejscu sceny: PFD i ND w prawym górnym
//! rogu (przy panelu bocznym), ECAM pod nimi.

pub mod ecam;
pub mod mfd;
pub mod nd;
pub mod pfd;

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Shape, Stroke};

/// Barwy wyświetlaczy Airbusa (jasne kolory na czarnym tle).
pub mod col {
    use eframe::egui::Color32;
    pub const BG: Color32 = Color32::from_rgb(5, 7, 10);
    pub const SKY: Color32 = Color32::from_rgb(47, 143, 214);
    pub const GROUND: Color32 = Color32::from_rgb(138, 74, 28);
    pub const TAPE: Color32 = Color32::from_rgb(91, 99, 108);
    pub const WHITE: Color32 = Color32::from_rgb(242, 244, 246);
    pub const GREEN: Color32 = Color32::from_rgb(62, 227, 107);
    pub const CYAN: Color32 = Color32::from_rgb(56, 214, 238);
    pub const YELLOW: Color32 = Color32::from_rgb(246, 213, 59);
    pub const MAGENTA: Color32 = Color32::from_rgb(255, 79, 216);
    pub const AMBER: Color32 = Color32::from_rgb(255, 176, 0);
    pub const RED: Color32 = Color32::from_rgb(255, 59, 48);
    pub const GREY: Color32 = Color32::from_rgb(120, 128, 138);
}

/// Płótno ekranu: współrzędne wirtualne (piksele ekranu samolotu) → punkty egui.
#[derive(Clone)]
pub struct Scr {
    pub p: Painter,
    pub o: Pos2,
    pub k: f32,
}

impl Scr {
    /// Ekran o wirtualnej szerokości `w` i wysokości `h` w prostokącie `r` (proporcje zachowane, tło i zaokrąglenie).
    pub fn new(p: &Painter, r: Rect, w: f32, h: f32) -> Self {
        let k = (r.width() / w).min(r.height() / h);
        let o = pos2(r.center().x - w * k / 2.0, r.center().y - h * k / 2.0);
        let s = Self { p: p.with_clip_rect(Rect::from_min_size(o, vec2(w * k, h * k))), o, k };
        s.p.rect_filled(Rect::from_min_size(o, vec2(w * k, h * k)), 6.0, col::BG);
        s
    }
    pub fn pt(&self, x: f32, y: f32) -> Pos2 {
        pos2(self.o.x + x * self.k, self.o.y + y * self.k)
    }
    pub fn r(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.pt(x, y), vec2(w * self.k, h * self.k))
    }
    /// To samo płótno przycięte do prostokąta (współrzędne wirtualne).
    pub fn clip(&self, x: f32, y: f32, w: f32, h: f32) -> Scr {
        Scr { p: self.p.with_clip_rect(self.r(x, y, w, h).intersect(self.p.clip_rect())), o: self.o, k: self.k }
    }
    pub fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, c: Color32) {
        self.p.line_segment([self.pt(x1, y1), self.pt(x2, y2)], Stroke::new(w * self.k, c));
    }
    /// Linia przerywana (kreska, przerwa – w pikselach wirtualnych).
    pub fn dashed(&self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, c: Color32, dash: f32, gap: f32) {
        let (dx, dy) = (x2 - x1, y2 - y1);
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-3 {
            return;
        }
        let mut t = 0.0;
        while t < len {
            let t2 = (t + dash).min(len);
            self.line(x1 + dx * t / len, y1 + dy * t / len, x1 + dx * t2 / len, y1 + dy * t2 / len, w, c);
            t += dash + gap;
        }
    }
    pub fn poly(&self, pts: &[(f32, f32)], w: f32, c: Color32, closed: bool) {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.pt(x, y)).collect();
        let s = Stroke::new(w * self.k, c);
        if closed {
            self.p.add(Shape::closed_line(v, s));
        } else {
            self.p.add(Shape::line(v, s));
        }
    }
    /// Wielokąt wypukły wypełniony.
    pub fn fill(&self, pts: &[(f32, f32)], c: Color32) {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.pt(x, y)).collect();
        self.p.add(Shape::convex_polygon(v, c, Stroke::NONE));
    }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color32) {
        self.p.rect_filled(self.r(x, y, w, h), 0.0, c);
    }
    pub fn frame(&self, x: f32, y: f32, w: f32, h: f32, sw: f32, c: Color32) {
        self.p.rect_stroke(self.r(x, y, w, h), 0.0, Stroke::new(sw * self.k, c), egui::StrokeKind::Middle);
    }
    pub fn circle(&self, x: f32, y: f32, r: f32, w: f32, c: Color32) {
        self.p.circle_stroke(self.pt(x, y), r * self.k, Stroke::new(w * self.k, c));
    }
    pub fn disc(&self, x: f32, y: f32, r: f32, c: Color32) {
        self.p.circle_filled(self.pt(x, y), r * self.k, c);
    }
    /// Łuk okręgu: środek, promień, kąty w stopniach (0 – w górę, zgodnie z ruchem wskazówek zegara).
    pub fn arc(&self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, w: f32, c: Color32) {
        let n = (((a1 - a0).abs() / 3.0).ceil() as usize).max(2);
        let pts: Vec<(f32, f32)> = (0..=n)
            .map(|i| {
                let a = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians();
                (cx + r * a.sin(), cy - r * a.cos())
            })
            .collect();
        self.poly(&pts, w, c, false);
    }
    /// Łuk przerywany.
    pub fn arc_dashed(&self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, w: f32, c: Color32, dash_deg: f32) {
        let mut a = a0;
        while a < a1 {
            self.arc(cx, cy, r, a, (a + dash_deg).min(a1), w, c);
            a += dash_deg * 2.2;
        }
    }
    /// Napis czcionką ekranów (wąska, techniczna); `size` w pikselach wirtualnych.
    pub fn text(&self, x: f32, y: f32, s: impl ToString, size: f32, c: Color32, align: Align2) -> Rect {
        self.p.text(self.pt(x, y), align, s.to_string(), FontId::new(size * self.k, FontFamily::Monospace), c)
    }
    /// Napis jak w SVG: `y` to linia bazowa, `anchor` – początek, środek albo koniec (−1, 0, 1).
    pub fn tb(&self, x: f32, y: f32, s: impl ToString, size: f32, c: Color32, anchor: i32) {
        let al = match anchor {
            a if a < 0 => Align2::LEFT_CENTER,
            0 => Align2::CENTER_CENTER,
            _ => Align2::RIGHT_CENTER,
        };
        self.text(x, y - size * 0.36, s, size, c, al);
    }
    /// Prostokąt z zaokrąglonymi narożnikami (wypełnienie i opcjonalna obwódka).
    pub fn rrect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, fill: Color32, stroke: Option<Color32>) {
        let rr = self.r(x, y, w, h);
        self.p.rect_filled(rr, r * self.k, fill);
        if let Some(c) = stroke {
            self.p.rect_stroke(rr, r * self.k, Stroke::new(self.k, c), egui::StrokeKind::Middle);
        }
    }
    /// Pole pod krzywą (dowolny kształt): pionowe paski od krzywej do `bottom`.
    pub fn fill_under(&self, pts: &[(f32, f32)], bottom: f32, c: Color32) {
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            self.fill(&[(a.0, a.1), (b.0, b.1), (b.0, bottom), (a.0, bottom)], c);
        }
    }
    /// Napis z czarną obwódką (na tle obrazu radaru).
    pub fn text_halo(&self, x: f32, y: f32, s: impl ToString, size: f32, c: Color32, align: Align2) {
        let s = s.to_string();
        for (dx, dy) in [(-0.8, 0.0), (0.8, 0.0), (0.0, -0.8), (0.0, 0.8)] {
            self.text(x + dx, y + dy, &s, size, col::BG, align);
        }
        self.text(x, y, s, size, c, align);
    }
}

/// Przycięcie wielokąta do wypukłego wielokąta (Sutherland–Hodgman; oba w tym samym kierunku obiegu).
pub fn clip_convex(poly: &[(f32, f32)], clip: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut out = poly.to_vec();
    let n = clip.len();
    // kierunek obiegu wielokąta przycinającego
    let area: f32 = (0..n).map(|i| {
        let (a, b) = (clip[i], clip[(i + 1) % n]);
        a.0 * b.1 - b.0 * a.1
    }).sum();
    let sgn = if area >= 0.0 { 1.0 } else { -1.0 };
    for i in 0..n {
        let (a, b) = (clip[i], clip[(i + 1) % n]);
        let inside = |p: (f32, f32)| sgn * ((b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)) >= 0.0;
        let inter = |p: (f32, f32), q: (f32, f32)| {
            let (x1, y1, x2, y2) = (p.0, p.1, q.0, q.1);
            let (x3, y3, x4, y4) = (a.0, a.1, b.0, b.1);
            let d = (x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4);
            if d.abs() < 1e-9 {
                return p;
            }
            let t = ((x1 - x3) * (y3 - y4) - (y1 - y3) * (x3 - x4)) / d;
            (x1 + t * (x2 - x1), y1 + t * (y2 - y1))
        };
        let inp = std::mem::take(&mut out);
        if inp.is_empty() {
            break;
        }
        for j in 0..inp.len() {
            let (p, q) = (inp[j], inp[(j + 1) % inp.len()]);
            match (inside(p), inside(q)) {
                (true, true) => out.push(q),
                (true, false) => out.push(inter(p, q)),
                (false, true) => {
                    out.push(inter(p, q));
                    out.push(q);
                }
                _ => {}
            }
        }
    }
    out
}

/// Odcinek przycięty do wypukłego wielokąta (None – w całości poza nim).
pub fn clip_segment(a: (f32, f32), b: (f32, f32), clip: &[(f32, f32)]) -> Option<((f32, f32), (f32, f32))> {
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    let n = clip.len();
    let area: f32 = (0..n).map(|i| {
        let (p, q) = (clip[i], clip[(i + 1) % n]);
        p.0 * q.1 - q.0 * p.1
    }).sum();
    let sgn = if area >= 0.0 { 1.0 } else { -1.0 };
    let d = (b.0 - a.0, b.1 - a.1);
    for i in 0..n {
        let (p, q) = (clip[i], clip[(i + 1) % n]);
        // normalna do wnętrza
        let nrm = (-(q.1 - p.1) * sgn, (q.0 - p.0) * sgn);
        let num = nrm.0 * (a.0 - p.0) + nrm.1 * (a.1 - p.1);
        let den = nrm.0 * d.0 + nrm.1 * d.1;
        if den.abs() < 1e-9 {
            if num < 0.0 {
                return None;
            }
            continue;
        }
        let t = -num / den;
        if den > 0.0 {
            t0 = t0.max(t);
        } else {
            t1 = t1.min(t);
        }
        if t0 > t1 {
            return None;
        }
    }
    Some(((a.0 + d.0 * t0, a.1 + d.1 * t0), (a.0 + d.0 * t1, a.1 + d.1 * t1)))
}

/// Kąt sprowadzony do 0–359.
pub fn wrap360(d: f32) -> i32 {
    (d.round() as i32).rem_euclid(360)
}

/// Dok ekranów w scenie: miejsca na PFD, ND (u góry, obok siebie) i ECAM (pod nimi) przy prawej krawędzi sceny.
pub struct Dock {
    pub pfd: Rect,
    pub nd: Rect,
    pub ecam: Rect,
    /// Lewy dolny róg sceny – panele sterowania (dźwignie, pokrętła).
    pub controls: Pos2,
}

impl Dock {
    pub fn new(scene: Rect, top: f32) -> Self {
        let w = (scene.width() * 0.15).clamp(230.0, 330.0);
        let gap = 8.0;
        let right = scene.right() - 12.0;
        let y0 = scene.top() + top + 10.0;
        let h = w * 330.0 / 360.0;
        let nd = Rect::from_min_size(pos2(right - w, y0), vec2(w, h));
        let pfd = Rect::from_min_size(pos2(right - 2.0 * w - gap, y0), vec2(w, h));
        let ecam = Rect::from_min_size(pos2(right - w, y0 + h + gap), vec2(w, w * 300.0 / 360.0));
        Self { pfd, nd, ecam, controls: pos2(scene.left() + 16.0, scene.bottom() - 40.0) }
    }
}
