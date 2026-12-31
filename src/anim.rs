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
            Anim::GearCycle => 16.0,
            Anim::Steering => 12.0,
            Anim::DoorOpen => 12.0,
            Anim::CargoOpen => 12.0,
            Anim::LightsSequence => 30.0,
            Anim::ApuStart => 16.0,
            Anim::Loading => 16.0,
            Anim::Sidestick => 12.0,
            Anim::ThrustLevers => 14.0,
            Anim::FlapsSequence => 24.0,
            Anim::GroundSpoilers => 12.0,
            Anim::PowerUp => 22.0,
            Anim::Pushback | Anim::Takeoff | Anim::Cruise | Anim::Landing | Anim::Arrival => crate::flight::duration(self),
        }
    }

    /// Stan w chwili `t` od startu, z bazą `base` (stan zakładki).
    pub fn at(self, t: f32, base: &SceneState) -> Beat {
        let mut s = *base;
        let p = &mut s.plane;
        let done = t >= self.duration();
        let t = t.min(self.duration());
        let caption = match self {
            Anim::Pushback | Anim::Takeoff | Anim::Cruise | Anim::Landing | Anim::Arrival => {
                let c = crate::flight::at(self, t, &mut s);
                return Beat { state: s, caption: c, done };
            }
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
            Anim::GearCycle => {
                p.air = 1.0;
                p.run = 1.0;
                p.thrust = 0.6;
                if t < 2.0 {
                    Some("Samolot oderwał się od pasa – pilot przestawia dźwignię podwozia na UP")
                } else if t < 8.0 {
                    p.gear_up = 1.0;
                    Some("Drzwi wnęki przedniej się otwierają, golenie chowają się: przednia do przodu, główne do środka")
                } else if t < 10.0 {
                    p.gear_up = 1.0;
                    Some("Podwozie schowane – koła główne zostają w owiewce odkryte, drzwi wnęki przedniej zamknięte")
                } else {
                    Some("Przed lądowaniem dźwignia DOWN – podwozie wypada i blokuje się w pozycji wypuszczonej")
                }
            }
            Anim::Steering => {
                let w = (t / self.duration() * std::f32::consts::TAU).sin();
                p.steer = w;
                Some(if w.abs() < 0.3 { "Koła przednie prosto" } else if w > 0.0 { "Skręt w lewo – pilot kręci małym kółkiem (tillerem) przy fotelu" } else { "Skręt w prawo – koła główne się nie skręcają, samolot obraca się wokół nich" })
            }
            Anim::DoorOpen => {
                if t < 2.0 {
                    Some("Drzwi są zamknięte i zablokowane – kadłub jest szczelny")
                } else if t < 5.0 {
                    p.door = 0.25;
                    Some("Klamka w górę: drzwi unoszą się i wysuwają na zewnątrz z otworu")
                } else {
                    p.door = 1.0;
                    Some("Drzwi obracają się na ramieniu do przodu i opierają o kadłub")
                }
            }
            Anim::CargoOpen => {
                if t < 2.0 {
                    Some("Luki ładowni po prawej stronie, nisko – na wysokości wózków bagażowych")
                } else {
                    p.cargo = 1.0;
                    Some("Luk unosi się na zawiasie górnej krawędzi – napęd hydrauliczny z ręcznej pompki albo elektrycznej")
                }
            }
            Anim::LightsSequence => {
                p.nav = true;
                if t < 5.0 {
                    Some("Postój: świecą tylko światła pozycyjne – czerwone z lewej, zielone z prawej, białe z tyłu")
                } else if t < 10.0 {
                    p.beacon = true;
                    p.logo = true;
                    Some("Przed uruchomieniem silników – czerwony beacon: uwaga, silniki zaraz ruszą")
                } else if t < 16.0 {
                    p.beacon = true;
                    p.logo = true;
                    p.taxi = true;
                    p.turnoff = true;
                    p.run = 1.0;
                    Some("Kołowanie: światło kołowania i światła zjazdu z pasa na goleni przedniej")
                } else if t < 24.0 {
                    p.beacon = true;
                    p.logo = true;
                    p.taxi = true;
                    p.turnoff = true;
                    p.strobe = true;
                    p.landing = true;
                    p.run = 1.0;
                    Some("Wejście na pas: białe stroboskopy i światła lądowania – samolot dobrze widać z daleka")
                } else {
                    p.beacon = true;
                    p.strobe = true;
                    p.wing_light = true;
                    p.run = 1.0;
                    Some("Reflektory krawędzi natarcia – w nocy załoga sprawdza nimi, czy na skrzydle nie osiada lód")
                }
            }
            Anim::ApuStart => {
                if t < 3.0 {
                    Some("APU wyłączone – samolot zasila z lotniska albo z akumulatorów")
                } else if t < 6.0 {
                    p.apu = 0.3;
                    Some("Klapa wlotu powietrza otwiera się na prawej burcie stożka ogonowego")
                } else {
                    p.apu = 1.0;
                    Some("APU pracuje: daje prąd i sprężone powietrze do klimatyzacji i rozruchu silników")
                }
            }
            Anim::Sidestick => {
                let k = (t / 4.0) as u32;
                let v = ((t % 4.0) / 4.0 * std::f32::consts::TAU).sin();
                match k {
                    0 => {
                        p.roll = v;
                        p.bank = v * 30f32.to_radians();
                        Some("Sidestick w lewo i w prawo – samolot przechyla się, horyzont na PFD się obraca")
                    }
                    1 => {
                        p.pitch = v;
                        p.att_pitch = v * 8f32.to_radians();
                        Some("Sidestick do siebie i od siebie – nos w górę i w dół")
                    }
                    _ => {
                        p.yaw = v;
                        Some("Pedały orczyka – ster kierunku; na ziemi także hamulce kół")
                    }
                }
            }
            Anim::ThrustLevers => {
                p.run = 1.0;
                if t < 3.0 {
                    p.thrust = 0.0;
                    Some("Dźwignie ciągu na biegu jałowym (IDLE) – silniki pracują, ale prawie nie pchają")
                } else if t < 7.0 {
                    p.thrust = 0.5;
                    Some("Do przodu: rośnie N1 na górnym ekranie ECAM")
                } else if t < 11.0 {
                    p.thrust = 1.0;
                    Some("Do oporu – TOGA, pełny ciąg do startu")
                } else {
                    p.thrust = 0.7;
                    Some("Po starcie dźwignie wracają na CL – dalej ciągiem steruje autopilot (A/THR)")
                }
            }
            Anim::FlapsSequence => {
                let steps: [(f32, &str); 7] = [
                    (0.0, "Klapy schowane – skrzydło cienkie i gładkie, do szybkiego lotu"),
                    (0.2, "Położenie 1 – najpierw wysuwają się sloty na przedniej krawędzi"),
                    (0.4, "1+F – do startu: sloty i trochę klap"),
                    (0.6, "Położenie 2 – klapy jadą do tyłu, skrzydło robi się większe"),
                    (0.8, "Położenie 3 – można już lądować"),
                    (1.0, "FULL – do lądowania: najwięcej siły nośnej, samolot leci wolno"),
                    (0.0, "Po starcie klapy chowa się stopniowo, gdy samolot nabiera prędkości"),
                ];
                let (v, c) = steps[((t / 3.5) as usize).min(6)];
                p.flaps = v;
                Some(c)
            }
            Anim::GroundSpoilers => {
                p.flaps = 1.0;
                p.run = 1.0;
                if t < 3.0 {
                    p.spoilers = 0.0;
                    Some("Podejście: spoilery leżą płasko na skrzydle")
                } else if t < 9.0 {
                    p.spoilers = 1.0;
                    p.reverser = if t > 4.0 { 1.0 } else { 0.0 };
                    Some("Przyziemienie: wszystkie spoilery stają dęba – skrzydło przestaje nieść, koła mocno dociśnięte do pasa")
                } else {
                    p.spoilers = 0.0;
                    Some("Po zwolnieniu spoilery się chowają")
                }
            }
            Anim::PowerUp => {
                p.thrust = 0.0;
                if t < 4.0 {
                    p.run = 0.0;
                    p.apu = 0.0;
                    Some("Silniki i APU stoją – samolot ma tylko prąd z płyty lotniska")
                } else if t < 11.0 {
                    p.run = 0.0;
                    p.apu = 1.0;
                    Some("APU rusza: daje prąd i sprężone powietrze, jeszcze bez hydrauliki")
                } else if t < 18.0 {
                    p.run = 1.0;
                    p.apu = 1.0;
                    Some("Silniki pracują: ich generatory biorą prąd na siebie, pompy dają ciśnienie w hydraulice")
                } else {
                    p.run = 1.0;
                    p.apu = 0.0;
                    Some("APU wyłączone – wszystko zasilają silniki")
                }
            }
            Anim::Loading => {
                p.cargo = 1.0;
                p.load = ((t - 2.0) / 11.0).clamp(0.0, 1.0);
                if t < 2.0 {
                    p.load = 0.0;
                    Some("Ładownie są puste, luki otwarte – podjeżdża podnośnik z kontenerami")
                } else if t < 13.0 {
                    Some("Kontenery wjeżdżają przez luk i przesuwają się po rolkach w podłodze na swoje miejsce")
                } else {
                    Some("Załadowane: 3 kontenery z przodu, 4 z tyłu i bagaż luzem w ostatniej ładowni")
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
        for a in [Anim::ControlsCycle, Anim::EngineStart, Anim::Reverse, Anim::GearCycle, Anim::Steering, Anim::DoorOpen, Anim::CargoOpen, Anim::LightsSequence, Anim::ApuStart, Anim::Loading, Anim::Sidestick, Anim::ThrustLevers, Anim::FlapsSequence, Anim::GroundSpoilers, Anim::PowerUp, Anim::Pushback, Anim::Takeoff, Anim::Cruise, Anim::Landing, Anim::Arrival] {
            assert!(a.at(a.duration() + 1.0, &base).done);
            assert!(!a.at(0.5, &base).done);
        }
    }
}
