//! Wspólny model cząsteczek dla wszystkich wizualizacji (jak `lib/streaks` w dawnej wersji): każda cząstka
//! to wstęga z jasną głową i zanikającym ogonem, wygięta razem z torem, po którym płynie.
//!
//! Pięć źródeł ruchu, jeden wygląd:
//! - [`Drift`] – rój cząstek swobodnych w polu prędkości (2D, np. opływ profilu), każda ze śladem ostatnich
//!   położeń; pole, miejsce narodzin i wygaszanie podaje użytkownik,
//! - [`Swarm`] – rój cząstek ze stanem, konfigurowany zakresem ([`Span`]: skąd wylatują, dokąd lecą, jak
//!   pojawiają się i gasną) oraz funkcjami prędkości, toru i wyglądu (strumień przez silnik od powietrza daleko
//!   przed wlotem do strugi daleko za dyszą, wydech, opływ),
//! - [`along`] – cząstki płynące po zadanych torach (smugi wiatru, wiry, opływ za spojlerami, linie prądu),
//! - [`pipe`] – przewód z płynącymi cząstkami (prąd, dane z czujników, powietrze w instalacjach, woda),
//! - [`ribbon`] – wstęga z gotowych punktów, np. ślad cząstki unoszonej w polu prędkości (opływ profilu,
//!   strumień w silniku).

use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui::{Color32, Painter, Pos2, Shape, Stroke};

/// Globalny wyłącznik cząsteczek (ustawienie w górnym pasku): wyłączone – żadna wstęga nie jest rysowana.
static ENABLED: AtomicBool = AtomicBool::new(true);

/// Włącza albo wyłącza rysowanie wszystkich cząsteczek w aplikacji.
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}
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
    if n < 2 || fade <= 0.01 || !ENABLED.load(Ordering::Relaxed) {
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

/// Cząstka roju: położenie `s` wzdłuż strumienia (jednostki dowolne, jak w funkcjach roju), rodzaj `kind`
/// (np. strumień gorący i zimny) i dwie stałe liczby losowe 0–1 (`a`, `b`) do rozrzutu w przekroju strumienia.
#[derive(Clone, Copy, Debug)]
pub struct Dot {
    pub s: f32,
    pub kind: u8,
    pub a: f32,
    pub b: f32,
}

/// Zakres roju: cząstki rodzą się przy `start` i giną przy `end` (albo wcześniej – przy końcu podanym w kroku);
/// na pierwszych `fade_in` i ostatnich `fade_out` jednostkach drogi pojawiają się i gasną płynnie.
#[derive(Clone, Copy, Debug, Default)]
pub struct Span {
    pub start: f32,
    pub end: f32,
    pub fade_in: f32,
    pub fade_out: f32,
}

/// Wygląd jednej cząstki roju: kolor, grubość wstęgi (px), długość ogona (w jednostkach `s`).
#[derive(Clone, Copy, Debug)]
pub struct DotLook {
    pub color: Color32,
    pub width: f32,
    pub tail: f32,
}

/// Rój cząstek ze stanem – wspólny dla wszystkich strumieni: ruch daje [`Swarm::step`] (prędkość w miejscu
/// cząstki), kształt toru i wygląd – [`Swarm::draw`].
#[derive(Clone, Debug, Default)]
pub struct Swarm {
    pub dots: Vec<Dot>,
    pub span: Span,
}

impl Swarm {
    /// `n` cząstek rozłożonych równomiernie po całym zakresie; `kind(i)` – rodzaj i-tej.
    pub fn new(n: usize, span: Span, kind: impl Fn(usize) -> u8) -> Self {
        let dots = (0..n)
            .map(|i| {
                let h = (i as f32 * 0.618_034).fract();
                // ciąg R2 (niska rozbieżność): cząstki rozłożone równo w przekroju, bez pasm i wzorów
                Dot { s: span.start + h * (span.end - span.start), kind: kind(i), a: (0.5 + i as f32 * 0.754_877_7).fract(), b: (0.5 + i as f32 * 0.569_840_3).fract() }
            })
            .collect();
        Self { dots, span }
    }

    /// Krok ruchu: `speed(d)` – prędkość w miejscu cząstki (jednostki `s` na sekundę), `end(d)` – gdzie ginie
    /// (najdalej `span.end`). Zginęła – rodzi się na nowo przy `start` (z małym rozrzutem, żeby nie leciały falą)
    /// w innym miejscu przekroju, więc tory się nie powtarzają.
    pub fn step(&mut self, dt: f32, speed: impl Fn(&Dot) -> f32, end: impl Fn(&Dot) -> f32) {
        let sp = self.span;
        for d in &mut self.dots {
            d.s += speed(d) * dt;
            if d.s > end(d).min(sp.end) {
                d.s = sp.start + (d.a * 97.0 + d.b * 13.0).fract() * sp.fade_in * 0.5;
                d.a = (d.a + 0.618_034 + d.b * 0.1).fract();
                d.b = (d.b + 0.754_877_7).fract();
            }
        }
    }

    /// Jasność cząstki przy wejściu na zakres i przy końcu (`end` – koniec tej cząstki).
    pub fn fade(&self, d: &Dot, end: f32) -> f32 {
        let sp = self.span;
        let a = ((d.s - sp.start) / sp.fade_in.max(1e-3)).clamp(0.0, 1.0);
        let b = ((end.min(sp.end) - d.s) / sp.fade_out.max(1e-3)).clamp(0.0, 1.0);
        a * a * (3.0 - 2.0 * a) * b * b * (3.0 - 2.0 * b)
    }

    /// Rysuje rój: `pos(d, s)` – punkt toru cząstki w miejscu `s`, `look(d)` – wygląd (`None` – niewidoczna),
    /// `end(d)` – koniec jej drogi (do wygaszania), `proj` – rzut na ekran.
    pub fn draw(&self, p: &Painter, proj: &dyn Fn(Vec3) -> Option<Pos2>, pos: impl Fn(&Dot, f32) -> Vec3, look: impl Fn(&Dot) -> Option<DotLook>, end: impl Fn(&Dot) -> f32) {
        for d in &self.dots {
            let Some(l) = look(d) else { continue };
            let fade = self.fade(d, end(d));
            if fade < 0.01 {
                continue;
            }
            let tail = l.tail.min(d.s - self.span.start).max(0.0);
            let pts: Vec<Pos2> = (0..6).filter_map(|j| proj(pos(d, d.s - tail * (1.0 - j as f32 / 5.0)))).collect();
            ribbon(p, &pts, l.color, l.width, fade);
        }
    }
}

/// Prosty generator liczb losowych (powtarzalny – ten sam rój przy każdym uruchomieniu).
#[derive(Clone, Copy, Debug, Default)]
pub struct Rng(pub u32);

impl Rng {
    /// Liczba z przedziału 0–1.
    pub fn next(&mut self) -> f32 {
        self.0 = ((self.0.max(1) as u64 * 16807) % 2147483647) as u32;
        self.0 as f32 / 2147483647.0
    }
}

/// Cząstka swobodna: położenie w płaszczyźnie pola (x, y), stała współrzędna z (np. płaszczyzna rysowania)
/// i ślad ostatnich położeń (od najstarszego).
#[derive(Clone, Debug, Default)]
pub struct Mote {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub trail: Vec<(f32, f32)>,
}

/// Rój cząstek swobodnych w polu prędkości – wspólny dla opływów: [`Drift::step`] przesuwa je krokiem pola,
/// zapisuje ślad i odradza te, które zginęły albo wyleciały z pola; [`Drift::draw`] rysuje ślady jako wstęgi.
#[derive(Clone, Debug, Default)]
pub struct Drift {
    pub motes: Vec<Mote>,
    pub rng: Rng,
}

impl Drift {
    /// Usuwa wszystkie cząstki (np. po zmianie pola – rój zapełni się na nowo w całym polu).
    pub fn clear(&mut self) {
        self.motes.clear();
    }

    /// Krok roju: dopełnia do `count` cząstek (`spawn(rng, true)` – w dowolnym miejscu pola), każdą przesuwa
    /// `adv(x, y)` (zwraca `true`, gdy cząstka zginęła, np. weszła w profil); zginęła albo `gone(m)` – rodzi się
    /// na nowo (`spawn(rng, false)` – na wlocie pola), inaczej do śladu dochodzi punkt (najwyżej `trail` punktów).
    pub fn step(&mut self, count: usize, trail: usize, spawn: impl Fn(&mut Rng, bool) -> Mote, adv: impl Fn(&mut f32, &mut f32) -> bool, gone: impl Fn(&Mote) -> bool) {
        while self.motes.len() < count {
            let m = spawn(&mut self.rng, true);
            self.motes.push(m);
        }
        for i in 0..self.motes.len() {
            let mut m = std::mem::take(&mut self.motes[i]);
            let dead = adv(&mut m.x, &mut m.y);
            if dead || gone(&m) {
                m = spawn(&mut self.rng, false);
            } else {
                m.trail.push((m.x, m.y));
                if m.trail.len() > trail {
                    m.trail.remove(0);
                }
            }
            self.motes[i] = m;
        }
    }

    /// Rysuje ślady cząstek: `proj(m, (x, y))` – punkt śladu na ekranie, `fade(m)` – jasność (np. przy brzegach pola).
    pub fn draw(&self, p: &Painter, proj: impl Fn(&Mote, (f32, f32)) -> Option<Pos2>, color: Color32, width: f32, fade: impl Fn(&Mote) -> f32) {
        for m in &self.motes {
            let pts: Vec<Pos2> = m.trail.iter().filter_map(|&q| proj(m, q)).collect();
            ribbon(p, &pts, color, width, fade(m));
        }
    }
}
