//! Wspólny model cząsteczek dla wszystkich wizualizacji (jak `lib/streaks` w dawnej wersji): każda cząstka
//! to wstęga z jasną głową i zanikającym ogonem, wygięta razem z torem, po którym płynie.
//!
//! Trzy źródła ruchu, jeden wygląd:
//! - [`along`] – cząstki płynące po zadanych torach (smugi wiatru, wiry, opływ za spojlerami, linie prądu),
//! - [`pipe`] – przewód z płynącymi cząstkami (prąd, dane z czujników, powietrze w instalacjach, woda),
//! - [`ribbon`] – wstęga z gotowych punktów, np. ślad cząstki unoszonej w polu prędkości (opływ profilu,
//!   strumień w silniku).

use eframe::egui::{Color32, Painter, Pos2, Shape, Stroke};
use glam::Vec3;

/// Tor cząstek: łamana w przestrzeni z długościami narastającymi.
pub struct Track<'a> {
    pts: &'a [Vec3],
    cum: Vec<f32>,
}

impl<'a> Track<'a> {
    pub fn new(pts: &'a [Vec3]) -> Self {
        let mut cum = Vec::with_capacity(pts.len());
        let mut acc = 0.0;
        cum.push(0.0);
        for w in pts.windows(2) {
            acc += (w[1] - w[0]).length();
            cum.push(acc);
        }
        Self { pts, cum }
    }
    pub fn len(&self) -> f32 {
        *self.cum.last().unwrap_or(&0.0)
    }
    /// Punkt w odległości `d` od początku toru.
    pub fn at(&self, d: f32) -> Vec3 {
        if self.pts.len() < 2 {
            return self.pts.first().copied().unwrap_or(Vec3::ZERO);
        }
        let i = self.cum.partition_point(|&c| c < d).clamp(1, self.pts.len() - 1);
        let (a, b) = (self.cum[i - 1], self.cum[i]);
        self.pts[i - 1].lerp(self.pts[i], ((d - a) / (b - a).max(1e-5)).clamp(0.0, 1.0))
    }
}

/// Wygląd cząstek: kolor, grubość wstęgi (px), prędkość (m/s), długość ogona (m).
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub color: Color32,
    pub width: f32,
    pub speed: f32,
    pub trail: f32,
}

impl Look {
    pub const fn new(color: Color32, width: f32, speed: f32, trail: f32) -> Self {
        Self { color, width, speed, trail }
    }
}

/// Wstęga od ogona (pierwszy punkt) do głowy (ostatni): ogon cienki i przezroczysty, głowa jasna.
pub fn ribbon(p: &Painter, pts: &[Pos2], color: Color32, width: f32, fade: f32) {
    let n = pts.len();
    if n < 2 || fade <= 0.01 {
        return;
    }
    for (k, w) in pts.windows(2).enumerate() {
        let a = (k + 1) as f32 / (n - 1) as f32;
        p.line_segment([w[0], w[1]], Stroke::new(width * (0.35 + 0.65 * a), color.gamma_multiply(fade * (0.15 + 0.85 * a * a))));
    }
    let head = pts[n - 1];
    p.circle_filled(head, width * 0.62, color.lerp_to_gamma(Color32::WHITE, 0.35).gamma_multiply(fade));
}

/// Cząstki płynące po torach: `count` wstęg rozłożonych po wszystkich torach, przesuwających się z prędkością
/// `look.speed`; `proj` rzutuje punkt toru na ekran (z układu samolotu albo świata).
pub fn along(p: &Painter, proj: &dyn Fn(Vec3) -> Option<Pos2>, paths: &[Vec<Vec3>], count: usize, look: Look, time: f32) {
    if paths.is_empty() {
        return;
    }
    let tracks: Vec<Track> = paths.iter().map(|q| Track::new(q)).collect();
    for i in 0..count {
        let k = i % tracks.len();
        let tr = &tracks[k];
        let len = tr.len();
        if len < 0.01 {
            continue;
        }
        let h = (i as f32 * 0.618_034 + k as f32 * 0.137).fract();
        let ph = (time * look.speed / len + h).fract();
        let d = ph * len;
        // wstęga gaśnie przy wejściu na tor i przy jego końcu
        let fade = (ph * 8.0).min(1.0) * ((1.0 - ph) * 8.0).min(1.0);
        let trail = look.trail.min(d);
        let pts: Vec<Pos2> = (0..6).filter_map(|j| proj(tr.at(d - trail * (1.0 - j as f32 / 5.0)))).collect();
        ribbon(p, &pts, look.color, look.width, fade);
    }
}

/// Przewód z płynącymi cząstkami: słaba linia prowadząca i wstęgi co ok. `spacing` m. `bright` – bieżący
/// etap (wyraźny), inaczej przygaszony. Cały przewód musi być widoczny, inaczej nie jest rysowany.
pub fn pipe(p: &Painter, proj: &dyn Fn(Vec3) -> Option<Pos2>, path: &[Vec3], color: Color32, bright: bool, speed: f32, time: f32) {
    let pts: Vec<Pos2> = path.iter().filter_map(|q| proj(*q)).collect();
    if pts.len() != path.len() || pts.len() < 2 {
        return;
    }
    let a = if bright { 1.0 } else { 0.4 };
    // gęstość cząstek wg długości przewodu na ekranie (ok. jedna na 30 px), ogon na ok. 60% odstępu
    let screen: f32 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    p.add(Shape::line(pts, Stroke::new(if bright { 2.4_f32 } else { 1.6 }, color.gamma_multiply(0.32 * a))));
    let len = Track::new(path).len();
    let n = ((screen / 30.0) as usize).clamp(4, 80);
    let look = Look::new(color.gamma_multiply(a), if bright { 3.4 } else { 2.2 }, speed, len / n as f32 * 0.6);
    along(p, proj, &[path.to_vec()], n, look, time);
}
