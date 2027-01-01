//! Modele 3D i wskazywanie ich części kursorem.

pub mod a320;
pub mod a320_air;
pub mod a320_hold;
pub mod a320_apu;
pub mod a320_bayfit;
pub mod a320_cabfit;
pub mod a320_cabin;
pub mod a320_cabcrew;
pub mod a320_cockpit;
pub mod a320_ckmesh;
pub mod a320_ctrl;
pub mod a320_doors;
pub mod a320_flaps;
pub mod a320_gear;
pub mod a320_gearbay;
pub mod a320_lights;
pub mod a320_outer;
pub mod a320_skin;
pub mod a320_structure;
pub mod a320_radar;
pub mod a320_rec;
pub mod a320_elec;
pub mod a320_variant;
pub mod a320_wheel;
pub mod a320_window;
pub mod a320_wing;
pub mod cfm56;

use glam::{Mat4, Vec3};

use crate::geom::{MeshBuilder, F_EMIT};

/// Grupa trójkątów jednej części i jednego węzła z prostopadłościanem otaczającym.
struct Group {
    part: u32,
    node: usize,
    min: Vec3,
    max: Vec3,
    tris: Vec<[Vec3; 3]>,
}

/// Wskazywanie części: promień kursora przecinany z trójkątami (na procesorze, z odrzucaniem grup).
pub struct Picker {
    groups: Vec<Group>,
}

impl Picker {
    pub fn new(m: &MeshBuilder) -> Self {
        let mut map: std::collections::HashMap<(u32, usize), Vec<[Vec3; 3]>> = Default::default();
        for t in m.idx.chunks(3) {
            let v = &m.verts[t[0] as usize];
            if v.part & F_EMIT != 0 {
                continue;
            }
            let key = (v.part & 0xff, a320::node::of(v.part));
            map.entry(key).or_default().push([0, 1, 2].map(|k| Vec3::from(m.verts[t[k] as usize].pos)));
        }
        let groups = map
            .into_iter()
            .flat_map(|((part, node), tris)| {
                // duże grupy dzielone na kawałki – mniej testów trójkątów
                tris.chunks(512)
                    .map(|c| {
                        let (mut min, mut max) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
                        for p in c.iter().flatten() {
                            min = min.min(*p);
                            max = max.max(*p);
                        }
                        Group { part, node, min, max, tris: c.to_vec() }
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        Self { groups }
    }

    /// Najbliższa część trafiona promieniem: (numer części, odległość).
    pub fn pick(&self, o: Vec3, d: Vec3, nodes: &[Mat4]) -> Option<(u32, f32)> {
        let mut best: Option<(u32, f32)> = None;
        for g in &self.groups {
            let m = nodes.get(g.node).copied().unwrap_or(Mat4::IDENTITY);
            if m.determinant().abs() < 1e-9 {
                continue;
            }
            let inv = m.inverse();
            let lo = inv.transform_point3(o);
            let ld = inv.transform_vector3(d);
            let Some(tb) = ray_box(lo, ld, g.min, g.max) else { continue };
            if best.is_some_and(|(_, b)| tb > b) {
                continue;
            }
            for t in &g.tris {
                if let Some(h) = ray_tri(lo, ld, t) {
                    if best.is_none_or(|(_, b)| h < b) {
                        best = Some((g.part, h));
                    }
                }
            }
        }
        best
    }
}

fn ray_box(o: Vec3, d: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let inv = d.recip();
    let a = (min - o) * inv;
    let b = (max - o) * inv;
    let t0 = a.min(b).max_element();
    let t1 = a.max(b).min_element();
    (t1 >= t0.max(0.0)).then_some(t0.max(0.0))
}

/// Möller–Trumbore.
fn ray_tri(o: Vec3, d: Vec3, t: &[Vec3; 3]) -> Option<f32> {
    let e1 = t[1] - t[0];
    let e2 = t[2] - t[0];
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-9 {
        return None;
    }
    let inv = 1.0 / det;
    let s = o - t[0];
    let u = s.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = d.dot(q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let h = e2.dot(q) * inv;
    (h > 1e-4).then_some(h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_fuselage_from_side() {
        let p = a320::Plane::build();
        let pk = Picker::new(&p.mesh);
        let nodes = vec![Mat4::IDENTITY; a320::node::COUNT];
        // nad skrzydłem: promień trafia w bok kadłuba metr nad jego osią (półszerokość tam ok. 1,72 m)
        let hit = pk.pick(Vec3::new(0.0, 1.0, 30.0), Vec3::new(0.0, 0.0, -1.0), &nodes);
        assert_eq!(hit.map(|h| h.0), Some(a320::Part::Fuselage.id()));
        assert!(hit.is_some_and(|h| (h.1 - (30.0 - 1.72)).abs() < 0.05), "{hit:?}");
    }
}
