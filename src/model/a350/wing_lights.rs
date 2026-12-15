use super::*;
use crate::geom::Finish;

pub(super) const ROWS: usize = 90;
pub(super) const SECTORS: usize = 96;
const ID: u32 = Part::Lights.id();
const RIM: Mat = Mat::metal(0x9caab5, 0.79);
const WELL: Mat = Mat::new(0x101b26, 0.35);
const COVER: Mat = Mat::glass(0x88afc6).finish(Finish::OpticalGlass);

#[derive(Clone, Copy)]
struct Window {
    end: usize,
    half: i32,
    aft: bool,
}
const FRONT: Window = Window {
    end: 20,
    half: 6,
    aft: false,
};
const REAR: Window = Window {
    end: 10,
    half: 11,
    aft: true,
};
const START: usize = 2;

fn span(row: f32) -> f32 {
    W_TIP + W_WL * row / ROWS as f32
}

impl Window {
    fn sector(self) -> i32 {
        if self.aft {
            SECTORS as i32 / 2
        } else {
            0
        }
    }

    fn skin(self, row: f32, col: f32) -> Vec3 {
        let i = (self.sector() as f32 + col).rem_euclid(SECTORS as f32);
        let s = 0.5 - 0.5 * (i * std::f32::consts::TAU / SECTORS as f32).cos();
        Surf::Wing.pt(span(row), s, i < SECTORS as f32 * 0.5)
    }

    fn edge(self, row: f32) -> Vec3 {
        Surf::Wing.mid(span(row), if self.aft { 1.0 } else { 0.0 })
    }

    fn build(self, m: &mut MeshBuilder) {
        let rows = lin(START as f32, self.end as f32, self.end - START);
        let cols = lin(-self.half as f32, self.half as f32, self.half as usize * 2);
        // Każdy punkt obwodu odpowiada wierzchołkowi wycięcia w poszyciu.
        let mut border = vec![];
        for pair in rows.windows(2) {
            border.push((pair[0], cols[0]));
        }
        for pair in cols.windows(2) {
            border.push((self.end as f32, pair[0]));
        }
        for pair in rows.windows(2).rev() {
            border.push((pair[1], self.half as f32));
        }
        for pair in cols.windows(2).rev() {
            border.push((rows[0], pair[1]));
        }
        let mid = (START + self.end) as f32 * 0.5;
        let ring = |scale: f32| -> Vec<Vec3> {
            border
                .iter()
                .map(|&(r, c)| {
                    if scale == 1.0 {
                        return self.skin(r, c);
                    }
                    let x = (r - mid) / (mid - rows[0]);
                    let y = c / self.half as f32;
                    let k = scale / (x.powi(8) + y.powi(8)).powf(0.125);
                    self.skin(mid + (r - mid) * k, c * k)
                })
                .collect()
        };
        m.add_sym(&Piece::loft(&[ring(1.0), ring(0.96)], false), RIM, ID);
        m.add_sym(&Piece::loft(&[ring(0.96), ring(0.90)], false), WELL, ID);
        let glass: Vec<_> = lin(0.90, 0.0, 18).into_iter().map(ring).collect();
        m.add_sym(&Piece::loft(&glass, false), COVER, ID);
        let depth = if self.aft { -0.33 } else { 0.17 };
        let back: Vec<_> = border
            .iter()
            .map(|&(r, c)| {
                let pt = self.skin(r, c);
                Vec3::new(self.edge(r).x + depth, pt.y, pt.z)
            })
            .collect();
        m.add_sym(&Piece::loft(&[ring(1.0), back], false), WELL, ID);
        m.add_sym(
            &Piece::grid(
                &rows,
                &[-1.0, 1.0],
                |r, v| {
                    let pt = self.skin(r, v * self.half as f32);
                    Vec3::new(self.edge(r).x + depth, pt.y, pt.z)
                },
                None,
            ),
            WELL,
            ID,
        );
    }
}

// Usuwamy tylko czworokąty powierzchni loftu, pozostawiając obie zaślepki.
pub(super) fn cut(piece: &mut Piece) {
    let caps = piece.idx.split_off(ROWS * SECTORS * 6);
    let skin = std::mem::take(&mut piece.idx);
    for quad in skin.chunks_exact(6) {
        let row = quad[0] as usize / SECTORS;
        let col = (quad[0] as usize % SECTORS) as i32;
        if ![FRONT, REAR].iter().any(|w| {
            (START..w.end).contains(&row)
                && (col - w.sector() + w.half).rem_euclid(SECTORS as i32) < 2 * w.half
        }) {
            piece.idx.extend_from_slice(quad);
        }
    }
    piece.idx.extend(caps);
}

pub(crate) fn nav() -> Vec3 {
    FRONT.edge(7.0)
}
pub(crate) fn strobe() -> Vec3 {
    FRONT.edge(15.0)
}

pub(crate) fn aft(pos: Vec3) -> bool {
    pos.x > (strobe().x + REAR.edge(6.0).x) * 0.5
}

pub(super) fn sources() -> impl Iterator<Item = (Vec3, [u8; 3], u32)> {
    [1.0, -1.0].into_iter().enumerate().flat_map(|(i, sign)| {
        let mirror = Vec3::new(1.0, 1.0, sign);
        let tint = if i == 0 { [255, 29, 12] } else { [5, 255, 164] };
        [
            (nav() * mirror, tint, node::NAV[i]),
            (strobe() * mirror, [218, 238, 255], node::STROBE),
            (REAR.edge(6.0) * mirror, [218, 238, 255], node::STROBE),
        ]
    })
}

pub(super) fn build(m: &mut MeshBuilder) {
    FRONT.build(m);
    REAR.build(m);
    optics(m);
}

fn optics(m: &mut MeshBuilder) {
    for (window, center, count, step, radius, nav) in [
        (FRONT, 7.0, 4, 1.65, 0.034, true),
        (FRONT, 15.0, 3, 2.25, 0.039, false),
        (REAR, 6.0, 5, 1.25, 0.016, false),
    ] {
        for j in 0..count {
            let row = center + (j as f32 - (count - 1) as f32 * 0.5) * step;
            let st = Surf::Wing.st(span(row));
            let (origin, axis) = if window.aft {
                (Surf::Wing.mid(span(row), 0.90), -Vec3::X)
            } else {
                let along = window.edge(row + 0.1) - window.edge(row - 0.1);
                (
                    // Osadzenie względem środka profilu uwzględnia jego krzywiznę.
                    Surf::Wing.mid(span(row), 0.084 / st.c),
                    st.n.cross(along).normalize(),
                )
            };
            let tangent = axis.cross(st.n);
            let lens = |profile: &[(f32, f32)]| {
                Piece::revolve(profile, 32, Vec3::ZERO)
                    .transformed(|q| origin + radius * (axis * q.x + st.n * q.y + tangent * q.z))
            };
            // Matowe gniazdo zasłania korpus. Odsłonięty jest tylko rant lustra.
            m.add_sym(
                &lens(&[(1.55, 1.0), (0.28, 1.06), (0.09, 1.03), (0.09, 1.0)]),
                WELL,
                ID,
            );
            m.add_sym(
                &lens(&[(0.09, 1.0), (0.06, 1.0), (0.0, 0.94), (0.04, 0.84)]),
                RIM,
                ID,
            );
            m.add_sym(
                &lens(&[
                    (0.04, 0.84),
                    (0.42, 0.75),
                    (0.65, 0.58),
                    (0.78, 0.28),
                    (0.79, 0.0),
                ]),
                Mat::metal(0xe4eff7, 0.94),
                ID,
            );
            for i in 0..2 {
                let side = |pc: Piece| if i == 0 { pc } else { pc.mirrored_z() };
                let (off, on, nd) = if nav {
                    if i == 0 {
                        (0xa4160b, 0xff1708, node::NAV[i])
                    } else {
                        (0x008661, 0x04ff99, node::NAV[i])
                    }
                } else {
                    (0xc8d7e0, 0xf4faff, node::STROBE)
                };
                m.add(
                    &side(lens(&[(0.45, 0.0), (0.49, 0.25), (0.74, 0.38)])),
                    Mat::new(off, 0.86),
                    ID,
                );
                m.add(
                    &side(lens(&[(0.03, 0.0), (0.09, 0.55), (0.25, 0.77)])),
                    Mat::emit(on),
                    ID | node::bits(nd),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optics_stay_below_both_sides_of_the_cover() {
        let mut mesh = MeshBuilder::default();
        optics(&mut mesh);
        let mut clearance = f32::INFINITY;
        for v in mesh.verts {
            let mut p = Vec3::from_array(v.pos);
            p.z = p.z.abs();
            // Znajdź przekrój prostopadły do lokalnego łuku wingletu.
            let (mut lo, mut hi) = (W_TIP, W_REND);
            for _ in 0..22 {
                let r = (lo + hi) * 0.5;
                let st = Surf::Wing.st(r);
                if (p.z - st.z) * st.n.y > (p.y - st.y) * st.n.z {
                    lo = r;
                } else {
                    hi = r;
                }
            }
            let st = Surf::Wing.st(lo);
            let s = (p.x - st.x) / st.c;
            assert!((0.0..1.0).contains(&s));
            let top = Surf::Wing.pt(lo, s, true);
            let bottom = Surf::Wing.pt(lo, s, false);
            clearance = clearance
                .min((top - p).dot(st.n))
                .min((p - bottom).dot(st.n));
        }
        assert!(clearance >= 0.004, "clearance = {clearance} m");
    }

    #[test]
    fn windows_follow_cut_edges() {
        let wing = wing_detail::winglet();
        let removed = (FRONT.end - START) * FRONT.half as usize * 2
            + (REAR.end - START) * REAR.half as usize * 2;
        assert_eq!(wing.idx.len(), (ROWS * SECTORS - removed + SECTORS) * 6);
        for w in [FRONT, REAR] {
            for row in START..=w.end {
                for col in -w.half..=w.half {
                    let i = (w.sector() + col).rem_euclid(SECTORS as i32) as usize;
                    let k = row * SECTORS + i;
                    assert!(wing.pos[k].distance(w.skin(row as f32, col as f32)) < 1e-5);
                    let border = row == START || row == w.end || col.abs() == w.half;
                    assert_eq!(wing.idx.contains(&(k as u32)), border);
                }
            }
        }
    }

    #[test]
    fn lights_are_mirrored_and_independently_switched() {
        let lamps: Vec<_> = sources().collect();
        assert_eq!(lamps.len(), 6);
        for i in 0..3 {
            assert_eq!(lamps[i].0 * Vec3::new(1.0, 1.0, -1.0), lamps[i + 3].0);
        }
        assert_eq!(lamps[0].2, node::NAV[0]);
        assert_eq!(lamps[3].2, node::NAV[1]);
        assert!(lamps[0].1[0] > lamps[0].1[1] && lamps[3].1[1] > lamps[3].1[0]);
        for i in [1, 2, 4, 5] {
            assert_eq!(lamps[i].2, node::STROBE);
        }
    }
}
