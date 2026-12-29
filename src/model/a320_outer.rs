//! Detale zewnętrzne z modelu „Airbus A320-200” (Dlourine, CC BY 4.0 – patrz CREDITS.md): pylony silników,
//! owiewki prowadnic klap, anteny i kopuły łączności na kadłubie, wycieraczki, sondy ciśnienia, paski
//! odgromowe na owiewce radaru, płetwy na gondolach i odprowadzacze ładunków na skrzydłach.
//!
//! Kadłub, skrzydła i usterzenie zostają z równań (`a320`): kształt obu modeli różni się o centymetry, a własne
//! poszycie ma otwierane drzwi, przekroje i warianty. Każdy detal jest dosunięty do naszego poszycia
//! (plik `detale.olck`, format jak w `a320_ckmesh`).

use glam::{Mat4, Vec3};

use super::a320::{hinge, node, Part};
use super::a320_ckmesh;
use crate::geom::{MeshBuilder, F_SKIN};

/// Numery obiektów w pliku.
mod obj {
    pub const PYLON: u8 = 1;
    pub const TRACK_OUT: u8 = 2;
    pub const TRACK_MID: u8 = 3;
    pub const TRACK_IN: u8 = 4;
    pub const ANTENNA: u8 = 6;
    pub const WIPER: u8 = 8;
    pub const PROBE: u8 = 9;
    pub const STRIP: u8 = 10;
    pub const STRAKE: u8 = 11;
}

/// Podzespół, węzeł (lewa strona; `true` – prawa ma następny numer) i flaga poszycia obiektu.
fn target(o: u8) -> (Part, u32, bool, u32) {
    match o {
        obj::PYLON | obj::STRAKE => (Part::Engine, node::STATIC, false, if o == obj::STRAKE { F_SKIN } else { 0 }),
        obj::TRACK_IN => (Part::Wing, node::TRACK, true, 0),
        obj::TRACK_MID => (Part::Wing, node::TRACK + 2, true, 0),
        obj::TRACK_OUT => (Part::Wing, node::TRACK + 4, true, 0),
        obj::ANTENNA | obj::PROBE => (Part::Fuselage, node::STATIC, false, F_SKIN),
        obj::WIPER => (Part::Cockpit, node::STATIC, false, F_SKIN),
        obj::STRIP => (Part::Radar, node::RADOME, false, F_SKIN),
        // odprowadzacze ładunków na nieruchomej końcówce skrzydła (jeden wypada jeszcze na lotce)
        _ => (Part::Wing, node::STATIC, false, 0),
    }
}

/// Przednie końce owiewek prowadnic (układ samolotu, lewe skrzydło): wewnętrzna, środkowa, zewnętrzna.
const TRACK_NOSE: [Vec3; 3] = [Vec3::new(-1.30, -1.05, 4.86), Vec3::new(-1.23, -0.55, 8.26), Vec3::new(0.20, -0.17, 11.89)];
/// Opadanie owiewki przy klapach FULL.
const TRACK_DROOP: f32 = 15.0;

/// Owiewki prowadnic dla położenia klap `f` (0–1): przód trzyma się skrzydła, tył opada za klapą.
pub fn track_poses(f: f32) -> [Mat4; 3] {
    TRACK_NOSE.map(|p| hinge(p, p + Vec3::Z, -(TRACK_DROOP * f.clamp(0.0, 1.0)).to_radians()))
}

pub fn add(mesh: &mut MeshBuilder) {
    a320_ckmesh::add(mesh, a320_ckmesh::OUTER, 0, |lo, hi, o| {
        let c = 0.5 * (lo + hi);
        let (part, mut n, mut pair, skin) = target(o);
        // odprowadzacz przy z ≈ 16,04 m siedzi na lotce (12,7–16,3 m) i rusza się razem z nią
        if part == Part::Wing && n == node::STATIC && c.z.abs() < 16.2 {
            (n, pair) = (node::AILERON, true);
        }
        let n = if pair && c.z < 0.0 { n + 1 } else { n };
        (part.id() | node::bits(n) | skin, Mat4::IDENTITY)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::a320::{fus_point, wing_pt, DX, DY};

    #[test]
    fn details_sit_on_our_airframe() {
        let (v, _) = a320_ckmesh::load(a320_ckmesh::OUTER);
        let of = |o: u8| v.iter().filter(move |r| r.obj == o).map(|r| r.pos);
        // anteny i kopuły na grzbiecie: podstawa zanurzona w poszyciu, wierzchołek nad nim
        let top = fus_point(18.0, 0.0).0 + DY;
        let (lo, hi) = of(obj::ANTENNA).filter(|p| p.y > 0.0).fold((9f32, -9f32), |(a, b), p| (a.min(p.y), b.max(p.y)));
        assert!(lo < top && hi > top + 0.05 && hi < top + 0.5, "{lo} {hi} / {top}");
        // pylon: dół w gondoli, góra w skrzydle
        let (lo, hi) = of(obj::PYLON).fold((9f32, -9f32), |(a, b), p| (a.min(p.y), b.max(p.y)));
        assert!(lo < 1.92 + 1.0 + DY && hi > wing_pt(5.77, 0.2, false).y, "{lo} {hi}");
        // owiewki prowadnic zaczynają się pod skrzydłem i kończą za krawędzią spływu
        for (o, z) in [(obj::TRACK_IN, 4.89), (obj::TRACK_MID, 8.3), (obj::TRACK_OUT, 11.92)] {
            assert!(of(o).any(|p| p.x > wing_pt(z, 1.0, true).x + 0.2), "prowadnica {o}");
            assert!(of(o).all(|p| (p.z.abs() - z).abs() < 0.35));
        }
        // z klapami FULL dziób owiewki zostaje pod skrzydłem, a tył opada o co najmniej pół metra
        let full = track_poses(1.0);
        for (k, o) in [obj::TRACK_IN, obj::TRACK_MID, obj::TRACK_OUT].into_iter().enumerate() {
            let left: Vec<Vec3> = of(o).filter(|p| p.z > 0.0).collect();
            let nose = left.iter().copied().min_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
            let tail = left.iter().copied().max_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
            assert!((full[k].transform_point3(nose) - nose).length() < 0.02, "dziób {o}");
            assert!(full[k].transform_point3(tail).y < tail.y - 0.5, "ogon {o}");
        }
        // paski odgromowe tylko na owiewce radaru
        assert!(of(obj::STRIP).all(|p| p.x - DX < crate::model::a320::RADOME_X));
    }
}
