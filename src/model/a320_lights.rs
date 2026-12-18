//! Światła zewnętrzne A320 i APU w stożku ogonowym.
//!
//! Światła (według rysunku świateł zewnętrznych w dokumentacji Airbusa): pozycyjne – czerwone na lewym końcu
//! skrzydła, zielone na prawym, białe na stożku ogonowym; stroboskopy na końcach skrzydeł i na ogonie;
//! dwa czerwone beacony (na grzbiecie i pod brzuchem – położenie z własnego modelu autora); chowane światła
//! lądowania pod skrzydłami; światło kołowania, startu i zjazdu z pasa na goleni przedniej; logo
//! na stateczniku poziomym (oświetla statecznik pionowy); reflektory krawędzi natarcia na kadłubie.
//!
//! APU (Honeywell 131-9A): silnik pomocniczy w stożku ogonowym, wlot powietrza z klapą na prawej burcie,
//! wylot spalin na końcu stożka.

use glam::{Mat4, Vec3};

use super::a320::{fus_row, htp_pt, hinge, node, pt, wing_le, wing_pt, wing_te, Light, Part, PlaneState, WING_LE_Y, WING_TE_Y, WING_TIP};
use super::a320_gear::{nose_leg_point, N_NOSE};
use super::a320_skin::{at_angle, at_height};
use crate::geom::{lerp_table, Mat, MeshBuilder, Piece};

/// Węzły świateł (włączone – macierz świata albo golenia, wyłączone – zerowa skala).
pub const N_NAV: u32 = 80;
pub const N_BEACON: u32 = 81;
pub const N_STROBE: u32 = 82;
pub const N_LANDING: u32 = 83;
pub const N_TAXI: u32 = 84;
pub const N_TURNOFF: u32 = 85;
pub const N_LOGO: u32 = 86;
pub const N_WING: u32 = 87;
/// Pozycyjne zielone i białe (czerwone – `N_NAV`), żeby pokazać tylko sektor widziany przez obserwatora.
pub const N_NAV_G: u32 = 88;
pub const N_NAV_W: u32 = 89;
/// Klapa wlotu APU i płomień/żar wylotu APU (widoczny, gdy pracuje).
pub const N_APU_DOOR: u32 = 90;
pub const N_APU_RUN: u32 = 91;

const RED: [u8; 3] = [255, 40, 30];
const GREEN: [u8; 3] = [40, 255, 110];
const WHITE: [u8; 3] = [255, 244, 225];

fn emit(rgb: [u8; 3]) -> Mat {
    Mat::emit(((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | rgb[2] as u32)
}

/// Koniec skrzydła (przód wingtip fence), wysokość cięciwy – układ programu, lewe skrzydło.
fn tip_front() -> Vec3 {
    let z = WING_TIP + 0.06;
    pt(wing_le(WING_TIP) + 0.05, 0.5 * (lerp_table(&WING_LE_Y, WING_TIP) + lerp_table(&WING_TE_Y, WING_TIP)), z)
}
fn tip_aft() -> Vec3 {
    let z = WING_TIP + 0.06;
    pt(wing_te(WING_TIP) + 0.08, lerp_table(&WING_TE_Y, WING_TIP) + 0.05, z)
}
fn tail_tip() -> Vec3 {
    let r = fus_row(37.25);
    pt(37.32, r[3], 0.0)
}
pub fn beacons() -> [(Vec3, Vec3); 2] {
    let top = fus_row(15.0)[0];
    [(pt(15.0, top + 0.04, 0.0), Vec3::Y), (pt(15.0, 1.747 - 0.04, 0.0), -Vec3::Y)]
}
/// Światło lądowania lewe: pod skrzydłem przy kadłubie (wysuwane w dół).
fn landing() -> Vec3 {
    let z = 3.3;
    wing_pt(z, 0.12, false) - Vec3::Y * 0.03
}
fn logo() -> Vec3 {
    htp_pt(2.4, 0.78, 1.0) + Vec3::Y * 0.02
}
pub fn wing_scan() -> (Vec3, Vec3) {
    at_height(12.6, 4.25)
}

pub fn add(mesh: &mut MeshBuilder, lamps: &mut Vec<(Vec3, [u8; 3], u32)>, lights: &mut Vec<Light>) {
    let part = Part::Lights.id();
    let mz = Vec3::new(1.0, 1.0, -1.0);
    let mut lens = |mesh: &mut MeshBuilder, c: Vec3, r: f32, rgb: [u8; 3], n: u32| {
        mesh.add(&Piece::sphere(c, r, 8), emit(rgb), part | node::bits(n));
        lamps.push((c, rgb, n));
    };
    // pozycyjne i stroboskopy na końcach skrzydeł, na ogonie
    lens(mesh, tip_front(), 0.06, RED, N_NAV);
    lens(mesh, tip_front() * mz, 0.06, GREEN, N_NAV_G);
    lens(mesh, tail_tip() + Vec3::Y * 0.12, 0.05, WHITE, N_NAV_W);
    for c in [tip_aft(), tip_aft() * mz, tail_tip() - Vec3::Y * 0.12] {
        lens(mesh, c, 0.05, [250, 252, 255], N_STROBE);
    }
    for (c, n) in beacons() {
        lens(mesh, c + n * 0.06, 0.08, RED, N_BEACON);
        // osłona beaconu (czerwone szkło)
        mesh.add(&Piece::cylinder(c + n * 0.03, Vec3::Y, 0.1, 0.06, 16), Mat::new(0x6a1410, 0.8), part);
    }
    for s in [mz, Vec3::ONE] {
        lens(mesh, landing() * s, 0.09, WHITE, N_LANDING);
        mesh.add(&Piece::cylinder(landing() * s + Vec3::Y * 0.04, Vec3::Y, 0.14, 0.05, 16), Mat::new(0x3a3d42, 0.5), part);
        lens(mesh, logo() * s, 0.05, WHITE, N_LOGO);
        let (w, n) = wing_scan();
        lens(mesh, w * s + n * s * 0.03, 0.05, WHITE, N_WING);
    }
    // na goleni przedniej: kołowanie i start (przód), zjazd z pasa (na boki)
    let taxi = nose_leg_point(0.45) - Vec3::X * 0.13;
    lens(mesh, taxi, 0.06, WHITE, N_TAXI);
    for s in [1.0f32, -1.0] {
        lens(mesh, taxi + Vec3::new(0.02, 0.12, 0.09 * s), 0.05, WHITE, N_TURNOFF);
    }

    // źródła światła sceny
    let point = |pos: Vec3, rgb: [f32; 3], power: f32, range: f32, n: u32| Light { pos, dir: Vec3::Y, rgb, power, cone: 0.0, range, node: n };
    let spot = |pos: Vec3, dir: Vec3, cone: f32, power: f32, range: f32, n: u32| Light { pos, dir: dir.normalize(), rgb: [1.0, 0.95, 0.84], power, cone, range, node: n };
    lights.push(point(tip_front() + Vec3::new(-0.1, 0.0, 0.05), [1.0, 0.15, 0.1], 0.25, 8.0, N_NAV));
    lights.push(point(tip_front() * mz + Vec3::new(-0.1, 0.0, -0.05), [0.15, 1.0, 0.4], 0.25, 8.0, N_NAV_G));
    lights.push(point(tail_tip() + Vec3::new(0.25, 0.1, 0.0), [1.0, 1.0, 1.0], 0.6, 8.0, N_NAV_W));
    for c in [tip_aft(), tip_aft() * mz, tail_tip()] {
        lights.push(point(c + Vec3::X * 0.15, [0.95, 0.97, 1.0], 20.0, 50.0, N_STROBE));
    }
    for (c, n) in beacons() {
        lights.push(point(c + n * 0.25, [1.0, 0.1, 0.05], 6.0, 25.0, N_BEACON));
    }
    for s in [mz, Vec3::ONE] {
        lights.push(spot(landing() * s - Vec3::Y * 0.1, Vec3::new(-1.0, -0.12, 0.0), 10.0, 1200.0, 450.0, N_LANDING));
        let aim = htp_pt(0.5, 0.0, 0.0) + Vec3::new(1.0, 3.0, 0.0);
        lights.push(spot(logo() * s + Vec3::Y * 0.06, (aim - logo()) * s, 30.0, 35.0, 20.0, N_LOGO));
        let (w, n) = wing_scan();
        let aim_w = wing_pt(9.0, 0.0, true) + Vec3::Y * 0.2;
        lights.push(spot((w + n * 0.06) * s, (aim_w - w) * s, 9.0, 110.0, 50.0, N_WING));
        lights.push(spot(taxi + Vec3::new(0.0, 0.12, 0.09 * s.z) - Vec3::X * 0.05, Vec3::new(-0.65, -0.08, 0.75 * s.z), 24.0, 200.0, 100.0, N_TURNOFF));
    }
    lights.push(spot(taxi - Vec3::X * 0.08, Vec3::new(-1.0, -0.06, 0.0), 22.0, 300.0, 160.0, N_TAXI));

    // APU w stożku ogonowym (widoczny w przekroju samolotu): korpus, przekładnia, kanał wylotowy, wlot
    let apu = Part::Apu.id();
    let metal = Mat::metal(0x8c9096, 0.5);
    let hot = Mat::metal(0x8b7766, 0.45);
    let ax = |x: f32| pt(x, 4.82 + (x - 34.6) * 0.12, 0.0);
    mesh.add(&Piece::revolve(&[(0.0, 0.0), (0.05, 0.2), (0.3, 0.3), (0.9, 0.3), (1.2, 0.24), (1.25, 0.0)], 24, ax(34.6)), metal, apu);
    mesh.add(&Piece::tube(ax(35.85), ax(37.15), 0.17, 20), hot, apu);
    mesh.add(&Piece::cylinder(ax(34.45), Vec3::X, 0.22, 0.25, 18), Mat::metal(0x6d7177, 0.4), apu);
    // wylot spalin: ciemny otwór na końcu stożka i żar w środku, gdy APU pracuje
    let tip = fus_row(37.3);
    let exit = pt(37.302, tip[3], 0.0);
    mesh.add(&Piece::cylinder(exit, Vec3::X, 0.17, 0.004, 20), Mat::new(0x101113, 0.2), apu);
    mesh.add(&Piece::cylinder(exit - Vec3::X * 0.25, Vec3::X, 0.13, 0.01, 16), Mat::emit(0xff7a2a), apu | node::bits(N_APU_RUN));
    // wlot powietrza na prawej burcie stożka z klapą zawiasowaną z tyłu (otwiera się do przodu jak czerpak)
    let (x0, x1) = (33.7, 34.35);
    let deg = (118.0, 140.0);
    let grid = |off: f32| Piece::grid(&crate::geom::lin(x0, x1, 6), &crate::geom::lin(deg.0, deg.1, 4), |x, d| {
        let (p, n) = at_angle(x, d);
        p + n * off
    }, None);
    mesh.add(&grid(0.003).mirrored_z(), Mat::new(0x101113, 0.2), apu);
    mesh.add(&grid(0.01).mirrored_z(), Mat::new(0xf2f3f5, 0.55), apu | node::bits(N_APU_DOOR));
}

/// Klapa wlotu APU (lewa strona; na samolocie – odbicie na prawą burtę).
fn apu_door(open: f32) -> Mat4 {
    let (a, _) = at_angle(34.35, 118.0);
    let (b, _) = at_angle(34.35, 140.0);
    hinge(a, b, -open.clamp(0.0, 1.0) * 30f32.to_radians())
}

pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState, time: f32) {
    let off = Mat4::from_scale(Vec3::ZERO);
    let blink = |on: bool, period: f32, width: f32, phase: f32| on && ((time + phase).rem_euclid(period)) < width;
    let leg = out[N_NOSE as usize];
    let lit = [
        (N_NAV, st.nav && st.nav_vis[0], world),
        (N_NAV_G, st.nav && st.nav_vis[1], world),
        (N_NAV_W, st.nav && st.nav_vis[2], world),
        (N_BEACON, blink(st.beacon, 1.0, 0.18, 0.0), world),
        // stroboskopy: podwójny błysk co 1,2 s
        (N_STROBE, blink(st.strobe, 1.2, 0.06, 0.3) || blink(st.strobe, 1.2, 0.06, 0.15), world),
        // lądowania: tylko wysunięte (w schowanym położeniu lampa świeci w poszycie)
        (N_LANDING, st.landing, world),
        (N_TAXI, st.taxi && st.gear_up < 0.05, leg),
        (N_TURNOFF, st.turnoff && st.gear_up < 0.05, leg),
        (N_LOGO, st.logo, world),
        (N_WING, st.wing_light, world),
        (N_APU_RUN, st.apu > 0.6, world),
    ];
    for (n, on, m) in lit {
        out[n as usize] = if on { m } else { off };
    }
    let mirror = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
    // klapa otwiera się przed rozruchem APU i zostaje otwarta, dopóki pracuje
    out[N_APU_DOOR as usize] = world * mirror * apu_door((st.apu * 3.0).min(1.0)) * mirror;
}
