//! Budowanie siatek: powierzchnie z parametrów, lofty z przekrojów, bryły obrotowe i nakładki na poszycie.
//! Każdy kawałek ma własne (gładkie) normalne, więc krawędzie między kawałkami pozostają ostre.

use glam::Vec3;

/// Wierzchołek przekazywany do karty graficznej.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub nrm: [f32; 3],
    /// Kolor (sRGB) i połysk w kanale alfa (0 – mat, 255 – lustro).
    pub col: [u8; 4],
    /// Numer części (podświetlanie i klikanie) i flagi materiału (bity 8+: 1 – metal, 2 – świeci, 4 – szkło).
    pub part: u32,
}

pub const F_METAL: u32 = 1 << 8;
pub const F_EMIT: u32 = 2 << 8;
pub const F_GLASS: u32 = 4 << 8;
/// Poszycie, które znika w przekroju (gondola, osłona rdzenia).
pub const F_SKIN: u32 = 8 << 8;
/// Zamknięta bryła o normalnych skierowanych do wnętrza (zaślepka przekroju).
pub const F_SOLID: u32 = 16 << 8;
/// Widoczne tylko z zewnątrz samolotu (np. czarna maska szyb – z kokpitu przez nią widać).
pub const F_ONESIDE: u32 = 32 << 8;
/// Kontener w ładowni (odsłaniany przy załadunku).
pub const F_CARGO: u32 = 64 << 8;
/// Półprzezroczyste rastrem (paliwo w zbiorniku – widać przez nie dno kesonu).
pub const F_SHEER: u32 = 128 << 8;
/// Płomień (świeci i jest przezroczysty): rysowany osobno, addytywnie, z językami ognia w shaderze.
/// Kolor wierzchołka niesie: r – położenie wzdłuż płomienia (0 nasada, 1 koniec), g/b – cos/sin kąta wokół osi,
/// alfa – ziarno animacji (do 0,5) plus 0,5 dla wewnętrznego, białego rdzenia.
pub const F_FLAME: u32 = F_EMIT | F_GLASS;

/// Faktura z tekstur kokpitu (bity 24–27 numeru części): 0 – brak, 1… – warstwa faktury materiału,
/// kładziona w shaderze rzutem z trzech osi, `T_DECAL` – naklejka (patrz [`Mat::decal`]).
pub const T_SHIFT: u32 = 24;
/// Jasny lakier paneli (drobne plamki, ślady użytkowania).
pub const T_LIGHT: u32 = 1 << T_SHIFT;
/// Ciemna, matowa osłona (rysy, przetarcia).
pub const T_DARK: u32 = 2 << T_SHIFT;
/// Tkanina foteli (niebieska, w gwiazdki).
pub const T_FABRIC: u32 = 3 << T_SHIFT;
/// Szara wyściółka ścian.
pub const T_WALL: u32 = 4 << T_SHIFT;
/// Wykładzina podłogi.
pub const T_FLOOR: u32 = 5 << T_SHIFT;
/// Wyłożenie kabiny pasażerskiej z atlasu kabiny: kolor wierzchołka niesie współrzędne tekstury z dokładnością
/// 16 bitów (u – kanały r i g, v – kanały b i alfa: starszy i młodszy bajt).
pub const T_CABIN: u32 = 13 << T_SHIFT;
/// Lico panelu z atlasu paneli: kolor wierzchołka niesie położenie na licu (r, g: 0–255) i jego numer (b).
pub const T_PANEL: u32 = 14 << T_SHIFT;
/// Naklejka: kolor wierzchołka niesie położenie w naklejce (r, g: 0 albo 255) i jej numer w atlasie (b).
pub const T_DECAL: u32 = 15 << T_SHIFT;

/// Materiał: kolor sRGB, połysk 0–1 i flagi.
#[derive(Clone, Copy, Debug)]
pub struct Mat {
    pub rgb: [u8; 3],
    pub gloss: f32,
    pub flags: u32,
}

// Bity 29–31 nie nachodzą na numer węzła ani warstwę tekstury (scene.wgsl).
#[repr(u32)]
#[derive(Clone, Copy)]
pub enum Finish {
    Paint = 1,
    Rubber = 2,
    Composite = 3,
    Brushed = 4,
    CabinGlass = 5,
    OpticalGlass = 6,
    AcousticLiner = 7,
}

impl Mat {
    pub const fn finish(self, finish: Finish) -> Self {
        Self { flags: (self.flags & 0x1fff_ffff) | ((finish as u32) << 29), ..self }
    }

    pub const fn new(rgb: u32, gloss: f32) -> Self {
        Self { rgb: [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8], gloss, flags: 0 }
    }
    pub const fn metal(rgb: u32, gloss: f32) -> Self {
        Self { rgb: [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8], gloss, flags: F_METAL }
    }
    pub const fn glass(rgb: u32) -> Self {
        Self { rgb: [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8], gloss: 0.97, flags: F_GLASS }
    }
    pub const fn emit(rgb: u32) -> Self {
        Self { rgb: [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8], gloss: 0.0, flags: F_EMIT }
    }
    /// Ten sam materiał z fakturą `t` (`T_LIGHT`, `T_DARK`).
    pub const fn tex(self, t: u32) -> Self {
        Self { flags: self.flags | t, ..self }
    }
    /// Wierzchołek naklejki `id` w jej rogu (u, v ∈ {0, 1}), z połyskiem `gloss`.
    pub const fn decal(id: u8, u: bool, v: bool, gloss: f32) -> Self {
        Self { rgb: [if u { 255 } else { 0 }, if v { 255 } else { 0 }, id], gloss, flags: T_DECAL }
    }
    /// Wierzchołek lica panelu `id` w punkcie (u, v) ∈ [0, 1]² (v = 1 – górna krawędź obrazu).
    pub fn panel(id: u8, u: f32, v: f32, gloss: f32) -> Self {
        let q = |t: f32| (t.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        Self { rgb: [q(u), q(v), id], gloss, flags: T_PANEL }
    }
    fn col(&self) -> [u8; 4] {
        [self.rgb[0], self.rgb[1], self.rgb[2], (self.gloss.clamp(0.0, 1.0) * 255.0) as u8]
    }
}

/// Kawałek siatki przed scaleniem: pozycje, indeksy i (opcjonalnie) kolor każdego wierzchołka.
#[derive(Default, Clone)]
pub struct Piece {
    pub pos: Vec<Vec3>,
    pub idx: Vec<u32>,
    pub cols: Option<Vec<Mat>>,
}

impl Piece {
    /// Powierzchnia na siatce parametrów u × v; `skip(u, v)` – środek kratki, która ma być pominięta.
    pub fn grid(us: &[f32], vs: &[f32], f: impl Fn(f32, f32) -> Vec3, skip: Option<&dyn Fn(f32, f32) -> bool>) -> Self {
        let mut pos = Vec::with_capacity(us.len() * vs.len());
        for &u in us {
            for &v in vs {
                pos.push(f(u, v));
            }
        }
        let nv = vs.len() as u32;
        let mut idx = Vec::new();
        for i in 0..us.len().saturating_sub(1) {
            for j in 0..vs.len().saturating_sub(1) {
                if let Some(s) = skip {
                    if s((us[i] + us[i + 1]) / 2.0, (vs[j] + vs[j + 1]) / 2.0) {
                        continue;
                    }
                }
                let p = i as u32 * nv + j as u32;
                let q = p + nv;
                idx.extend_from_slice(&[p, q, p + 1, p + 1, q, q + 1]);
            }
        }
        Self { pos, idx, cols: None }
    }

    /// Bryła z zamkniętych przekrojów ułożonych kolejno; `caps` zaślepia oba końce wachlarzem ze środka.
    pub fn loft(rows: &[Vec<Vec3>], caps: bool) -> Self {
        let n = rows[0].len() as u32;
        let mut pos: Vec<Vec3> = rows.iter().flatten().copied().collect();
        let mut idx = Vec::new();
        for j in 0..rows.len() as u32 - 1 {
            for i in 0..n {
                let a = j * n + i;
                let b = j * n + (i + 1) % n;
                idx.extend_from_slice(&[a, a + n, b, b, a + n, b + n]);
            }
        }
        if caps {
            for (k, flip) in [(0usize, true), (rows.len() - 1, false)] {
                let row = &rows[k];
                let c = row.iter().copied().sum::<Vec3>() / row.len() as f32;
                let ci = pos.len() as u32;
                pos.push(c);
                // osobne wierzchołki zaślepki (ostra krawędź)
                let base = pos.len() as u32;
                pos.extend(row.iter().copied());
                for i in 0..n {
                    let (a, b) = (base + i, base + (i + 1) % n);
                    if flip { idx.extend_from_slice(&[ci, b, a]) } else { idx.extend_from_slice(&[ci, a, b]) }
                }
            }
        }
        Self { pos, idx, cols: None }
    }

    /// Powierzchnia z zamkniętych przekrojów bez zaślepek, z pominiętymi czworokątami: `skip(j, i)` – czworokąt
    /// między przekrojem `j` i `j + 1`, punktem `i` i następnym (otwory w poszyciu).
    pub fn loft_skip(rows: &[Vec<Vec3>], skip: &dyn Fn(usize, usize) -> bool) -> Self {
        let n = rows[0].len() as u32;
        let pos: Vec<Vec3> = rows.iter().flatten().copied().collect();
        let mut idx = Vec::new();
        for j in 0..rows.len() as u32 - 1 {
            for i in 0..n {
                if skip(j as usize, i as usize) {
                    continue;
                }
                let a = j * n + i;
                let b = j * n + (i + 1) % n;
                idx.extend_from_slice(&[a, a + n, b, b, a + n, b + n]);
            }
        }
        Self { pos, idx, cols: None }
    }

    /// Bryła obrotowa wokół osi x: profil (x, r), `seg` podziałów obwodu, środek osi `c`.
    pub fn revolve(profile: &[(f32, f32)], seg: usize, c: Vec3) -> Self {
        let rows: Vec<Vec<Vec3>> = profile
            .iter()
            .map(|&(x, r)| {
                (0..seg)
                    .map(|k| {
                        let a = k as f32 / seg as f32 * std::f32::consts::TAU;
                        c + Vec3::new(x, r.max(1e-4) * a.cos(), r.max(1e-4) * a.sin())
                    })
                    .collect()
            })
            .collect();
        Self::loft(&rows, false)
    }

    /// Płaski wielokąt (dowolny, także wklęsły) – triangulacja metodą uszu.
    pub fn polygon(pts: &[Vec3], flat: &[[f32; 2]]) -> Self {
        let idx = ear_clip(flat);
        Self { pos: pts.to_vec(), idx, cols: None }
    }

    pub fn tube(a: Vec3, b: Vec3, r: f32, seg: usize) -> Self {
        let d = (b - a).normalize_or_zero();
        let up = if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let u = d.cross(up).normalize();
        let v = d.cross(u);
        let ring = |p: Vec3| -> Vec<Vec3> {
            (0..seg)
                .map(|k| {
                    let t = k as f32 / seg as f32 * std::f32::consts::TAU;
                    p + (u * t.cos() + v * t.sin()) * r
                })
                .collect()
        };
        Self::loft(&[ring(a), ring(b)], true)
    }

    /// Walec (np. koło) o osi `axis` przez środek `c`.
    pub fn cylinder(c: Vec3, axis: Vec3, r: f32, w: f32, seg: usize) -> Self {
        let d = axis.normalize() * (w / 2.0);
        Self::tube(c - d, c + d, r, seg)
    }

    pub fn sphere(c: Vec3, r: f32, seg: usize) -> Self {
        let us: Vec<f32> = (0..=seg).map(|i| i as f32 / seg as f32 * std::f32::consts::PI).collect();
        let vs: Vec<f32> = (0..=seg * 2).map(|i| i as f32 / (seg * 2) as f32 * std::f32::consts::TAU).collect();
        Self::grid(&us, &vs, |u, v| c + Vec3::new(u.sin() * v.cos(), u.cos(), u.sin() * v.sin()) * r, None)
    }

    /// Prostopadłościan (osobne ściany – ostre krawędzie przez osobne kawałki nie są potrzebne przy małych bryłach).
    pub fn cuboid(c: Vec3, half: Vec3) -> Vec<Self> {
        let mut out = Vec::new();
        for axis in 0..3 {
            for s in [-1.0f32, 1.0] {
                let n = Vec3::AXES[axis] * s;
                let (a, b) = (Vec3::AXES[(axis + 1) % 3], Vec3::AXES[(axis + 2) % 3]);
                let cc = c + n * half[axis];
                let (ha, hb) = (a * half[(axis + 1) % 3], b * half[(axis + 2) % 3]);
                let pts = vec![cc - ha - hb, cc + ha - hb, cc + ha + hb, cc - ha + hb];
                let idx = if s > 0.0 { vec![0, 1, 2, 0, 2, 3] } else { vec![0, 2, 1, 0, 3, 2] };
                out.push(Self { pos: pts, idx, cols: None });
            }
        }
        out
    }

    pub fn mirrored_z(&self) -> Self {
        let pos = self.pos.iter().map(|p| Vec3::new(p.x, p.y, -p.z)).collect();
        let idx = self.idx.chunks(3).flat_map(|t| [t[0], t[2], t[1]]).collect();
        Self { pos, idx, cols: self.cols.clone() }
    }

    pub fn flipped(mut self) -> Self {
        for t in self.idx.chunks_mut(3) {
            t.swap(1, 2);
        }
        self
    }

    pub fn transformed(&self, f: impl Fn(Vec3) -> Vec3) -> Self {
        Self { pos: self.pos.iter().map(|&p| f(p)).collect(), idx: self.idx.clone(), cols: self.cols.clone() }
    }
}

/// Triangulacja wielokąta (punkty w płaszczyźnie) metodą obcinania uszu.
pub fn ear_clip(p: &[[f32; 2]]) -> Vec<u32> {
    let n = p.len();
    if n < 3 {
        return Vec::new();
    }
    let area: f32 = (0..n).map(|i| { let (a, b) = (p[i], p[(i + 1) % n]); a[0] * b[1] - b[0] * a[1] }).sum();
    let ccw = area > 0.0;
    let mut rem: Vec<usize> = (0..n).collect();
    let mut out = Vec::new();
    let cross = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let mut guard = 0;
    while rem.len() > 3 && guard < n * n {
        guard += 1;
        let m = rem.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (rem[(i + m - 1) % m], rem[i], rem[(i + 1) % m]);
            let (a, b, c) = (p[ia], p[ib], p[ic]);
            let cr = cross(a, b, c);
            if (cr > 0.0) != ccw || cr.abs() < 1e-9 {
                continue;
            }
            let inside = rem.iter().any(|&k| {
                if k == ia || k == ib || k == ic {
                    return false;
                }
                let q = p[k];
                let (d1, d2, d3) = (cross(a, b, q), cross(b, c, q), cross(c, a, q));
                if ccw { d1 >= 0.0 && d2 >= 0.0 && d3 >= 0.0 } else { d1 <= 0.0 && d2 <= 0.0 && d3 <= 0.0 }
            });
            if inside {
                continue;
            }
            out.extend_from_slice(&[ia as u32, ib as u32, ic as u32]);
            rem.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if rem.len() == 3 {
        out.extend_from_slice(&[rem[0] as u32, rem[1] as u32, rem[2] as u32]);
    }
    if !ccw {
        for t in out.chunks_mut(3) {
            t.swap(1, 2);
        }
    }
    out
}

/// Podział odcinków między punktami granicznymi tak, by krawędzie części wypadały na liniach siatki.
pub fn refine(breaks: &[f32], step: f32) -> Vec<f32> {
    let mut b: Vec<f32> = breaks.to_vec();
    b.sort_by(|a, c| a.total_cmp(c));
    b.dedup_by(|a, c| (*a - *c).abs() < 1e-5);
    let mut out = Vec::new();
    for w in b.windows(2) {
        let n = ((w[1] - w[0]) / step).ceil().max(1.0) as usize;
        for k in 0..n {
            out.push(w[0] + (w[1] - w[0]) * k as f32 / n as f32);
        }
    }
    if let Some(l) = b.last() {
        out.push(*l);
    }
    out
}

pub fn lin(a: f32, b: f32, n: usize) -> Vec<f32> {
    (0..=n).map(|i| a + (b - a) * i as f32 / n as f32).collect()
}

/// Wartość z tabeli (x, y) z interpolacją liniową.
pub fn lerp_table(t: &[(f32, f32)], x: f32) -> f32 {
    if x <= t[0].0 {
        return t[0].1;
    }
    for w in t.windows(2) {
        if x <= w[1].0 {
            let k = (x - w[0].0) / (w[1].0 - w[0].0);
            return w[0].1 + (w[1].1 - w[0].1) * k;
        }
    }
    t[t.len() - 1].1
}

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Zbiór kawałków jednego modelu, gotowy do wysłania na kartę.
#[derive(Default)]
pub struct MeshBuilder {
    pub verts: Vec<Vertex>,
    pub idx: Vec<u32>,
}

impl MeshBuilder {
    /// Dodaje kawałek z gładkimi normalnymi (średnia ważona polem trójkątów).
    pub fn add(&mut self, p: &Piece, mat: Mat, part: u32) {
        let mut nrm = vec![Vec3::ZERO; p.pos.len()];
        for t in p.idx.chunks(3) {
            let (a, b, c) = (p.pos[t[0] as usize], p.pos[t[1] as usize], p.pos[t[2] as usize]);
            let n = (b - a).cross(c - a);
            for &i in t {
                nrm[i as usize] += n;
            }
        }
        let base = self.verts.len() as u32;
        for (i, (&pos, n)) in p.pos.iter().zip(nrm).enumerate() {
            let m = p.cols.as_ref().map(|c| c[i]).unwrap_or(mat);
            self.verts.push(Vertex { pos: pos.to_array(), nrm: n.normalize_or(Vec3::Y).to_array(), col: m.col(), part: part | m.flags });
        }
        self.idx.extend(p.idx.iter().map(|i| i + base));
    }

    pub fn add_all(&mut self, ps: &[Piece], mat: Mat, part: u32) {
        for p in ps {
            self.add(p, mat, part);
        }
    }

    /// Dokłada siatkę lewej strony i jej odbicie; prawa strona dostaje węzły o jeden większe.
    pub fn append_pair(&mut self, left: MeshBuilder) {
        use crate::model::a320::node;
        let (base, n) = (self.verts.len() as u32, left.verts.len() as u32);
        self.verts.extend(&left.verts);
        self.verts.extend(left.verts.iter().map(|v| Vertex {
            pos: [v.pos[0], v.pos[1], -v.pos[2]],
            nrm: [v.nrm[0], v.nrm[1], -v.nrm[2]],
            part: (v.part & !node::bits(511)) | node::bits(node::of(v.part) as u32 + 1),
            ..*v
        }));
        self.idx.extend(left.idx.iter().map(|i| i + base));
        self.idx.extend(left.idx.chunks(3).flat_map(|t| [t[0], t[2], t[1]]).map(|i| i + base + n));
    }

    /// Kawałek i jego odbicie w płaszczyźnie symetrii samolotu.
    pub fn add_sym(&mut self, p: &Piece, mat: Mat, part: u32) {
        self.add(p, mat, part);
        self.add(&p.mirrored_z(), mat, part);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ear_clip_concave() {
        // litera L: 6 wierzchołków → 4 trójkąty
        let p = [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [1.0, 1.0], [1.0, 2.0], [0.0, 2.0]];
        assert_eq!(ear_clip(&p).len(), 12);
        let mut r = p;
        r.reverse();
        assert_eq!(ear_clip(&r).len(), 12);
    }

    #[test]
    fn refine_hits_breaks() {
        let r = refine(&[0.0, 1.0, 1.25], 0.3);
        assert!(r.contains(&1.0) && r.contains(&1.25) && r[0] == 0.0);
    }
}
