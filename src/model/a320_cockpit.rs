//! Kokpit A320: siatka z modelu „A320 Cockpit 2” (davidmarton1987, CC-BY 4.0) – panel główny, osłona z FCU
//! i EFIS, pedestał z MCDU, dźwigniami i radiami, panel górny, konsole z sidestickami, fotele, ściany i podłoga
//! z teksturami paneli (wczytywanie: `a320_ckmesh.rs`). Tu: ruchome części (sidesticki, dźwignie ciągu),
//! położenie szybek sześciu ekranów (na nie kładzie się obraz z `ui/a320_du.rs`) i oko pilota.
//!
//! Układ programu: x od nosa ku ogonowi, y w górę, z dodatnie w lewo. Lewa strona (+z) – kapitan.
//! Położenie ekranów i ruchomych części odczytane z siatki modelu (płyta panelu, bryły sidesticka i dźwigni).

use glam::{Mat4, Vec3};

use super::a320::{hinge, node, Part, PlaneState};
use crate::geom::MeshBuilder;

/// Węzły: sidesticki L/P, dźwignie ciągu L/P, hamulce aerodynamiczne, klapy, podwozie, pedały (lewe, prawe).
pub const N_STICK: u32 = 100;
pub const N_THR: u32 = 102;
pub const N_SPDBRK: u32 = 104;
pub const N_FLAPS: u32 = 105;
pub const N_GEAR: u32 = 106;
pub const N_PEDAL: u32 = 107;

/// Płyta panelu głównego: punkt na niej (środek, przy dolnej krawędzi ekranów) i normalna ku pilotom.
const MIP_AT: Vec3 = Vec3::new(-16.316, 0.201, 0.0);
const MIP_N: Vec3 = Vec3::new(0.96, 0.28, 0.0);

/// Ekrany na płycie: (z, położenie środka wzdłuż płyty w górę) – PFD i ND kapitana, E/WD, SD, ND i PFD
/// pierwszego oficera (środki okien zmierzone na zrzutach na wprost każdego ekranu). Obraz: 0,19 × 0,19 m.
pub const DUS: [(f32, f32); 6] = [(0.541, 0.066), (0.345, 0.066), (-0.012, 0.074), (-0.012, -0.15), (-0.345, 0.066), (-0.541, 0.066)];
const DU_W: f32 = 0.19;
const DU_H: f32 = 0.19;

/// Bryła sidesticka kapitana (obszar w siatce) i oś jego obrotu (podstawa na konsoli).
const STICK_BOX: (Vec3, Vec3) = (Vec3::new(-15.42, 0.338, 0.93), Vec3::new(-15.26, 0.495, 1.046));
const STICK_PIVOT: Vec3 = Vec3::new(-15.336, 0.35, 0.996);
/// Lewa dźwignia ciągu (prawa – odbicie) i oś obrotu obu głęboko w pedestale.
const THR_BOX: (Vec3, Vec3) = (Vec3::new(-15.965, -0.2, 0.05), Vec3::new(-15.70, 0.06, 0.112));
const THR_PIVOT: Vec3 = Vec3::new(-15.83, -0.32, 0.0);

fn mip_n() -> Vec3 {
    MIP_N.normalize()
}

fn mip_up() -> Vec3 {
    let n = mip_n();
    Vec3::new(-n.y, n.x, 0.0)
}

/// Narożniki szkła ekranu `i` (lewy górny, prawy górny, prawy dolny, lewy dolny – patrząc od pilotów).
pub fn du_corners(i: usize) -> [Vec3; 4] {
    let (z, u) = DUS[i];
    let up = mip_up();
    // obraz tuż przed płytą (zasłania jej ciemne okno ekranu)
    let c = MIP_AT + Vec3::Z * z + up * u + mip_n() * 0.004;
    let l = Vec3::Z * (DU_W * 0.5);
    let h = up * (DU_H * 0.5);
    [c + l + h, c - l + h, c - l - h, c + l - h]
}

/// Czy bryła (najmniejszy i największy narożnik) leży cała w obszarze `b`.
fn inside(b: (Vec3, Vec3), lo: Vec3, hi: Vec3) -> bool {
    lo.cmpge(b.0).all() && hi.cmple(b.1).all()
}

pub fn add(mesh: &mut MeshBuilder) {
    let mirror = |b: (Vec3, Vec3)| (Vec3::new(b.0.x, b.0.y, -b.1.z), Vec3::new(b.1.x, b.1.y, -b.0.z));
    // sidestick pierwszego oficera: model ma tylko sidestick kapitana – drugi to jego lustrzane odbicie
    super::a320_ckmesh::add(mesh, Part::Cockpit.id(), Some((node::bits(N_STICK), node::bits(N_STICK + 1))), |lo, hi| {
        if inside(STICK_BOX, lo, hi) {
            node::bits(N_STICK)
        } else if inside(THR_BOX, lo, hi) {
            node::bits(N_THR)
        } else if inside(mirror(THR_BOX), lo, hi) {
            node::bits(N_THR + 1)
        } else {
            0
        }
    });
}

/// Ruch elementów kokpitu z położenia sterów i dźwigni.
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    // sidestick: na siebie (pitch > 0) – górą do tyłu; w lewo/prawo – przechył (do 20°)
    for (k, side) in [(0u32, 1.0f32), (1, -1.0)] {
        let b = Vec3::new(STICK_PIVOT.x, STICK_PIVOT.y, STICK_PIVOT.z * side);
        let m = Mat4::from_translation(b) * Mat4::from_rotation_z(-st.pitch.clamp(-1.0, 1.0) * 16f32.to_radians()) * Mat4::from_rotation_x(-st.roll.clamp(-1.0, 1.0) * 20f32.to_radians()) * Mat4::from_translation(-b);
        out[(N_STICK + k) as usize] = world * m;
    }
    // dźwignie ciągu: w modelu na biegu jałowym; do przodu z ciągiem (TOGA ok. 25°), do tyłu przy odwracaczu
    let thr = st.thrust.clamp(0.0, 1.0) * 25.0 - st.reverser.clamp(0.0, 1.0) * 12.0;
    for k in 0..2u32 {
        out[(N_THR + k) as usize] = world * hinge(THR_PIVOT, THR_PIVOT + Vec3::Z, thr.to_radians());
    }
}

/// Oko pilota (kapitan) – do widoków z fotela.
pub fn eye() -> Vec3 {
    Vec3::new(-15.02, 0.78, 0.76)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screens_on_the_panel() {
        // ekrany nie zachodzą na siebie i leżą przed oczami pilota
        for i in 0..6 {
            for j in i + 1..6 {
                let (a, b) = (DUS[i], DUS[j]);
                assert!((a.0 - b.0).abs() >= DU_W || (a.1 - b.1).abs() >= DU_H, "{i} {j}");
            }
            assert!(du_corners(i).iter().all(|q| q.x < eye().x - 1.0));
        }
        let e = eye();
        assert!(e.y > 0.6 && e.y < 0.95);
    }
}
