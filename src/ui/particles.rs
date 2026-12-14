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

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui::{Color32, Pos2};
use glam::{Mat4, Vec3};

use crate::render::streaks::{Batch, SVert};

/// Globalny wyłącznik cząsteczek (ustawienie w górnym pasku): wyłączone – żadna wstęga nie jest rysowana.
static ENABLED: AtomicBool = AtomicBool::new(true);

/// Włącza albo wyłącza rysowanie wszystkich cząsteczek w aplikacji.
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Wstęgi zbierane w bieżącej klatce: zasłaniane przez samolot i rysowane na wierzchu.
#[derive(Default)]
struct Acc {
    occ: Batch,
    top: Batch,
}

thread_local! {
    static CUR: RefCell<Acc> = RefCell::new(Acc::default());
    static READY: RefCell<Batch> = RefCell::new(Batch::default());
    static OCCLUDE: Cell<bool> = const { Cell::new(false) };
    /// Rzut kamery i prostokąt sceny (gęstość cząstek w przewodach liczona na ekranie).
    static CAM: Cell<Option<(Mat4, [f32; 4])>> = const { Cell::new(None) };
}

/// Początek klatki: wstęgi zebrane w poprzedniej klatce przechodzą do renderera, zbieranie zaczyna się od nowa.
/// (Nakładki rysują się po scenie, więc scena tej klatki pokazuje cząsteczki z poprzedniej – kierunek wstęg
/// liczony jest na karcie graficznej z bieżącego rzutu, więc obraz nie odstaje przy ruchu kamery.)
pub fn begin_frame() {
    let acc = CUR.with(|c| std::mem::take(&mut *c.borrow_mut()));
    let Acc { mut occ, top } = acc;
    occ.split = occ.i.len() as u32;
    let base = occ.v.len() as u32;
    occ.v.extend_from_slice(&top.v);
    occ.i.extend(top.i.iter().map(|i| i + base));
    READY.with(|r| *r.borrow_mut() = occ);
}

/// Wstęgi gotowe do narysowania w tej klatce.
pub fn ready() -> Batch {
    READY.with(|r| std::mem::take(&mut *r.borrow_mut()))
}

/// Rzut kamery i prostokąt sceny w punktach egui (x, y, szerokość, wysokość).
pub fn set_camera(view_proj: Mat4, rect: [f32; 4]) {
    CAM.with(|c| c.set(Some((view_proj, rect))));
}

/// Punkt świata na ekranie (None – za kamerą albo kamera nieustawiona).
pub fn project(p: Vec3) -> Option<Pos2> {
    let (vp, r) = CAM.with(|c| c.get())?;
    let c = vp * p.extend(1.0);
    if c.w <= 0.01 {
        return None;
    }
    let n = c.truncate() / c.w;
    Some(Pos2::new(r[0] + (n.x * 0.5 + 0.5) * r[2], r[1] + (0.5 - n.y * 0.5) * r[3]))
}

/// Dopóki żyje zwrócona wartość, wstęgi są zasłaniane przez samolot (opływ wokół skrzydła i kadłuba);
/// domyślnie leżą na wierzchu (przepływy w przewodach i w silniku, widoczne przez poszycie).
#[must_use]
pub struct Occlude(bool);

pub fn occlude() -> Occlude {
    Occlude(OCCLUDE.with(|o| o.replace(true)))
}

/// Rysowanie na wierzchu (bez zasłaniania przez model) do końca zakresu – np. przewód ukryty w skrzydle
/// albo pod podłogą, pokazany „na prześwietleniu”.
pub fn xray() -> Occlude {
    Occlude(OCCLUDE.with(|o| o.replace(false)))
}

impl Drop for Occlude {
    fn drop(&mut self) {
        OCCLUDE.with(|o| o.set(self.0));
    }
}

fn with_batch(f: impl FnOnce(&mut Batch)) {
    let occ = OCCLUDE.with(|o| o.get());
    CUR.with(|c| {
        let mut c = c.borrow_mut();
        f(if occ { &mut c.occ } else { &mut c.top })
    });
}

fn rgba(c: Color32, alpha: f32) -> [u8; 4] {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    [r, g, b, (a as f32 * alpha).clamp(0.0, 255.0) as u8]
}

/// Styczna łamanej w punkcie `k` (kierunek wstęgi na ekranie liczy karta graficzna).
fn tangent(pts: &[Vec3], k: usize) -> Vec3 {
    let n = pts.len();
    if k == 0 {
        pts[1] - pts[0]
    } else if k == n - 1 {
        pts[k] - pts[k - 1]
    } else {
        (pts[k + 1] - pts[k - 1]) * 0.5
    }
}

/// Pasek wzdłuż łamanej: `w(k)` – grubość (punkty egui), `c(k)` – kolor w punkcie `k`.
fn strip(b: &mut Batch, pts: &[Vec3], w: impl Fn(usize) -> f32, c: impl Fn(usize) -> [u8; 4]) {
    let base = b.v.len() as u32;
    for (k, &p) in pts.iter().enumerate() {
        let nb = (p - tangent(pts, k)).to_array();
        let (width, color) = (w(k), c(k));
        for x in [-1.0f32, 1.0] {
            b.v.push(SVert { pos: p.to_array(), nb, q: [x, 0.0], width, color });
        }
    }
    for k in 0..pts.len() as u32 - 1 {
        let i = base + 2 * k;
        b.i.extend_from_slice(&[i, i + 1, i + 2, i + 1, i + 3, i + 2]);
    }
}

/// Wstęga od ogona (pierwszy punkt) do głowy (ostatni), punkty w układzie świata: ogon cienki
/// i przezroczysty, głowa jasna i okrągła.
pub fn ribbon(pts: &[Vec3], color: Color32, width: f32, fade: f32) {
    let n = pts.len();
    if n < 2 || fade <= 0.01 || !enabled() {
        return;
    }
    let head_c = rgba(color.lerp_to_gamma(Color32::WHITE, 0.35), fade);
    with_batch(|b| {
        let last = (n - 1) as f32;
        strip(
            b,
            pts,
            |k| width * (0.35 + 0.65 * k as f32 / last),
            |k| {
                let a = k as f32 / last;
                rgba(color, fade * (0.15 + 0.85 * a * a))
            },
        );
        // głowa: okrągła plamka ustawiona wzdłuż wstęgi
        let p = pts[n - 1];
        let nb = (p - tangent(pts, n - 1)).to_array();
        let base = b.v.len() as u32;
        for q in [[-1.0f32, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
            b.v.push(SVert { pos: p.to_array(), nb, q, width: width * 1.24, color: head_c });
        }
        b.i.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    });
}

/// Linia o stałej grubości i kolorze (np. słaba linia prowadząca przewodu, obrys przekroju), punkty w układzie
/// świata. Rysowana zawsze (także przy wyłączonych cząsteczkach).
pub fn line(pts: &[Vec3], color: Color32, width: f32) {
    if pts.len() < 2 {
        return;
    }
    let c = rgba(color, 1.0);
    with_batch(|b| strip(b, pts, |_| width, |_| c));
}

/// Trójkąty w układzie świata (np. pole ciśnienia albo ścianka przekroju) – rysowane w scenie razem
/// z cząsteczkami, więc zasłania je samolot i same zasłaniają to, co leży za nimi. Rysowane zawsze
/// (także przy wyłączonych cząsteczkach).
pub fn mesh(verts: &[(Vec3, Color32)], idx: &[u32]) {
    if idx.is_empty() {
        return;
    }
    with_batch(|b| {
        let base = b.v.len() as u32;
        b.v.extend(verts.iter().map(|&(p, c)| SVert { pos: p.to_array(), nb: p.to_array(), q: [0.0; 2], width: 0.0, color: rgba(c, 1.0) }));
        b.i.extend(idx.iter().map(|i| i + base));
    });
}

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

/// Cząstki płynące po torach: `count` wstęg rozłożonych po wszystkich torach, przesuwających się z prędkością
/// `look.speed`; tory w układzie `m` (np. samolotu; świat – `Mat4::IDENTITY`).
pub fn along(m: Mat4, paths: &[Vec<Vec3>], count: usize, look: Look, time: f32) {
    if paths.is_empty() || !enabled() {
        return;
    }
    let tracks: Vec<Track> = paths.iter().map(|q| Track::new(q)).collect();
    let mut pts = [Vec3::ZERO; 6];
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
        for (j, q) in pts.iter_mut().enumerate() {
            *q = m.transform_point3(tr.at(d - trail * (1.0 - j as f32 / 5.0)));
        }
        ribbon(&pts, look.color, look.width, fade);
    }
}

/// Cząstki płynące po torach ze zmienną prędkością: `speeds[k][i]` – prędkość w i-tym punkcie k-tego toru
/// (mnożnik `look.speed`). Gdzie szybciej, tam cząstki przyspieszają, a ich smugi się wydłużają (stały czas
/// naświetlania); tory w układzie `m`.
pub fn along_v(m: Mat4, paths: &[Vec<Vec3>], speeds: &[Vec<f32>], count: usize, look: Look, time: f32) {
    if paths.is_empty() || !enabled() {
        return;
    }
    // dla każdego toru: czas przelotu narastający od początku
    let tabs: Vec<Vec<f32>> = paths
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let sp = speeds.get(k);
            let v = |i: usize| sp.and_then(|s| s.get(i)).copied().unwrap_or(1.0).max(0.05) * look.speed;
            let mut t = vec![0.0f32];
            for i in 1..p.len() {
                t.push(t[i - 1] + (p[i] - p[i - 1]).length() / ((v(i - 1) + v(i)) * 0.5));
            }
            t
        })
        .collect();
    let at = |k: usize, tau: f32| -> Vec3 {
        let (t, p) = (&tabs[k], &paths[k]);
        let i = t.partition_point(|&x| x < tau).clamp(1, p.len() - 1);
        let u = ((tau - t[i - 1]) / (t[i] - t[i - 1]).max(1e-6)).clamp(0.0, 1.0);
        p[i - 1].lerp(p[i], u)
    };
    let mut pts = [Vec3::ZERO; 6];
    let tail = look.trail / look.speed.max(1e-3);
    for i in 0..count {
        let k = i % paths.len();
        if paths[k].len() < 2 {
            continue;
        }
        let total = *tabs[k].last().unwrap_or(&0.0);
        if total < 1e-3 {
            continue;
        }
        let h = (i as f32 * 0.618_034 + k as f32 * 0.137).fract();
        let ph = (time / total + h).fract();
        let tau = ph * total;
        let fade = (ph * 8.0).min(1.0) * ((1.0 - ph) * 8.0).min(1.0);
        let tl = tail.min(tau);
        for (j, q) in pts.iter_mut().enumerate() {
            *q = m.transform_point3(at(k, tau - tl * (1.0 - j as f32 / 5.0)));
        }
        ribbon(&pts, look.color, look.width, fade);
    }
}

/// Przewód z płynącymi cząstkami (punkty w układzie `m`): słaba linia prowadząca i wstęgi co ok. 30 px ekranu.
/// `bright` – bieżący etap (wyraźny), inaczej przygaszony.
pub fn pipe(m: Mat4, path: &[Vec3], color: Color32, bright: bool, speed: f32, time: f32) {
    if path.len() < 2 || !enabled() {
        return;
    }
    let world: Vec<Vec3> = path.iter().map(|q| m.transform_point3(*q)).collect();
    let a = if bright { 1.0 } else { 0.4 };
    line(&world, color.gamma_multiply(0.32 * a), if bright { 2.4 } else { 1.6 });
    // gęstość cząstek wg długości przewodu na ekranie (ok. jedna na 30 px), ogon na ok. 60% odstępu
    let scr: Vec<Pos2> = world.iter().filter_map(|q| project(*q)).collect();
    let screen: f32 = scr.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let len = Track::new(path).len();
    let n = ((screen / 30.0) as usize).clamp(4, 80);
    let look = Look::new(color.gamma_multiply(a), if bright { 3.4 } else { 2.2 }, speed, len / n as f32 * 0.6);
    along(m, &[path.to_vec()], n, look, time);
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

    /// Rysuje rój: `pos(d, s)` – punkt toru cząstki w miejscu `s` (układ `m`), `look(d)` – wygląd (`None` –
    /// niewidoczna), `end(d)` – koniec jej drogi (do wygaszania).
    pub fn draw(&self, m: Mat4, pos: impl Fn(&Dot, f32) -> Vec3, look: impl Fn(&Dot) -> Option<DotLook>, end: impl Fn(&Dot) -> f32) {
        if !enabled() {
            return;
        }
        let mut pts = [Vec3::ZERO; 6];
        for d in &self.dots {
            let Some(l) = look(d) else { continue };
            let fade = self.fade(d, end(d));
            if fade < 0.01 {
                continue;
            }
            let tail = l.tail.min(d.s - self.span.start).max(0.0);
            for (j, q) in pts.iter_mut().enumerate() {
                *q = m.transform_point3(pos(d, d.s - tail * (1.0 - j as f32 / 5.0)));
            }
            ribbon(&pts, l.color, l.width, fade);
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

    /// Rysuje ślady cząstek: `to_world(m, (x, y))` – punkt śladu w układzie świata, `fade(m)` – jasność
    /// (np. przy brzegach pola).
    pub fn draw(&self, to_world: impl Fn(&Mote, (f32, f32)) -> Vec3, color: Color32, width: f32, fade: impl Fn(&Mote) -> f32) {
        if !enabled() {
            return;
        }
        let mut pts = Vec::with_capacity(32);
        for m in &self.motes {
            pts.clear();
            pts.extend(m.trail.iter().map(|&q| to_world(m, q)));
            ribbon(&pts, color, width, fade(m));
        }
    }
}
