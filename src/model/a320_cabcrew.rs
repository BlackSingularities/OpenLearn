//! Stanowiska załogi i zasłony w kabinie A320, rysowane od zera według zdjęć: składane siedzenia z pasami przy drzwiach,
//! panel sterowania kabiną, słuchawka interkomu, uchwyty i zasłony przy przedniej ściance.
//! Rozmiary części i obraz na panelu są poglądowe.

use std::f32::consts::TAU;

use glam::Vec3;

use super::a320::pt;
use super::a320_apu::sweep;
use super::a320_cabfit::{Kit, GALLEY_F, LAV_X};
use super::a320_cabin::{inner, rrect, FLOOR};
use crate::geom::{lin, Mat, Piece};

const CUSHION: Mat = Mat::new(0xb3b6b8, 0.15);
const SHELL: Mat = Mat::new(0xd3d5d6, 0.4);
const TRIM: Mat = Mat::new(0x8d9298, 0.4);
const SEAM: Mat = Mat::new(0x6f747a, 0.25);
const DARK: Mat = Mat::new(0x24272c, 0.3);
const BELT: Mat = Mat::new(0x4c535d, 0.2);
const STEEL: Mat = Mat::new(0xa9aeb4, 0.6);
const WHITE: Mat = Mat::new(0xf1f1ee, 0.5);
const INK: Mat = Mat::new(0x3c4147, 0.2);
const RED: Mat = Mat::new(0xd23a22, 0.4);
const SCREEN: Mat = Mat::emit(0x10263c);
const GREEN_L: Mat = Mat::emit(0x7ed06a);
const AMBER: Mat = Mat::emit(0xffa726);
const CYAN: Mat = Mat::emit(0x8fd4f0);
const CURTAIN: Mat = Mat::new(0x34496b, 0.05);

/// Płaszczyzna zasłon: tuż przed przednią ścianką kabiny.
const CURTAIN_X: f32 = 5.635;

/// Wysokość panelu kabiny (od, do) i środek jego ekranu.
const PANEL_Y: (f32, f32) = (4.89, 5.21);
const PY: f32 = 5.075;

/// Poduszka albo płyta na ścianie prostopadłej do x: lico patrzy w stronę +x.
fn pad(x: f32, z: (f32, f32), y: (f32, f32), t: f32, r: f32) -> Piece {
    let (cz, cy) = (0.5 * (z.0 + z.1), 0.5 * (y.0 + y.1));
    let ring = |d: f32, e: f32| rrect(cz, cy, z.1 - z.0 - e, y.1 - y.0 - e, (r - e * 0.5).max(0.002)).into_iter().map(|(a, b)| pt(x + d, b, a)).collect::<Vec<_>>();
    let e = (t * 0.5).min(r);
    Piece::loft(&[ring(0.0, 0.0), ring(t - e, 0.0), ring(t - 0.3 * e, 0.6 * e), ring(t, 2.0 * e), vec![pt(x + t, cy, cz); 20]], false)
}

/// Brzeg miejsca na ścianie: najmniejsze |z| wykładziny między `y0` i `y1`.
fn edge(x: f32, y0: f32, y1: f32) -> f32 {
    inner(x, y0).min(inner(x, y1)) - 0.06
}

/// Składane siedzenie załogi na ścianie `x` (lico w stronę +x), od |z| = `z0`; gdzie jest miejsce – podwójne.
fn jump_seat(o: &mut Kit, x: f32, z0: f32) {
    let z1 = edge(x, 3.66, 4.86).min(z0 + 0.80);
    let n = if z1 - z0 > 0.66 { 2 } else { 1 };
    let w = (z1 - z0) / n as f32;
    o.add(&pad(x, (z0 - 0.015, z1 + 0.015), (FLOOR + 0.05, 4.875), 0.022, 0.03), TRIM);
    for k in 0..n {
        let (a, b) = (z0 + w * k as f32 + 0.006, z0 + w * (k + 1) as f32 - 0.006);
        let c = 0.5 * (a + b);
        // oparcie, wałek lędźwi i podniesione siedzisko, które samo się składa
        o.add(&pad(x + 0.02, (a, b), (4.50, 4.86), 0.085, 0.055), CUSHION);
        o.add(&pad(x + 0.02, (a, b), (4.27, 4.49), 0.070, 0.045), CUSHION);
        o.add(&pad(x + 0.02, (a, b), (3.64, 4.255), 0.050, 0.014), SHELL);
        o.add(&pad(x + 0.068, (c - 0.045, c + 0.045), (4.165, 4.215), 0.005, 0.004), WHITE);
        o.ink(("PULL DOWN", "PULL DOWN"), 0.0095, INK, |p, q| pt(x + 0.0742, 4.19 + p, c - q));
        // szelki: dwie taśmy przez oparcie, klamra i pas biodrowy
        for s in [-1.0f32, 1.0] {
            let at = |t: f32| c + s * (0.072 - 0.030 * t);
            o.add(&Piece::grid(&lin(0.0, 1.0, 5), &[-0.017, 0.017], |t, d| pt(x + 0.108, 4.845 - 0.375 * t, at(t) + d), None), BELT);
            o.cube((x + 0.112, 4.60, at(0.7)), (0.006, 0.020, 0.021), STEEL);
        }
        o.cube((x + 0.110, 4.455, c), (0.012, 0.026, 0.050), STEEL);
        o.cube((x + 0.123, 4.455, c), (0.002, 0.012, 0.018), RED);
    }
}

/// Panel sterowania kabiną nad siedzeniem: ekran z obrazem drzwi, klawisze, słuchawka na spiralnym przewodzie, uchwyt.
fn attendant_panel(o: &mut Kit, x: f32) {
    let (z0, z1) = (0.915f32, PANEL_Y.1);
    let z1 = edge(x, 4.89, z1).min(1.44);
    o.add(&pad(x, (z0, z1), PANEL_Y, 0.075, 0.020), SHELL);
    let (a, b) = (z0 + 0.075, z1 - 0.025);
    let (c, h) = (0.5 * (a + b), 0.5 * (b - a));
    o.cube((x + 0.076, PY, c), (0.003, 0.108, h), DARK);
    o.cube((x + 0.079, PY, c), (0.001, 0.100, h - 0.008), SCREEN);
    let f = |p: f32, q: f32| pt(x + 0.081, PY + p, c - q);
    o.ink(("CABIN STATUS", "CABIN STATUS"), h * 0.135, CYAN, |p, q| f(p + 0.078, q));
    for (k, (t, m)) in [("DOORS", GREEN_L), ("TEMP 22", GREEN_L), ("LIGHTS", GREEN_L), ("WATER", AMBER)].into_iter().enumerate() {
        let y = 0.042 - 0.034 * k as f32;
        o.ink((t, t), 0.013, WHITE, |p, q| f(p + y, q - h * 0.35));
        o.add(&Piece::grid(&[y - 0.008, y + 0.008], &[h * 0.35, h * 0.75], f, None), m);
    }
    for k in 0..8 {
        o.cube((x + 0.077, PY - 0.131, a + (b - a) * (k as f32 + 0.5) / 8.0), (0.004, 0.009, 0.010), if k == 7 { RED } else { TRIM });
    }
    // słuchawka i przewód
    let hz = z0 + 0.038;
    o.add(&pad(x + 0.074, (hz - 0.024, hz + 0.024), (4.92, 5.17), 0.008, 0.010), TRIM);
    o.add(&sweep(&[pt(x + 0.088, 5.14, hz), pt(x + 0.108, 5.13, hz), pt(x + 0.112, 5.05, hz), pt(x + 0.108, 4.97, hz), pt(x + 0.088, 4.96, hz)], 0.014), DARK);
    for y in [4.965f32, 5.135] {
        o.tube(pt(x + 0.084, y, hz), pt(x + 0.102, y, hz), 0.021, DARK);
    }
    let coil: Vec<Vec3> = (0..=150)
        .map(|i| {
            let t = i as f32 / 150.0;
            let (s, k) = (t * 24.0 * TAU).sin_cos();
            pt(x + 0.122 + 0.010 * k, 4.945 - 0.40 * (t * 1.9).min(1.9 - t * 1.9) / 0.95, hz - 0.018 + 0.080 * t + 0.010 * s)
        })
        .collect();
    o.add(&sweep(&coil, 0.0028), DARK);
    // uchwyt, którego załoga trzyma się przy otwartych drzwiach
    let g = edge(x, 4.89, 5.06) + 0.02;
    if g > z1 + 0.02 {
        o.add(&sweep(&[pt(x, 5.05, g), pt(x + 0.05, 5.04, g), pt(x + 0.055, 4.97, g), pt(x + 0.05, 4.90, g), pt(x, 4.89, g)], 0.011), WHITE);
    }
}

/// Zsunięta i związana zasłona po obu stronach przejścia, z szyną pod sufitem.
fn curtains(o: &mut Kit) {
    let sec = [(5.455f32, 0.030f32, 0.085f32), (5.20, 0.028, 0.072), (4.80, 0.024, 0.048), (4.60, 0.018, 0.026), (4.52, 0.018, 0.026), (4.30, 0.026, 0.046), (3.95, 0.030, 0.060), (3.60, 0.032, 0.066)];
    let rows: Vec<Vec<Vec3>> = sec
        .iter()
        .map(|&(y, rx, rz)| {
            (0..72)
                .map(|i| {
                    let a = i as f32 / 72.0 * TAU;
                    let k = 1.0 + 0.24 * (a * 12.0).cos();
                    pt(CURTAIN_X + rx * k * a.cos(), y, 0.50 - 0.05 * ((y - 4.56).abs() / 0.9).min(1.0) + rz * k * a.sin())
                })
                .collect()
        })
        .collect();
    o.add(&Piece::loft(&rows, true), CURTAIN);
    o.add(&pad(CURTAIN_X + 0.012, (0.470, 0.530), (4.535, 4.585), 0.016, 0.006), SEAM);
    o.tube(pt(CURTAIN_X, 5.467, -0.01), pt(CURTAIN_X, 5.467, 0.62), 0.008, STEEL);
}

pub(super) fn add(o: &mut Kit) {
    curtains(o);
    jump_seat(o, LAV_X.1, 0.52);
    let mut l = Kit { m: &mut *o.m, side: 1, node: 0 };
    jump_seat(&mut l, GALLEY_F, 0.925);
    attendant_panel(&mut l, GALLEY_F);
}

/// Podpisy przedniego stanowiska: siedzenie, szelki, panel, słuchawka, zasłona.
pub fn marks() -> [Vec3; 5] {
    let x = GALLEY_F;
    [pt(x + 0.07, 4.02, 1.22), pt(x + 0.11, 4.66, 1.225), pt(x + 0.08, 5.06, 1.12), pt(x + 0.11, 5.05, 0.953), pt(CURTAIN_X, 4.90, 0.42)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Siedzenia i panel mieszczą się przed wykładziną i mają sensowną szerokość.
    #[test]
    fn crew_places_fit_the_wall() {
        for (x, z0) in [(GALLEY_F, 0.925f32), (LAV_X.1, 0.52)] {
            let w = edge(x, 3.66, 4.86).min(z0 + 0.80) - z0;
            assert!(w > 0.35, "siedzenie {x}: {w}");
        }
        let w = edge(GALLEY_F, PANEL_Y.0, PANEL_Y.1) - 0.915;
        assert!(w > 0.25, "panel {w}");
    }
}
