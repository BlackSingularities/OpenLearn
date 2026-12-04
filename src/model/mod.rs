//! Modele 3D i wskazywanie ich części kursorem.

pub mod a350;
pub mod apu;
pub mod cabin;
pub mod ck_ctl;
pub mod cockpit;
pub mod engine;
pub mod gear;
pub mod minijet;
pub mod panel_keys;
pub mod world;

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
            let key = (v.part & 0xff, a350::node::of(v.part));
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
        let p = a350::Plane::build();
        let pk = Picker::new(&p.mesh);
        let nodes = vec![Mat4::IDENTITY; a350::node::COUNT];
        let hit = pk.pick(Vec3::new(-20.0, -0.5, 40.0), Vec3::new(0.0, 0.0, -1.0), &nodes);
        assert_eq!(hit.map(|h| h.0), Some(a350::Part::Fuselage.id()));
        let hit = pk.pick(Vec3::new(5.0, 30.0, 18.0), Vec3::new(0.0, -1.0, 0.0), &nodes);
        assert_eq!(hit.map(|h| h.0), Some(a350::Part::Wing.id()));
    }
}
