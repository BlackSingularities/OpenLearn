//! Scenariusze zakładek: zmiany stanu samolotu rozpisane w czasie, z opisem w dymku.

use crate::lesson::{Anim, SceneState};

/// Wynik scenariusza w chwili `t`: stan docelowy i podpis tego, co się dzieje.
pub struct Beat {
    pub state: SceneState,
    pub caption: Option<&'static str>,
    pub done: bool,
}

fn ramp(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

impl Anim {
    /// Długość jednego przebiegu (s).
    pub fn duration(self) -> f32 {
        match self {
            Anim::ControlsCycle => 12.0,
            Anim::FlapsCycle => 26.0,
            Anim::Touchdown => 9.0,
            Anim::GearCycle => 24.0,
            Anim::EngineStart => 18.0,
            Anim::LightsSequence => 22.0,
            Anim::DoorCycle => 22.0,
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
            Anim::FlapsCycle => {
                let up = [0.0, 0.2, 0.45, 0.7, 1.0];
                let i = ((t / 3.0) as usize).min(8);
                let idx = if i <= 4 { i } else { 8 - i };
                p.flaps = up[idx];
                Some(match idx {
                    0 => "Klapy 0 – skrzydło gładkie, do szybkiego lotu",
                    1 => "Klapy 1 – wysuwają się sloty na krawędzi natarcia",
                    2 => "Klapy 2 – typowe ustawienie do startu",
                    3 => "Klapy 3 – podejście do lądowania",
                    _ => "FULL – największa siła nośna przy najmniejszej prędkości",
                })
            }
            Anim::Touchdown => {
                p.flaps = 1.0;
                p.thrust = 0.15;
                if t < 3.0 {
                    Some("Tuż nad pasem: klapy w pełni wysunięte, silniki na małym ciągu")
                } else {
                    p.spoilers = 1.0;
                    p.thrust = if t < 6.5 { 0.7 } else { 0.1 };
                    if t < 6.5 { Some("Przyziemienie: wszystkie spojlery w górę, silniki na ciąg wsteczny") } else { Some("Samolot zwalnia – hamulce kół robią resztę") }
                }
            }
            Anim::GearCycle => {
                p.flaps = 0.45;
                if t < 3.0 {
                    Some("Samolot oderwał się od pasa – podwozie jest jeszcze wypuszczone")
                } else if t < 13.0 {
                    p.gear_up = 1.0;
                    Some("Pilot przestawia dźwignię na UP: golenie składają się do kadłuba")
                } else if t < 15.0 {
                    p.gear_up = 1.0;
                    Some("Lot – podwozie schowane, wnęki zamknięte")
                } else {
                    p.gear_up = 0.0;
                    Some("Podejście: dźwignia DOWN – koła wysuwają się i blokują")
                }
            }
            Anim::EngineStart => {
                p.beacon = true;
                s.night = base.night;
                let thrust = 0.03 * ramp(t, 1.0, 5.0) + 0.12 * ramp(t, 6.0, 13.0);
                s.plane.thrust = thrust;
                Some(if t < 1.0 {
                    "Beacon włączony – obsługa wie, że silniki zaraz ruszą"
                } else if t < 5.0 {
                    "Powietrze z APU kręci rozrusznik, wał rdzenia przyspiesza"
                } else if t < 6.5 {
                    "Paliwo i zapłon – w komorze spalania pojawia się płomień"
                } else if t < 13.0 {
                    "Turbina przyspiesza wentylator i sprężarkę"
                } else {
                    "Bieg jałowy – silnik pracuje samodzielnie"
                })
            }
            Anim::LightsSequence => {
                s.night = true;
                p.nav = true;
                Some(if t < 4.0 {
                    "Postój, przygotowanie do lotu: świecą tylko światła pozycyjne"
                } else if t < 9.0 {
                    p.beacon = true;
                    "Przed wypchnięciem i rozruchem: beacon"
                } else if t < 14.0 {
                    p.beacon = true;
                    p.taxi = true;
                    "Kołowanie: reflektor na przedniej goleni"
                } else {
                    p.beacon = true;
                    p.taxi = true;
                    p.strobe = true;
                    p.landing = true;
                    "Wjazd na pas: stroboskopy i reflektory lądowania"
                })
            }
            Anim::DoorCycle => Some(if t < 2.0 {
                "Załoga sprawdza, czy zjeżdżalnia jest rozbrojona – inaczej by się napełniła"
            } else if t < 11.0 {
                p.door = 1.0;
                if t < 4.0 { "Klamka w górę: drzwi unoszą się i wychodzą z zaczepów" } else if t < 6.5 { "Skrzydło drzwi wysuwa się na zewnątrz" } else { "…i obraca do przodu, aż oprze się o kadłub" }
            } else if t < 13.0 {
                p.door = 1.0;
                "Drzwi otwarte – można podstawić rękaw albo schody"
            } else {
                "Zamykanie: ten sam ruch w odwrotnej kolejności"
            }),
        };
        Beat { state: s, caption, done }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::a350::PlaneState;

    #[test]
    fn sequences_end() {
        let base = SceneState { plane: PlaneState::default(), night: false, eng: crate::lesson::eng_defaults() };
        for a in [Anim::ControlsCycle, Anim::FlapsCycle, Anim::Touchdown, Anim::GearCycle, Anim::EngineStart, Anim::LightsSequence, Anim::DoorCycle] {
            assert!(a.at(a.duration() + 1.0, &base).done);
            assert!(!a.at(0.5, &base).done);
        }
        let b = Anim::GearCycle.at(10.0, &base);
        assert_eq!(b.state.plane.gear_up, 1.0);
    }
}
