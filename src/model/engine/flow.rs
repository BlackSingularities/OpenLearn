//! Tory poglądowe w układzie profili silnika. s rośnie również po zawróceniu.
use super::{lerp_table, Frame, Reverser, CORE_IN, CORE_OUT, COWL, NAC_IN, PLUG};
use crate::engine_scene::HOT;
use crate::ui::particles::Dot;
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

fn ease(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(crate) fn band(hot: bool, x: f32, v0: f32) -> (f32, f32) {
    let split = lerp_table(&[(60., 66.), (150., 73.), (196., 75.)], x);
    let spread = 1. + (0.9 - 1.05 * (v0 / 230.).clamp(0., 1.)) * ease((60. - x) / 760.);
    let wake = (x - 900.).max(0.);
    if !hot {
        let ri = if x < 196. {
            split + 8. * ease((x - 135.) / 61.)
        } else if x < 765. {
            lerp_table(COWL, x) + 3.
        } else {
            lerp_table(&[(765., 67.), (840., 57.), (900., 54.)], x) + wake * 0.095
        };
        let ro = lerp_table(NAC_IN, x) - 4. + (x - 600.).max(0.) * 0.055 + wake * 0.075;
        return (ri * spread, ro * spread);
    }
    if x < 196. {
        return (
            lerp_table(
                &[
                    (-120., 0.),
                    (0., 4.),
                    (60., 14.),
                    (100., 24.),
                    (130., 34.),
                    (165., 40.),
                    (196., 43.),
                ],
                x,
            ) * spread,
            split * spread,
        );
    }
    // Łagodne przejście przez dyfuzor i przewężenie na wejściu do turbiny.
    let profile = |tab: &[(f32, f32)]| {
        if !(430.0..560.0).contains(&x) {
            return lerp_table(tab, x);
        }
        (lerp_table(tab, x - 5.) + 2. * lerp_table(tab, x) + lerp_table(tab, x + 5.)) * 0.25
    };
    let hub = profile(CORE_IN) + 3.;
    let plug = lerp_table(PLUG, x) + 3. * (1. - ease((x - 915.) / 30.));
    let ri = hub + (plug - hub) * ease((x - 650.) / 40.);
    let ro = if x < 765. {
        profile(CORE_OUT) - 3.
    } else {
        lerp_table(&[(765., 58.), (840., 51.), (900., 49.)], x) + wake * 0.095
    };
    (ri, ro)
}

#[derive(Clone, Copy)]
pub(crate) struct Route {
    pub kind: Reverser,
    pub deploy: f32,
}

impl Route {
    pub fn turns(self, d: &Dot) -> bool {
        if d.kind == HOT && self.kind != Reverser::Bucket {
            return false;
        }
        let opening = match self.kind {
            Reverser::Cascade => ease((self.deploy - 0.18) / 0.82),
            Reverser::Door => ease(self.deploy),
            Reverser::Bucket => ease((self.deploy - 0.28) / 0.72),
        };
        // Najpierw odchylają się zewnętrzne warstwy strugi.
        d.b > 1. - opening || opening >= 1.
    }
    fn start(self) -> f32 {
        match self.kind {
            Reverser::Cascade => 320.,
            Reverser::Door => 325.,
            Reverser::Bucket => 765.,
        }
    }
    pub fn end(self, d: &Dot) -> f32 {
        if self.turns(d) {
            self.start()
                + if self.kind == Reverser::Bucket {
                    665.
                } else {
                    515.
                }
        } else {
            f32::MAX
        }
    }
    pub fn point(self, d: &Dot, s: f32, f: &Frame, radius: impl Fn(f32) -> f32) -> Vec3 {
        let radius = |x: f32| {
            let r = radius(x);
            if self.kind == Reverser::Bucket && d.kind != HOT {
                // Skieruj obejście pod czasze, zachowując odstęp od stożka.
                let duct = 67. + 31. * d.b;
                r + (duct - r) * ease((x - 600.) / 165.) * (1. - ease((x - 765.) / 250.))
            } else {
                r
            }
        };
        let a = d.a * TAU;
        let start = self.start();
        if s <= start || !self.turns(d) {
            return f.p(s, radius(s), a);
        }
        let u = s - start;
        let b = d.b;
        let (x, r, angle, dx, dr) = match self.kind {
            Reverser::Cascade => {
                let slot = 366. + self.deploy * (10. + 60. * (1. - b));
                (slot, 183., a, -0.65 - 0.15 * b, 0.74)
            }
            Reverser::Door => {
                let center = ((a / FRAC_PI_2).floor() + 0.5) * FRAC_PI_2;
                (
                    397. + 12. * (1. - b),
                    195.,
                    center + (a - center) * 0.53,
                    -0.78,
                    0.62 + 0.14 * b,
                )
            }
            Reverser::Bucket => {
                let side = if a.sin() >= 0. { 1. } else { -1. };
                (
                    756. + 22. * (1. - b),
                    158.,
                    side * (FRAC_PI_2 - 0.48 * a.cos()),
                    -0.82,
                    0.6,
                )
            }
        };
        // Krzywa Hermite'a ze styczną osiową na wejściu i zgodną z wylotem na końcu.
        let len = if self.kind == Reverser::Bucket {
            255.
        } else {
            135.
        };
        let exit = f.p(x, r, angle);
        let dir = f.p(480. + dx, dr, angle);
        if u >= len {
            return exit + dir * (u - len);
        }
        let t = u / len;
        let p = f.p(start, radius(start), a);
        let tangent = p - f.p(start - 1., radius(start - 1.), a);
        let mut point =
            p.lerp(exit, ease(t)) + (tangent * (1. - t) - dir * t) * (t * (1. - t) * len);
        if self.kind == Reverser::Bucket {
            // Struga przy osi dociera głębiej do czaszy niż zewnętrzna.
            let depth = if d.kind == HOT { 57. } else { 41. - 26. * b };
            point.x += f.k * depth * 16. * t * t * (1. - t) * (1. - t);
        }
        point
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flow_clears_the_intake_splitter_and_tail_cone() {
        for i in -700..2600 {
            let x = i as f32;
            let (a, b) = band(true, x, 0.);
            let (c, d) = band(false, x, 0.);
            assert!(a >= 0. && a < b && b <= c && c < d, "x={x} {a} {b} {c} {d}");
            if (64..=600).contains(&i) {
                assert!(d < lerp_table(NAC_IN, x));
            }
            if (196..=765).contains(&i) {
                assert!(c > lerp_table(COWL, x));
            }
            if (690..945).contains(&i) {
                assert!(a >= lerp_table(PLUG, x));
            }
            for hot in [false, true] {
                let (r, s) = band(hot, x, 0.);
                let (u, v) = band(hot, x + 1., 0.);
                assert!((r - u).abs() < 2. && (s - v).abs() < 2., "x={x}");
            }
        }
    }

    #[test]
    fn reverse_flow_follows_the_selected_mechanism() {
        let f = Frame { k: 0.009 };
        for kind in [Reverser::Cascade, Reverser::Door, Reverser::Bucket] {
            for stream in [0, HOT] {
                let d = Dot {
                    a: 0.19,
                    b: 0.7,
                    s: 0.,
                    kind: stream,
                };
                let open = Route { kind, deploy: 1. };
                assert!(!Route { kind, deploy: 0. }.turns(&d));
                let reverse = stream != HOT || kind == Reverser::Bucket;
                assert_eq!(open.turns(&d), reverse);
                let at = |s| {
                    open.point(&d, s, &f, |x| {
                        let (lo, hi) = band(stream == HOT, x, 0.);
                        lo + (hi - lo) * d.b
                    })
                };
                for i in 300..1280 {
                    assert!(at(i as f32).distance(at(i as f32 + 1.)) < 0.03);
                }
                assert_eq!(at(1250.).x < at(1200.).x, reverse);
            }
        }
    }
}
