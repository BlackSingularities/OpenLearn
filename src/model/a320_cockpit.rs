//! Kokpit A320: siatka z modelu „A320 Cockpit 2” (davidmarton1987, CC-BY 4.0) – panel główny, osłona z FCU
//! i EFIS, pedestał z MCDU, dźwigniami i radiami, panel górny, konsole z sidestickami, fotele, ściany i podłoga
//! z teksturami paneli (wczytywanie: `a320_ckmesh.rs`). Tu: ruchome części (sidesticki, dźwignie ciągu,
//! hamulców aerodynamicznych i podwozia, pedały orczyka),
//! położenie szybek sześciu ekranów (na nie kładzie się obraz z `ui/a320_du.rs`) i oko pilota.
//!
//! Układ programu: x od nosa ku ogonowi, y w górę, z dodatnie w lewo. Lewa strona (+z) – kapitan.
//! Położenie ekranów i ruchomych części odczytane z siatki modelu (płyta panelu, bryły sidesticka i dźwigni).

use glam::{Mat4, Vec3};

use super::a320::{hinge, node, Part, PlaneState};
use crate::geom::MeshBuilder;

/// Węzły: sidesticki L/P, dźwignie ciągu L/P, dźwignia hamulców aerodynamicznych, dźwignia podwozia, pedały
/// orczyka (lewe obu pilotów, prawe obu pilotów). Dźwignia klap jest w modelu tylko namalowana na płycie pedestału.
pub const N_STICK: u32 = 100;
pub const N_THR: u32 = 102;
pub const N_SPDBRK: u32 = 104;
pub const N_GEAR: u32 = 105;
pub const N_PEDAL: u32 = 106;

/// Płyta panelu głównego: punkt na niej (środek, przy dolnej krawędzi ekranów) i normalna ku pilotom.
const MIP_AT: Vec3 = Vec3::new(-16.316, 0.201, 0.0);
const MIP_N: Vec3 = Vec3::new(0.96, 0.28, 0.0);

/// Ekrany na płycie: (z, położenie środka wzdłuż płyty w górę) – PFD i ND kapitana, E/WD, SD, ND i PFD
/// pierwszego oficera (środki okien zmierzone na zrzutach na wprost każdego ekranu). Obraz: 0,19 × 0,19 m.
pub const DUS: [(f32, f32); 6] = [(0.541, 0.066), (0.345, 0.066), (-0.012, 0.074), (-0.012, -0.15), (-0.345, 0.066), (-0.541, 0.066)];
const DU_W: f32 = 0.19;
const DU_H: f32 = 0.19;

/// Rączka sidesticka kapitana z kołnierzem nad mieszkiem (obszar w siatce) i jej oś obrotu w konsoli.
/// Sidestick pierwszego oficera leży w odbiciu tego obszaru na drugą stronę kokpitu (z → −z).
const STICK_BOX: (Vec3, Vec3) = (Vec3::new(-15.96, 0.105, 0.82), Vec3::new(-15.83, 0.26, 0.905));
const STICK_PIVOT: Vec3 = Vec3::new(-15.868, 0.10, 0.866);
/// Lewa dźwignia ciągu (prawa – odbicie) i oś obrotu obu głęboko w pedestale.
const THR_BOX: (Vec3, Vec3) = (Vec3::new(-15.965, -0.2, 0.05), Vec3::new(-15.70, 0.06, 0.112));
const THR_PIVOT: Vec3 = Vec3::new(-15.83, -0.32, 0.0);
/// Rączka dźwigni hamulców aerodynamicznych (w modelu w położeniu RET, z przodu szczeliny) i jej droga do FULL.
const SPDBRK_BOX: (Vec3, Vec3) = (Vec3::new(-15.645, -0.09, 0.066), Vec3::new(-15.60, -0.02, 0.096));
const SPDBRK_TRAVEL: f32 = 0.065;
/// Gałka dźwigni podwozia z trzonkiem (w modelu w położeniu UP) i jej droga w dół szczeliny do DOWN.
const GEAR_BOX: (Vec3, Vec3) = (Vec3::new(-16.23, 0.15, -0.155), Vec3::new(-16.15, 0.216, -0.134));
const GEAR_TRAVEL: f32 = 0.05;
/// Pedały orczyka kapitana: lewy i prawy (płyta ze śrubami); pedały pierwszego oficera – w odbiciu (z → −z).
const PEDAL_L: (Vec3, Vec3) = (Vec3::new(-16.34, -0.30, 0.53), Vec3::new(-16.05, -0.185, 0.625));
const PEDAL_R: (Vec3, Vec3) = (Vec3::new(-16.34, -0.30, 0.42), Vec3::new(-16.05, -0.185, 0.515));
const PEDAL_TRAVEL: f32 = 0.05;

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
    let bits = |lo: Vec3, hi: Vec3| {
        if inside(STICK_BOX, lo, hi) {
            node::bits(N_STICK)
        } else if inside(mirror(STICK_BOX), lo, hi) {
            node::bits(N_STICK + 1)
        } else if inside(THR_BOX, lo, hi) {
            node::bits(N_THR)
        } else if inside(mirror(THR_BOX), lo, hi) {
            node::bits(N_THR + 1)
        } else if inside(SPDBRK_BOX, lo, hi) {
            node::bits(N_SPDBRK)
        } else if inside(GEAR_BOX, lo, hi) {
            node::bits(N_GEAR)
        } else if inside(PEDAL_L, lo, hi) || inside(mirror(PEDAL_R), lo, hi) {
            node::bits(N_PEDAL)
        } else if inside(PEDAL_R, lo, hi) || inside(mirror(PEDAL_L), lo, hi) {
            node::bits(N_PEDAL + 1)
        } else {
            0
        }
    };
    super::a320_ckmesh::add(mesh, super::a320_ckmesh::COCKPIT, Part::Cockpit.id(), |lo, hi, _| (bits(lo, hi), Mat4::IDENTITY));
}

/// Ruch elementów kokpitu z położenia sterów i dźwigni.
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    // sidestick kapitana (to on steruje): na siebie (pitch > 0) – górą do tyłu; w lewo/prawo – przechył (do 20°).
    // Sidestick pierwszego oficera stoi – sidesticki nie są ze sobą połączone.
    let b = STICK_PIVOT;
    let m = Mat4::from_translation(b) * Mat4::from_rotation_z(-st.pitch.clamp(-1.0, 1.0) * 16f32.to_radians()) * Mat4::from_rotation_x(-st.roll.clamp(-1.0, 1.0) * 20f32.to_radians()) * Mat4::from_translation(-b);
    out[N_STICK as usize] = world * m;
    out[(N_STICK + 1) as usize] = world;
    // dźwignie ciągu: w modelu na biegu jałowym; do przodu z ciągiem (TOGA ok. 25°), do tyłu przy odwracaczu
    let thr = st.thrust.clamp(0.0, 1.0) * 25.0 - st.reverser.clamp(0.0, 1.0) * 12.0;
    for k in 0..2u32 {
        out[(N_THR + k) as usize] = world * hinge(THR_PIVOT, THR_PIVOT + Vec3::Z, thr.to_radians());
    }
    // hamulce aerodynamiczne: rączka do tyłu po szczelinie, tym dalej, im bardziej wychylone spojlery
    out[N_SPDBRK as usize] = world * Mat4::from_translation(Vec3::X * st.spoilers.clamp(0.0, 1.0) * SPDBRK_TRAVEL);
    // podwozie: gałka w dół szczeliny na panelu, gdy podwozie wypuszczone
    out[N_GEAR as usize] = world * Mat4::from_translation(-mip_up() * (1.0 - st.gear_up.clamp(0.0, 1.0)) * GEAR_TRAVEL);
    // pedały obu pilotów połączone: ster w prawo (yaw > 0) – prawe do przodu, lewe do tyłu
    let d = Vec3::X * st.yaw.clamp(-1.0, 1.0) * PEDAL_TRAVEL;
    out[N_PEDAL as usize] = world * Mat4::from_translation(d);
    out[(N_PEDAL + 1) as usize] = world * Mat4::from_translation(-d);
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
