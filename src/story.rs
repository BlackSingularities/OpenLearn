//! Przebiegi etapami (jak w dawnej wersji): lista etapów z tytułem, kolorem, czasem i opisem dla laika. Każdy
//! etap ma własne ujęcie kamery; nakładka pokazuje bieżący etap i listę wszystkich.

/// Etap przebiegu: tytuł, kolor, czas trwania (s), opis.
pub struct Stage {
    pub title: &'static str,
    pub color: [u8; 3],
    pub dur: f32,
    pub text: &'static str,
}

pub const fn st(title: &'static str, color: [u8; 3], dur: f32, text: &'static str) -> Stage {
    Stage { title, color, dur, text }
}

/// Długość całego przebiegu.
pub fn total(stages: &[Stage]) -> f32 {
    stages.iter().map(|s| s.dur).sum()
}

/// Początek etapu `i`.
pub fn start(stages: &[Stage], i: usize) -> f32 {
    stages.iter().take(i).map(|s| s.dur).sum()
}

/// Etap w chwili `t` (−1 – przed startem; liczba etapów – po końcu).
pub fn stage_at(stages: &[Stage], t: f32) -> i32 {
    if stages.is_empty() || t < 0.0 {
        return -1;
    }
    let mut a = 0.0;
    for (i, s) in stages.iter().enumerate() {
        if t < a + s.dur {
            return i as i32;
        }
        a += s.dur;
    }
    stages.len() as i32
}

/// Postęp wewnątrz etapu `i` (0–1).
pub fn in_stage(stages: &[Stage], t: f32, i: usize) -> f32 {
    if t < 0.0 || i >= stages.len() {
        return 0.0;
    }
    ((t - start(stages, i)) / stages[i].dur).clamp(0.0, 1.0)
}

/// Gładkie przejście 0–1.
pub fn sm(x: f32) -> f32 {
    let u = x.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: &[Stage] = &[st("a", [0; 3], 2.0, ""), st("b", [0; 3], 3.0, "")];

    #[test]
    fn stages_follow_each_other() {
        assert_eq!(stage_at(S, -1.0), -1);
        assert_eq!(stage_at(S, 1.0), 0);
        assert_eq!(stage_at(S, 2.5), 1);
        assert_eq!(stage_at(S, 6.0), 2);
        assert!((in_stage(S, 3.5, 1) - 0.5).abs() < 1e-6);
        assert_eq!(total(S), 5.0);
    }
}
