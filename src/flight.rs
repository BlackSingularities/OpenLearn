//! Cykl lotu A320 na lotnisku z shadera (pas 09/27 długości 3 km, droga równoległa, łącznik A1, zjazd
//! i płyta ze stanowiskiem): wypychanie i rozruch, kołowanie i start, przelot, podejście i lądowanie,
//! wjazd na stanowisko. Samolot stoi w środku sceny – rusza się lotnisko pod nim (parametry `EP::Apt*`).
//!
//! Układ lotniska: u – wzdłuż pasa (próg 09 w u = 0), v – w lewo od kierunku 09, metry; kurs 0 – na wschód
//! (wzdłuż +u). Liczby ruchu są przybliżone: rozbieg ok. 2,3 m/s², rotacja przy ok. 145 węzłach,
//! ścieżka podejścia 3°, hamowanie ok. 2 m/s². Czas kołowania i przelotu jest skrócony.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::Vec3;

use crate::lesson::{Anim, SceneState, EP};
use crate::model::a320::GROUND;

/// Odcinek drogi: prosty albo łuk (środek, promień, kąt początku i końca).
#[derive(Clone, Copy)]
pub(crate) enum Seg {
    Line([f32; 2], [f32; 2]),
    Arc([f32; 2], f32, f32, f32),
}

impl Seg {
    fn len(self) -> f32 {
        match self {
            Seg::Line(a, b) => ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt(),
            Seg::Arc(_, r, a0, a1) => r * (a1 - a0).abs(),
        }
    }
    /// Punkt i kierunek jazdy (kąt) po przejechaniu `d` metrów odcinka; skręt: +1 w lewo, −1 w prawo, 0 prosto.
    fn at(self, d: f32) -> ([f32; 2], f32, f32) {
        let f = (d / self.len()).clamp(0.0, 1.0);
        match self {
            Seg::Line(a, b) => ([a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f], (b[1] - a[1]).atan2(b[0] - a[0]), 0.0),
            Seg::Arc(c, r, a0, a1) => {
                let a = a0 + (a1 - a0) * f;
                let s = (a1 - a0).signum();
                ([c[0] + r * a.cos(), c[1] + r * a.sin()], a + s * FRAC_PI_2, s)
            }
        }
    }
}

pub(crate) fn path_len(p: &[Seg]) -> f32 {
    p.iter().map(|s| s.len()).sum()
}

pub(crate) fn path_at(p: &[Seg], mut d: f32) -> ([f32; 2], f32, f32) {
    for (i, s) in p.iter().enumerate() {
        let l = s.len();
        if d <= l || i == p.len() - 1 {
            return s.at(d);
        }
        d -= l;
    }
    unreachable!()
}

/// Wypychanie: tyłem wzdłuż linii stanowiska, potem po łuku na drogę równoległą (nos na zachód).
const PUSH: [Seg; 2] = [Seg::Line([1560.0, -303.4], [1560.0, -214.0]), Seg::Arc([1594.0, -214.0], 34.0, PI, FRAC_PI_2)];
const TAXI_OUT: [Seg; 1] = [Seg::Line([1594.0, -180.0], [1500.0, -180.0])];
/// Łącznik A1 i wjazd na pas w kierunku 09.
const LINEUP: [Seg; 3] = [Seg::Line([40.0, -110.0], [40.0, -36.0]), Seg::Arc([76.0, -36.0], 36.0, PI, FRAC_PI_2), Seg::Line([76.0, 0.0], [4200.0, 0.0])];
/// Podejście i dobieg na pasie 09, zjazd na końcu pasa.
pub(crate) const ROLLOUT: [Seg; 3] = [Seg::Line([-1200.0, 0.0], [1800.0, 0.0]), Seg::Arc([1800.0, -50.0], 50.0, FRAC_PI_2, 0.0), Seg::Line([1850.0, -50.0], [1850.0, -160.0])];
/// Wjazd na stanowisko z drogi równoległej.
const STAND_IN: [Seg; 3] = [Seg::Line([1720.0, -180.0], [1594.0, -180.0]), Seg::Arc([1594.0, -214.0], 34.0, FRAC_PI_2, PI), Seg::Line([1560.0, -214.0], [1560.0, -303.4])];

/// Stanowisko postojowe (koło przednie na linii stopu, nos na południe).
pub const STAND: [f32; 3] = [1560.0, -303.4, -FRAC_PI_2];

/// Płynne 0–1 między t0 a t1 (rusza i staje łagodnie).
fn ease(t: f32, t0: f32, t1: f32) -> f32 {
    let x = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

fn place(s: &mut SceneState, uv: [f32; 2], h: f32, alt: f32) {
    s.par[EP::Apt as usize] = 1.0;
    s.par[EP::AptU as usize] = uv[0];
    s.par[EP::AptV as usize] = uv[1];
    s.par[EP::AptH as usize] = h;
    s.par[EP::AptAlt as usize] = alt;
}

/// Ustawia samolot na drodze `p` po `d` metrach (przodem albo tyłem); zwraca znak skrętu.
fn drive(s: &mut SceneState, p: &[Seg], d: f32, backward: bool) -> f32 {
    let (uv, h, turn) = path_at(p, d.clamp(0.0, path_len(p)));
    place(s, uv, if backward { h + PI } else { h }, 0.0);
    turn
}

/// Oś obrotu samolotu przy rotacji i wyrównaniu: punkt styku kół podwozia głównego z ziemią.
fn main_gear() -> Vec3 {
    Vec3::new(17.84 - 18.0, GROUND, 0.0)
}

pub fn duration(a: Anim) -> f32 {
    match a {
        Anim::Pushback => 46.0,
        Anim::Takeoff => 86.0,
        Anim::Cruise => 30.0,
        Anim::Landing => 82.0,
        Anim::Arrival => 56.0,
        _ => 0.0,
    }
}

/// Stan w chwili `t` scenariusza cyklu lotu.
pub fn at(a: Anim, t: f32, s: &mut SceneState) -> Option<&'static str> {
    let deg = |d: f32| d.to_radians();
    s.plane.pivot = main_gear();
    s.plane.nav = true;
    match a {
        Anim::Pushback => {
            let p = &mut s.plane;
            p.apu = 1.0;
            p.tug = 1.0;
            p.door = if t < 3.0 { 1.0 } else { 0.0 };
            p.beacon = t >= 4.0;
            p.run = if t >= 18.0 { 1.0 } else { 0.0 };
            if t < 38.0 {
                let d = path_len(&PUSH) * ease(t, 8.0, 32.0);
                drive(s, &PUSH, d, true);
            } else {
                drive(s, &TAXI_OUT, 40.0 * ease(t, 38.0, 46.0), false);
            }
            let p = &mut s.plane;
            if t >= 34.0 {
                p.tug = 2.0;
            }
            if t >= 38.0 {
                p.apu = 0.0;
                p.taxi = true;
                p.turnoff = true;
                p.flaps = 0.4;
            }
            Some(if t < 4.0 {
                "Wszyscy na pokładzie – drzwi się zamykają; APU daje prąd i sprężone powietrze"
            } else if t < 8.0 {
                "Czerwony beacon: uwaga, zaraz ruszą silniki i samolot"
            } else if t < 18.0 {
                "Holownik wypycha samolot tyłem – samolot nie ma biegu wstecznego"
            } else if t < 32.0 {
                "W czasie wypychania piloci uruchamiają silniki – najpierw jeden, potem drugi"
            } else if t < 38.0 {
                "Holownik odczepia dyszel i odjeżdża – mechanik pokazuje pilotom, że wszystko zdjęte"
            } else {
                "Kołowanie: światło kołowania, klapy ustawione do startu (1+F), APU wyłączone"
            })
        }
        Anim::Takeoff => {
            let p = &mut s.plane;
            p.run = 1.0;
            p.beacon = true;
            p.flaps = 0.4;
            p.taxi = true;
            if t < 24.0 {
                let d = if t < 6.0 { 18.0 * ease(t, 0.0, 6.0) } else { 18.0 + (154.5 - 18.0) * ease(t, 10.0, 24.0) };
                let turn = drive(s, &LINEUP, d, false);
                let p = &mut s.plane;
                p.steer = turn * 0.6;
                p.strobe = t >= 10.0;
                p.landing = t >= 10.0;
                return Some(if t < 6.0 {
                    "Przed pasem samolot staje przy linii oczekiwania i czeka na zgodę wieży"
                } else if t < 10.0 {
                    "Wieża: „cleared for takeoff” – zgoda na start"
                } else {
                    "Wjazd na pas: stroboskopy i światła lądowania – samolot dobrze widać z daleka"
                });
            }
            p.strobe = true;
            p.landing = true;
            p.thrust = 1.0;
            let tau = (t - 27.0).max(0.0);
            // rozbieg: 2,3 m/s²; rotacja 3°/s od VR, oderwanie przy ok. 9,5°
            let (tr, tlo) = (32.0f32, 35.17f32);
            let d_lo = 1.15 * tlo * tlo;
            let (d, alt) = if tau < tlo {
                (1.15 * tau * tau, 0.0)
            } else {
                let k = tau - tlo;
                let alt = if k < 2.5 { 2.0 * k * k } else { 12.5 + 10.0 * (k - 2.5) };
                (d_lo + 81.0 * k, alt)
            };
            let (uv, h, _) = path_at(&LINEUP, 154.5 + d);
            place(s, uv, h, alt);
            let p = &mut s.plane;
            p.att_pitch = deg((3.0 * (tau - tr)).clamp(0.0, 15.0));
            p.pitch = if tau > tr && tau < tlo + 3.0 { -0.35 } else { 0.0 };
            let k = tau - tlo;
            p.air = if k > 0.0 { 1.0 } else { 0.0 };
            p.gear_up = if k > 4.0 { 1.0 } else { 0.0 };
            if k > 12.0 {
                p.thrust = 0.85;
            }
            if k > 18.0 {
                p.flaps = 0.2;
                p.taxi = false;
            }
            Some(if t < 27.0 {
                "TOGA: dźwignie ciągu do oporu, silniki rozpędzają się do pełnej mocy"
            } else if tau < 20.0 {
                "Rozbieg – samolot przyspiesza o ok. 8 km/h co sekundę"
            } else if tau < tr {
                "V1: od tej chwili start trzeba dokończyć, nawet gdyby zawiódł silnik"
            } else if k < 0.0 {
                "VR (ok. 270 km/h): pilot ciągnie sidestick – nos idzie w górę"
            } else if k < 12.0 {
                "Samolot w powietrzu – wznosi się, więc podwozie idzie w górę"
            } else {
                "Ciąg na CL (wznoszenie), klapy chowane stopniowo – dalej prowadzi autopilot"
            })
        }
        Anim::Cruise => {
            place(s, [0.0, 0.0], 0.0, 11000.0);
            let p = &mut s.plane;
            p.air = 1.0;
            p.gear_up = 1.0;
            p.run = 1.0;
            p.thrust = 0.6;
            p.beacon = true;
            p.strobe = true;
            p.att_pitch = deg(2.5);
            p.bank = deg(20.0) * ease(t, 10.0, 13.0) * (1.0 - ease(t, 17.0, 20.0));
            Some(if t < 10.0 {
                "Przelot na wysokości ok. 11 km z prędkością ok. 830 km/h – leci autopilot"
            } else if t < 20.0 {
                "Zmiana kursu: autopilot przechyla samolot łagodnie, o ok. 20°"
            } else {
                "W godzinę lotu A320 spala ok. 2,5 tony paliwa; piloci pilnują trasy, pogody i paliwa"
            })
        }
        Anim::Landing => {
            let p = &mut s.plane;
            p.run = 1.0;
            p.beacon = true;
            p.flaps = 1.0;
            let td = 23.5f32;
            let (d, alt, pitch) = if t < td {
                let u = -1200.0 + 70.0 * t;
                let glide = ((430.0 - u) * 3f32.to_radians().tan()).max(0.0);
                let alt = if t < 20.8 { glide } else { 9.0 * (1.0 - (t - 20.8) / 2.7).powi(2) };
                (u + 1200.0, alt, 2.5 + 2.5 * ease(t, 20.8, td))
            } else {
                let tau = t - td;
                let stop = (70.0 - 12.0) / 2.1;
                let d = if tau < stop { 70.0 * tau - 1.05 * tau * tau } else { 70.0 * stop - 1.05 * stop * stop + 12.0 * (tau - stop) };
                (1630.0 + d, 0.0, 5.0 * (1.0 - ease(t, 24.0, 27.0)))
            };
            let turn = drive(s, &ROLLOUT, d, false);
            s.par[EP::AptAlt as usize] = alt;
            let p = &mut s.plane;
            p.att_pitch = deg(pitch);
            p.air = if t < td { 1.0 } else { 0.0 };
            p.steer = turn * 0.5;
            let off = d > 3000.0;
            p.landing = !off;
            p.strobe = !off;
            p.turnoff = true;
            // na podejściu i na pasie świeci też reflektor startu (NOSE – T.O.), po zjeździe sam reflektor kołowania
            p.taxi = true;
            p.thrust = if t < 20.8 { 0.35 } else if (25.5..38.0).contains(&t) { 0.75 } else { 0.0 };
            p.spoilers = if (td..48.0).contains(&t) { 1.0 } else { 0.0 };
            p.reverser = if (24.5..42.0).contains(&t) { 1.0 } else { 0.0 };
            if off {
                p.flaps = 0.0;
            }
            Some(if t < 12.0 {
                "Podejście: klapy FULL, podwozie wypuszczone, samolot zniża się po ścieżce 3° do pasa"
            } else if t < 20.8 {
                "Ostatnie metry: głos komputera odlicza wysokość – „fifty, forty, thirty…”"
            } else if t < td {
                "„Retard”: ciąg na bieg jałowy i wyrównanie – nos lekko w górę tuż nad pasem"
            } else if t < 40.0 {
                "Przyziemienie: spoilery w górę, odwracacze ciągu i hamulce automatyczne"
            } else if !off {
                "Prędkość spada – odwracacze się zamykają, samolot zwalnia do prędkości kołowania"
            } else {
                "Zjazd z pasa: gasną światła lądowania i stroboskopy, klapy się chowają"
            })
        }
        Anim::Arrival => {
            let d = path_len(&STAND_IN) * ease(t, 0.0, 38.0);
            let turn = drive(s, &STAND_IN, d, false);
            let p = &mut s.plane;
            p.steer = turn * 0.6;
            p.run = if t < 38.0 { 1.0 } else { 0.0 };
            p.beacon = t < 45.0;
            p.taxi = t < 38.0;
            p.turnoff = t < 38.0;
            p.door = if t > 47.0 { 1.0 } else { 0.0 };
            Some(if t < 14.0 {
                "Kołowanie na stanowisko po żółtej linii – piloci jadą według mapy lotniska"
            } else if t < 38.0 {
                "Wjazd na stanowisko: tablica przed samolotem pokazuje, ile metrów zostało do linii stopu"
            } else if t < 46.0 {
                "Silniki wyłączone – gdy przestaną się kręcić, gaśnie czerwony beacon"
            } else {
                "Drzwi otwarte: rozładunek, sprzątanie, catering i tankowanie – zwykle 30–45 minut"
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::par_defaults;
    use crate::model::a320::PlaneState;

    fn base() -> SceneState {
        SceneState { plane: PlaneState::default(), night: false, par: par_defaults() }
    }

    #[test]
    fn paths_are_continuous() {
        for p in [&PUSH[..], &LINEUP[..], &ROLLOUT[..], &STAND_IN[..]] {
            let mut prev = path_at(p, 0.0).0;
            let n = 400;
            let l = path_len(p);
            for k in 1..=n {
                let q = path_at(p, l * k as f32 / n as f32).0;
                let step = ((q[0] - prev[0]).powi(2) + (q[1] - prev[1]).powi(2)).sqrt();
                assert!(step < l / n as f32 * 1.5 + 0.01, "skok w drodze: {prev:?} → {q:?}");
                prev = q;
            }
        }
    }

    #[test]
    fn cycle_joins_up() {
        // wypychanie kończy się nosem na zachód, wjazd na stanowisko – na stanowisku nosem na południe
        let mut s = base();
        at(Anim::Pushback, 37.0, &mut s);
        assert!((s.par[EP::AptH as usize].rem_euclid(2.0 * PI) - PI).abs() < 0.05);
        let mut s = base();
        at(Anim::Arrival, 50.0, &mut s);
        assert!((s.par[EP::AptU as usize] - STAND[0]).abs() < 0.5 && (s.par[EP::AptV as usize] - STAND[1]).abs() < 0.5);
        assert!((s.par[EP::AptH as usize] - STAND[2]).rem_euclid(2.0 * PI).min((STAND[2] - s.par[EP::AptH as usize]).rem_euclid(2.0 * PI)) < 0.05);
        // start: oderwanie przed końcem pasa, lądowanie: przyziemienie w strefie przyziemienia
        let mut s = base();
        at(Anim::Takeoff, 63.0, &mut s);
        assert!(s.plane.air > 0.5 && s.par[EP::AptU as usize] < 2500.0);
        let mut s = base();
        at(Anim::Landing, 23.6, &mut s);
        assert!(s.plane.air < 0.5 && (300.0..600.0).contains(&s.par[EP::AptU as usize]));
    }
}
