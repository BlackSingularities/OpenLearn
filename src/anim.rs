//! Scenariusze zakładek: zmiany stanu samolotu rozpisane w czasie, z opisem w dymku.

use crate::lesson::{Anim, SceneState};

/// Wynik scenariusza w chwili `t`: stan docelowy i podpis tego, co się dzieje.
pub struct Beat {
    pub state: SceneState,
    pub caption: Option<&'static str>,
    pub done: bool,
}

impl Anim {
    /// Długość jednego przebiegu (s).
    pub fn duration(self) -> f32 {
        match self {
            Anim::ControlsCycle => 12.0,
            Anim::EngineStart => 20.0,
            Anim::Reverse => 17.0,
        }
    }

    /// Stan w chwili `t` od startu, z bazą `base` (stan zakładki).
    pub fn at(self, t: f32, base: &SceneState) -> Beat {
        let mut s = *base;
        let p = &mut s.plane;
        let done = t >= self.duration();
        let t = t.min(self.duration());
        let caption = match self {
            Anim::ControlsCycle => {
                // statecznik poziomy przestawia się powoli przez cały cykl (trym, ok. ±2,5°)
                p.trim = 0.045 * (t / self.duration() * std::f32::consts::TAU).sin();
                let k = (t / 4.0) as u32;
                let w = (t % 4.0) / 4.0 * std::f32::consts::TAU;
                let v = w.sin();
                match k {
                    0 => {
                        p.roll = v;
                        Some("Lotki: jedna w górę, druga w dół – przechylanie")
                    }
                    1 => {
                        p.pitch = v;
                        Some("Ster wysokości – nos w górę i w dół")
                    }
                    _ => {
                        p.yaw = v;
                        Some("Ster kierunku – nos w lewo i w prawo")
                    }
                }
            }
            Anim::EngineStart => {
                p.thrust = 0.0;
                if t < 4.0 {
                    p.run = 0.25;
                    Some("Rozrusznik na sprężone powietrze z APU rozkręca rdzeń silnika (wał N2)")
                } else if t < 7.0 {
                    p.run = 0.4;
                    Some("Przy ok. 20% obrotów rdzenia komputer silnika otwiera paliwo i włącza iskrowniki")
                } else if t < 14.0 {
                    p.run = 1.0;
                    Some("Płomień grzeje turbinę – silnik przyspiesza sam, rozrusznik się odłącza")
                } else {
                    p.run = 1.0;
                    Some("Bieg jałowy: wentylator ok. 20% obrotów, rdzeń ok. 60% – silnik gotowy")
                }
            }
            Anim::Reverse => {
                p.run = 1.0;
                if t < 3.0 {
                    p.thrust = 0.0;
                    Some("Koła dotknęły pasa – silniki na biegu jałowym")
                } else if t < 6.0 {
                    p.spoilers = 1.0;
                    p.reverser = 1.0;
                    Some("Dźwignie ciągu w pozycji REV – drzwi odwracacza otwierają się")
                } else if t < 11.0 {
                    p.spoilers = 1.0;
                    p.reverser = 1.0;
                    p.thrust = 0.75;
                    Some("Silnik przyspiesza – strumień z wentylatora odbija się od drzwi i leci do przodu, hamując samolot")
                } else if t < 14.0 {
                    p.spoilers = 1.0;
                    p.reverser = 1.0;
                    Some("Przy ok. 130 km/h ciąg wraca na bieg jałowy")
                } else {
                    Some("Drzwi się zamykają, spojlery chowają – samolot kołuje")
                }
            }
        };
        Beat { state: s, caption, done }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::a320::PlaneState;

    #[test]
    fn sequences_end() {
        let base = SceneState { plane: PlaneState::default(), night: false, par: crate::lesson::par_defaults() };
        for a in [Anim::ControlsCycle, Anim::EngineStart, Anim::Reverse] {
            assert!(a.at(a.duration() + 1.0, &base).done);
            assert!(!a.at(0.5, &base).done);
        }
    }
}
