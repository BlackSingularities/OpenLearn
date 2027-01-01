//! Instalacja elektryczna A320 – części do modułu „Elektryka”: generatory IDG na skrzynkach napędów obu
//! silników (w gondolach), przedział elektroniki pod kokpitem z szafami i dwoma akumulatorami, gniazdo
//! zasilania z lotniska w spodzie kadłuba za przednim podwoziem, turbina awaryjna RAT z klapą w owiewce pod
//! kadłubem (zawsze w modelu) oraz wózek z agregatem (GPU) i kabel do gniazda – tylko w laboratoriach.
//!
//! Położenia: gniazdo zasilania tuż za przednim podwoziem i RAT w owiewce pod kadłubem – według
//! ogólnodostępnych opisów samolotu; dokładne miejsca, wymiary RAT (śmigło ok. 1,6 m) i wózka – przybliżone.

use std::f32::consts::FRAC_PI_2;

use glam::{Mat4, Vec3};

use super::a320::{engine_inlet, fus_shell, node, pt, Part, PlaneState, GROUND};
use crate::geom::{Mat, MeshBuilder, Piece};

/// Węzły: wózek GPU, kabel w gnieździe, ramię RAT z turbiną, śmigło RAT, klapa wnęki RAT.
pub const N_GPU: u32 = 193;
pub const N_CABLE: u32 = 194;
pub const N_RAT: u32 = 195;
pub const N_PROP: u32 = 196;
pub const N_RAT_DOOR: u32 = 197;

/// Długość ramienia RAT (od zawiasu do osi śmigła) i promień śmigła.
pub const RAT_L: f32 = 0.95;
pub const PROP_R: f32 = 0.8;

const DARK: Mat = Mat::new(0x23272d, 0.3);
const RACK: Mat = Mat::new(0x3b4048, 0.35);
const BAT: Mat = Mat::new(0x1f4e79, 0.4);
const IDG: Mat = Mat::metal(0x9aa0a6, 0.5);
const STEEL: Mat = Mat::metal(0xb3b7bc, 0.55);
const PAINT: Mat = Mat::new(0xe9ebee, 0.5);
const YELLOW: Mat = Mat::new(0xe8b512, 0.4);
const CART: Mat = Mat::new(0xd7dad3, 0.45);
const CABLE: Mat = Mat::new(0x111214, 0.25);
const TYRE: Mat = Mat::new(0x1c1c1e, 0.15);

/// Generator IDG na skrzynce napędów silnika (1 – lewy, −1 – prawy): w dole gondoli, od strony kadłuba.
pub fn idg(side: f32) -> Vec3 {
    let e = engine_inlet();
    Vec3::new(e.x + 1.05, e.y - 0.85, side * (e.z - 0.49))
}
/// Przedział elektroniki (szafy rozdzielcze i akumulatory) pod podłogą kokpitu, za wnęką przedniego podwozia.
pub fn ebay() -> Vec3 {
    pt(6.2, 2.55, 0.0)
}
/// Akumulatory BAT 1 i BAT 2 (1 – lewy, −1 – prawy).
pub fn battery(side: f32) -> Vec3 {
    ebay() + Vec3::new(0.35, -0.3, side * 0.45)
}
/// Gniazdo zasilania z lotniska: spód kadłuba z prawej, tuż za przednim podwoziem.
pub fn socket() -> Vec3 {
    let x = 6.1;
    let (y, z) = fus_shell(x, std::f32::consts::PI + 0.32);
    pt(x, y, z)
}
/// Zawias ramienia RAT w owiewce pod kadłubem (prawa strona, za podwoziem głównym).
pub fn rat_hinge() -> Vec3 {
    pt(20.3, 1.96, -1.1)
}
/// Oś śmigła RAT przy wysunięciu `a` (0 – schowana wzdłuż kadłuba do tyłu, 1 – pionowo w dół).
pub fn rat_tip(a: f32) -> Vec3 {
    let ang = FRAC_PI_2 * (1.0 - a);
    rat_hinge() + Vec3::new(RAT_L * ang.sin(), -RAT_L * ang.cos(), 0.0)
}
/// Wózek GPU na postoju: przed nosem z prawej strony samolotu.
pub fn gpu_park() -> Vec3 {
    Vec3::new(-15.2, GROUND, -3.6)
}
/// Wylot kabla na wózku.
fn outlet() -> Vec3 {
    gpu_park() + Vec3::new(0.7, 1.0, 0.56)
}
/// Położenie wózka: 0–1 dojeżdża, 1 – stoi, 1–2 odjeżdża (przesunięcie od miejsca postoju i obrót).
pub fn gpu_offset(u: f32) -> (Vec3, f32) {
    let sm = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    if u <= 1.0 {
        let k = 1.0 - sm(u);
        (Vec3::new(-9.0 * k, 0.0, -6.0 * k * k), 0.5 * k)
    } else {
        let k = sm(u - 1.0);
        (Vec3::new(-7.0 * k, 0.0, -9.0 * k * k), -0.7 * k)
    }
}

fn cuboid(m: &mut MeshBuilder, c: Vec3, h: Vec3, mat: Mat, tag: u32) {
    m.add_all(&Piece::cuboid(c, h), mat, tag);
}

/// Wózek z agregatem prądotwórczym: podwozie z kołami, obudowa silnika diesla z generatorem, dyszel, bęben kabla.
fn gpu(m: &mut MeshBuilder) {
    let n = node::bits(N_GPU);
    let p = gpu_park();
    let g = p.y;
    cuboid(m, p + Vec3::new(0.0, 0.42, 0.0), Vec3::new(1.15, 0.08, 0.6), DARK, n);
    cuboid(m, p + Vec3::new(0.05, 0.92, 0.0), Vec3::new(0.95, 0.42, 0.55), CART, n);
    cuboid(m, p + Vec3::new(0.05, 0.62, 0.0), Vec3::new(0.97, 0.05, 0.57), YELLOW, n);
    // kratki chłodnicy i panel sterowania
    cuboid(m, p + Vec3::new(-0.95, 0.95, 0.0), Vec3::new(0.02, 0.3, 0.42), DARK, n);
    cuboid(m, p + Vec3::new(0.55, 1.05, 0.56), Vec3::new(0.28, 0.2, 0.01), DARK, n);
    // bęben z kablem
    m.add(&Piece::cylinder(p + Vec3::new(0.7, 1.0, 0.45), Vec3::Z, 0.22, 0.16, 18), CABLE, n);
    for (dx, dz) in [(-0.75f32, 0.62f32), (-0.75, -0.62), (0.75, 0.62), (0.75, -0.62)] {
        m.add(&Piece::cylinder(Vec3::new(p.x + dx, g + 0.28, p.z + dz), Vec3::Z, 0.28, 0.18, 18), TYRE, n);
    }
    // dyszel do holowania (do przodu)
    m.add(&Piece::tube(p + Vec3::new(-1.15, 0.4, 0.0), Vec3::new(p.x - 2.2, g + 0.12, p.z), 0.035, 8), DARK, n);
}

/// Kabel od wózka po ziemi do gniazda (widoczny, gdy wtyczka jest w gnieździe).
fn cable(m: &mut MeshBuilder) {
    let n = node::bits(N_CABLE);
    let s = socket();
    let o = outlet();
    let pts = [o, Vec3::new(o.x + 0.25, GROUND + 0.05, o.z + 0.5), Vec3::new(s.x - 0.6, GROUND + 0.05, s.z - 1.1), Vec3::new(s.x - 0.1, GROUND + 0.5, s.z - 0.25), s - Vec3::Y * 0.12];
    for w in pts.windows(2) {
        m.add(&Piece::tube(w[0], w[1], 0.03, 8), CABLE, n);
    }
    cuboid(m, s - Vec3::Y * 0.08, Vec3::new(0.09, 0.07, 0.09), YELLOW, n);
}

/// RAT: ramię z obudową przekładni i generatora pompy, dwułopatowe śmigło, klapa wnęki. Zbudowana wysunięta.
fn rat(m: &mut MeshBuilder) {
    let h = rat_hinge();
    let t = rat_tip(1.0);
    let part = 0;
    let arm = part | node::bits(N_RAT);
    m.add(&Piece::tube(h, t, 0.05, 10), STEEL, arm);
    m.add(&Piece::cylinder(t + Vec3::new(0.06, 0.0, 0.0), Vec3::X, 0.1, 0.36, 18), PAINT, arm);
    let pr = part | node::bits(N_PROP);
    // kołpak i łopaty (oś śmigła do przodu)
    m.add(&Piece::revolve(&[(0.0, 0.0), (0.04, 0.07), (0.12, 0.1), (0.16, 0.1)], 16, Vec3::ZERO).transformed(|q| t + Vec3::new(-0.28 + q.x, q.y, q.z)), DARK, pr);
    cuboid(m, t + Vec3::new(-0.2, 0.0, 0.0), Vec3::new(0.012, PROP_R, 0.055), DARK, pr);
    // klapa wnęki (w spodzie owiewki, zawias wzdłuż zewnętrznej krawędzi)
    cuboid(m, h + Vec3::new(0.45, -0.07, 0.0), Vec3::new(0.62, 0.012, 0.22), PAINT, node::bits(N_RAT_DOOR));
}

pub fn add(m: &mut MeshBuilder) {
    // generatory IDG obu silników (w gondolach, na skrzynce napędów)
    let eng = Part::Engine.id();
    for s in [1.0f32, -1.0] {
        let c = idg(s);
        // korpus dochodzi do skrzynki napędów (jej przód jest 1,40 m za wlotem); obok skrzynka zacisków
        m.add(&Piece::cylinder(c + Vec3::X * 0.0625, Vec3::X, 0.11, 0.575, 24), IDG, eng);
        for x in [-0.19, 0.06, 0.33] {
            m.add(&Piece::cylinder(c + Vec3::X * x, Vec3::X, 0.118, 0.022, 24), STEEL, eng);
        }
        cuboid(m, c + Vec3::new(-0.05, 0.07, -0.121 * s), Vec3::new(0.08, 0.045, 0.045), IDG, eng);
    }
    // przedział elektroniki: szafy po bokach i akumulatory
    let e = ebay();
    let fus = Part::Fuselage.id();
    for s in [1.0f32, -1.0] {
        // szafy zaczynają się dopiero za tylną ścianą wnęki przedniego podwozia
        cuboid(m, e + Vec3::new(-0.08, 0.0, s * 0.62), Vec3::new(0.28, 0.42, 0.2), RACK, fus);
        cuboid(m, battery(s), Vec3::new(0.14, 0.11, 0.13), BAT, fus);
    }
    cuboid(m, e + Vec3::new(0.45, 0.15, 0.0), Vec3::new(0.12, 0.25, 0.3), RACK, fus);
    // gniazdo zasilania: płytka z klapką w poszyciu
    cuboid(m, socket() + Vec3::Y * 0.01, Vec3::new(0.12, 0.01, 0.1), DARK, fus);
    rat(m);
    gpu(m);
    cable(m);
}

/// Pozy: [wózek GPU (0 – brak, 0–1 dojeżdża, 1 – stoi, 1–2 odjeżdża), wtyczka, wysunięcie RAT, obrót śmigła].
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    let hide = world * Mat4::from_scale(Vec3::ZERO);
    let [gpu, plug, rat, rot] = st.elec.unwrap_or([0.0; 4]);
    out[N_GPU as usize] = if gpu > 0.001 && gpu < 1.999 {
        let (d, yaw) = gpu_offset(gpu);
        let c = gpu_park();
        world * Mat4::from_translation(c + d) * Mat4::from_rotation_y(yaw) * Mat4::from_translation(-c)
    } else {
        hide
    };
    out[N_CABLE as usize] = if plug > 0.5 { world } else { hide };
    let h = rat_hinge();
    let door = (rat * 4.0).min(1.0);
    out[N_RAT_DOOR as usize] = world * Mat4::from_translation(h + Vec3::new(0.0, -0.07, -0.22)) * Mat4::from_rotation_x(door * 1.3) * Mat4::from_translation(-(h + Vec3::new(0.0, -0.07, -0.22)));
    if rat < 0.02 {
        out[N_RAT as usize] = hide;
        out[N_PROP as usize] = hide;
        return;
    }
    let arm = Mat4::from_translation(h) * Mat4::from_rotation_z(FRAC_PI_2 * (1.0 - rat)) * Mat4::from_translation(-h);
    let t = rat_tip(1.0);
    out[N_RAT as usize] = world * arm;
    out[N_PROP as usize] = world * arm * Mat4::from_translation(t) * Mat4::from_rotation_x(rot) * Mat4::from_translation(-t);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::a320::fus_row;

    #[test]
    fn parts_in_place() {
        // gniazdo w spodzie kadłuba z prawej, za wnęką przedniego podwozia; przedział elektroniki w kadłubie
        let s = socket();
        assert!(s.z < 0.0 && s.y < pt(6.1, 2.4, 0.0).y);
        let r = fus_row(6.2);
        assert!(ebay().y > pt(0.0, r[1], 0.0).y + 0.4);
        // RAT wysunięta: śmigło pod owiewką, ale nad ziemią tylko w locie (na ziemi RAT się nie wysuwa)
        assert!(rat_tip(1.0).y + 0.3 < rat_hinge().y);
        assert!((rat_tip(0.0) - rat_hinge()).x > 0.9);
        // IDG w gondoli: między kanałem wentylatora a osłoną
        let d = idg(1.0) - engine_inlet();
        let rr = (d.y * d.y + d.z * d.z).sqrt();
        assert!(rr > 0.9 && rr < 1.05, "{rr}");
    }
}
