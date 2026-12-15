//! Instalacja wody pitnej, szarej wody i ścieków – przebiegi rur wspólne dla modelu (bryły), przepływów etapów
//! (`fus::flows`) i podpisów w nakładce. Pod podłogą kabiny biegną trzy magistrale, każda na swojej wysokości,
//! żeby się nie przecinały:
//! - woda pitna (izolowana, miejscami grzana) najbliżej burty, od zbiorników za ładownią luzem do przodu,
//!   z pionami do każdej kuchni i toalety;
//! - szara woda z umywalek i zlewów obok niej – osobno przód (do przedniego masztu odpływowego)
//!   i tył (do tylnego masztu); maszty są podgrzewane, woda rozpyla się za nimi w powietrzu;
//! - rura podciśnieniowa ścieków najbliżej osi, od muszli wszystkich toalet do zbiorników ścieków.

use glam::Vec3;

use super::layout::{self, Kind};
use super::{half_w, FLOOR, WASTE_X, WATER_X};
use crate::model::a350::{fus_sec, PA, PF};

/// Wysokości i położenia magistral pod podłogą: woda pitna, szara woda, podciśnienie.
pub const SUPPLY_Y: f32 = FLOOR - 0.14;
pub const SUPPLY_Z: f32 = 0.95;
pub const DRAIN_Y: f32 = FLOOR - 0.21;
pub const DRAIN_Z: f32 = 0.6;
pub const VAC_Y: f32 = FLOOR - 0.28;
pub const VAC_Z: f32 = 0.25;
/// Środki zbiorników: wody (y) i ścieków (y), odstęp zbiorników od osi (z).
pub const TANK_Y: f32 = -1.75;
pub const TANK_Z: f32 = 0.55;
pub const WASTE_Y: f32 = -1.85;
pub const WASTE_Z: f32 = 0.45;
/// Maszty odpływowe szarej wody pod kadłubem: przedni i tylny (x).
pub const MASTS: [f32; 2] = [-19.5 - PF, 12.6 + PA];
/// Granica między odpływem do przedniego i tylnego masztu (x).
const MAST_SPLIT: f32 = -3.0;
/// Sprężarka powietrza wody pitnej: za zbiornikami wody, przy tylnej grodzi.
pub const COMPRESSOR: Vec3 = Vec3::new(WATER_X + 1.05, -1.62, 0.0);
/// Generator podciśnienia (dmuchawa z silnikiem) przed zbiornikami ścieków.
pub const VAC_GEN: Vec3 = Vec3::new(WASTE_X - 0.75, WASTE_Y, 0.0);

/// Przyłącze zabudowy: kuchnia albo toaleta. `x`, `z` – zlew lub umywalka (tam dochodzi woda i stamtąd odpływa
/// szara woda), `bx`, `bz` – muszla toalety (odgałęzienie rury podciśnieniowej).
#[derive(Clone, Copy, Debug)]
pub struct Outlet {
    pub x: f32,
    pub z: f32,
    pub lav: bool,
    pub bx: f32,
    pub bz: f32,
}

/// Wszystkie kuchnie i toalety (przyłącza wody, odpływy, muszle).
pub fn outlets() -> Vec<Outlet> {
    layout::monuments()
        .iter()
        .filter(|m| matches!(m.kind, Kind::Galley | Kind::Lav))
        .map(|m| {
            if m.kind == Kind::Lav {
                // toaleta przy burcie (drzwi od przejścia): umywalka przy przedniej ściance, muszla przy tylnej,
                // jak w `detail::lavatory` (głębokość zabudowy przycięta do wyłożenia kabiny)
                let lim = [m.x0, m.x1].iter().map(|&x| half_w(x, FLOOR + 0.02).min(half_w(x, FLOOR + 2.1))).fold(f32::MAX, f32::min) - 0.03;
                let (o, sg, d) = if m.z0 > 0.0 { (m.z0, 1.0, m.z1.min(lim) - m.z0) } else { (m.z1, -1.0, m.z1 - m.z0.max(-lim)) };
                Outlet { x: m.x0 + 0.2, z: o + sg * d * 0.42, lav: true, bx: m.x1 - 0.3, bz: o + sg * (d * 0.55).max(0.4) }
            } else {
                let (x, z) = ((m.x0 + m.x1) / 2.0, (m.z0 + m.z1) / 2.0);
                Outlet { x, z, lav: false, bx: x, bz: z }
            }
        })
        .collect()
}

/// Toalety (przyłącza muszli).
pub fn lavs() -> Vec<Outlet> {
    outlets().into_iter().filter(|o| o.lav).collect()
}

/// Najdalsze przyłącza (x): przednie i tylne.
fn span(xs: impl Iterator<Item = f32>) -> (f32, f32) {
    xs.fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)))
}

/* ---------------- woda pitna ---------------- */

/// Pion z lewego zbiornika do magistrali i magistrala wody pitnej do najdalszego przyłącza z przodu.
pub fn supply_main() -> Vec<Vec3> {
    let (x0, _) = span(outlets().iter().map(|o| o.x - 0.08));
    vec![
        Vec3::new(WATER_X - 0.75, TANK_Y + 0.2, TANK_Z),
        Vec3::new(WATER_X - 0.75, SUPPLY_Y, TANK_Z),
        Vec3::new(WATER_X - 0.75, SUPPLY_Y, SUPPLY_Z),
        Vec3::new(x0, SUPPLY_Y, SUPPLY_Z),
    ]
}

/// Odgałęzienie od magistrali do kuchni lub toalety (w górę przez podłogę).
pub fn supply_riser(o: &Outlet) -> Vec<Vec3> {
    let x = o.x - 0.08;
    vec![Vec3::new(x, SUPPLY_Y, SUPPLY_Z), Vec3::new(x, SUPPLY_Y, o.z), Vec3::new(x, FLOOR + 0.02, o.z)]
}

/// Zawór odcinający na odgałęzieniu (pod podłogą, przy magistrali).
pub fn supply_valve(o: &Outlet) -> Vec3 {
    Vec3::new(o.x - 0.08, SUPPLY_Y, SUPPLY_Z + (o.z - SUPPLY_Z).signum() * 0.18)
}

/// Woda od zbiorników do przyłącza `o` (do animacji przepływu).
pub fn supply_to(o: &Outlet) -> Vec<Vec3> {
    let mut p = supply_main();
    p.truncate(3);
    let r = supply_riser(o);
    p.extend(r);
    p
}

/// Rura napełniania i spustu: od panelu w spodzie kadłuba (grzana) do obu zbiorników.
pub fn fill_line() -> Vec<Vec3> {
    let port = water_port();
    let ym = TANK_Y - 0.5;
    vec![port + Vec3::Y * 0.05, Vec3::new(port.x, ym, port.z), Vec3::new(WATER_X + 0.2, ym, port.z), Vec3::new(WATER_X + 0.2, ym, 0.0)]
}

/// Panel obsługi wody w spodzie kadłuba (złącze napełniania i spustu).
pub fn water_port() -> Vec3 {
    crate::cy::belly_port(WATER_X + 0.8)
}

/// Przewód sprężonego powietrza: ze sprężarki do górnej części obu zbiorników.
pub fn air_line() -> Vec<Vec3> {
    let c = COMPRESSOR;
    vec![c + Vec3::new(-0.12, 0.16, 0.0), Vec3::new(c.x - 0.12, TANK_Y + 0.62, 0.0), Vec3::new(WATER_X - 0.3, TANK_Y + 0.62, 0.0)]
}

/* ---------------- szara woda ---------------- */

/// Maszt, do którego spływa szara woda z przyłącza w `x`.
pub fn mast_of(x: f32) -> usize {
    if x < MAST_SPLIT { 0 } else { 1 }
}

/// Odpływ spod umywalki lub zlewu do magistrali szarej wody.
pub fn drain_drop(o: &Outlet) -> Vec<Vec3> {
    let x = o.x + 0.08;
    vec![Vec3::new(x, FLOOR + 0.02, o.z), Vec3::new(x, DRAIN_Y, o.z), Vec3::new(x, DRAIN_Y, DRAIN_Z)]
}

/// Zejście od magistrali szarej wody do masztu `m`: wzdłuż lewej ściany ładowni (za kontenerami) do dna.
pub fn mast_leg(m: usize) -> Vec<Vec3> {
    let x = MASTS[m];
    let (yc, h, _) = fus_sec(x);
    let yb = yc - h;
    let side = |y: f32| half_w(x, y) - 0.2;
    vec![
        Vec3::new(x, DRAIN_Y, DRAIN_Z),
        Vec3::new(x, DRAIN_Y - 0.08, side(DRAIN_Y - 0.08)),
        Vec3::new(x, yc - h * 0.55, side(yc - h * 0.55)),
        Vec3::new(x, yb + 0.3, 0.75),
        Vec3::new(x, yb + 0.06, 0.0),
    ]
}

/// Magistrale szarej wody: przednia i tylna (od najdalszego przyłącza do masztu).
pub fn drain_mains() -> [Vec<Vec3>; 2] {
    std::array::from_fn(|m| {
        let xs: Vec<f32> = outlets().iter().filter(|o| mast_of(o.x) == m).map(|o| o.x + 0.08).chain([MASTS[m]]).collect();
        let (a, b) = span(xs.into_iter());
        vec![Vec3::new(a, DRAIN_Y, DRAIN_Z), Vec3::new(b, DRAIN_Y, DRAIN_Z)]
    })
}

/// Droga szarej wody od przyłącza `o` do wylotu masztu (do animacji).
pub fn grey_path(o: &Outlet) -> Vec<Vec3> {
    let m = mast_of(o.x);
    let mut p = drain_drop(o);
    p.extend(mast_leg(m));
    p
}

/* ---------------- ścieki ---------------- */

/// Odgałęzienie od muszli do rury podciśnieniowej (zawór spłukiwania tuż pod muszlą).
pub fn vac_branch(o: &Outlet) -> Vec<Vec3> {
    vec![Vec3::new(o.bx, FLOOR + 0.02, o.bz), Vec3::new(o.bx, VAC_Y, o.bz), Vec3::new(o.bx, VAC_Y, VAC_Z)]
}

/// Rura podciśnieniowa: od najdalszej toalety z przodu do zbiorników ścieków (rozwidlenie do obu).
pub fn vac_main() -> Vec<Vec3> {
    let (x0, _) = span(lavs().iter().map(|o| o.bx));
    vec![Vec3::new(x0, VAC_Y, VAC_Z), Vec3::new(WASTE_X - 0.2, VAC_Y, VAC_Z)]
}

/// Wloty do zbiorników ścieków (z rozwidlenia).
pub fn vac_tees() -> [Vec<Vec3>; 2] {
    [1.0f32, -1.0].map(|s| vec![Vec3::new(WASTE_X - 0.2, VAC_Y, VAC_Z), Vec3::new(WASTE_X - 0.2, VAC_Y, s * WASTE_Z), Vec3::new(WASTE_X - 0.2, WASTE_Y + 0.44, s * WASTE_Z)])
}

/// Droga ścieków od toalety `o` do lewego zbiornika (do animacji spłukania).
pub fn flush_path(o: &Outlet) -> Vec<Vec3> {
    let mut p = vac_branch(o);
    p.push(Vec3::new(WASTE_X - 0.2, VAC_Y, VAC_Z));
    p.extend(vac_tees()[0][1..].iter().copied());
    p
}

/// Odpowietrzenie zbiorników ścieków: z separatora na górze, przez generator podciśnienia, za burtę.
pub fn vent_line() -> Vec<Vec3> {
    let v = vent_port();
    vec![
        Vec3::new(WASTE_X + 0.25, WASTE_Y + 0.56, WASTE_Z),
        Vec3::new(WASTE_X + 0.25, WASTE_Y + 0.7, WASTE_Z),
        Vec3::new(VAC_GEN.x, WASTE_Y + 0.7, WASTE_Z),
        VAC_GEN + Vec3::new(0.0, 0.3, 0.0),
        VAC_GEN + Vec3::new(-0.1, -0.3, 0.0),
        Vec3::new(VAC_GEN.x - 0.1, v.y + 0.3, v.z),
        v + Vec3::Y * 0.03,
    ]
}

/// Wylot odpowietrzenia za burtę (spód kadłuba przed zbiornikami).
pub fn vent_port() -> Vec3 {
    crate::cy::belly_port(VAC_GEN.x - 0.1) * Vec3::new(1.0, 1.0, -0.5)
}

/// Spust ścieków: z obu zbiorników do panelu obsługi toalet w spodzie kadłuba.
pub fn waste_drain() -> Vec<Vec3> {
    let p = waste_port();
    let yd = WASTE_Y - 0.52;
    vec![Vec3::new(WASTE_X + 0.3, yd, WASTE_Z), Vec3::new(WASTE_X + 0.3, yd, p.z), Vec3::new(p.x, yd, p.z), p + Vec3::Y * 0.05]
}

/// Panel obsługi toalet (opróżnianie i płukanie zbiorników) w spodzie kadłuba.
pub fn waste_port() -> Vec3 {
    crate::cy::belly_port(WASTE_X + 0.7)
}

/// Przewód płukania zbiorników ścieków: od złącza w panelu obsługi do dysz na górze zbiorników.
pub fn rinse_line() -> Vec<Vec3> {
    let p = waste_port() + Vec3::new(0.25, 0.0, 0.2);
    vec![p + Vec3::Y * 0.05, Vec3::new(p.x, WASTE_Y + 0.62, p.z), Vec3::new(WASTE_X, WASTE_Y + 0.62, p.z), Vec3::new(WASTE_X, WASTE_Y + 0.5, -WASTE_Z - 0.2)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Magistrale nie nachodzą na siebie, a przewody pod podłogą mieszczą się nad stropem ładowni.
    #[test]
    fn mains_are_apart_and_under_floor() {
        assert!(SUPPLY_Y - DRAIN_Y > 0.06 && DRAIN_Y - VAC_Y > 0.06);
        assert!(VAC_Y - 0.04 > -1.42 && SUPPLY_Y + 0.04 < FLOOR);
        assert_eq!(lavs().len(), 8);
        // każdy maszt dostaje wodę z kilku przyłączy
        for m in 0..2 {
            assert!(outlets().iter().filter(|o| mast_of(o.x) == m).count() >= 4);
        }
        // zejście do masztu kończy się tuż nad spodem kadłuba w osi
        for m in 0..2 {
            let leg = mast_leg(m);
            let e = leg.last().unwrap();
            let (yc, h, _) = fus_sec(e.x);
            assert!((e.y - (yc - h)).abs() < 0.12 && e.z.abs() < 1e-3);
        }
    }
}
