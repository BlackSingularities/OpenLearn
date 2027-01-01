//! Nakładka laboratorium podwozia A320: nacisk pasa na goleń, wykres ciśnienia gazu w amortyzatorze i obciążenia
//! w czasie, żarzące się tarcze hamulców i temperatury jak na ekranie kół (WHEEL), nawierzchnia ze śladami kół
//! i końcówek skrzydeł przy zawracaniu.

use eframe::egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use super::lab::{f, txt, Ctx, Info, C_PITCH, C_ROLL, C_YAW, ORANGE, PURPLE, SKY, YELLOW};
use super::theme;
use crate::gl;
use crate::model::a320::{pt, GROUND};
use crate::tl::Params;

/// Tło wykresu w ramce.
fn plate(p: &eframe::egui::Painter, r: Rect) {
    p.rect_filled(r, 6.0, Color32::from_white_alpha(8));
}

/// Przebieg w czasie: wartości `hist` (najnowsza po prawej), skala do `top`, okno `n` próbek.
fn trace(p: &eframe::egui::Painter, r: Rect, hist: &[f32], top: f32, n: usize, col: Color32) {
    let len = hist.len();
    let pts: Vec<Pos2> = hist
        .iter()
        .enumerate()
        .map(|(k, v)| pos2(r.right() - 4.0 - (len - 1 - k) as f32 / n as f32 * (r.width() - 8.0), r.bottom() - 4.0 - (v / top).clamp(0.0, 1.0) * (r.height() - 20.0)))
        .collect();
    if pts.len() > 1 {
        p.add(Shape::line(pts, Stroke::new(2.0_f32, col)));
    }
}

/* ======================= amortyzator ======================= */

/// Punkty lewej goleni głównej (układ samolotu): oś obrotu, środek, oś kół.
fn main_leg() -> (Vec3, Vec3) {
    (pt(17.84, 2.95, 3.35), pt(17.84, 0.784, 3.795))
}

pub(crate) fn shock(c: &Ctx, pr: &Params) {
    let s = &c.app.tl;
    let tc = s.t % gl::LAND_CYCLE;
    let (h, l, _, v) = if pr.land { gl::landing(tc) } else { (0.0, pr.load, 0.0, 0.0) };
    let (stroke, p) = gl::shock(l);
    let (piv, axle) = main_leg();
    let rel = stroke - gl::STROKE_STATIC;
    // siła od pasa na koła lewej goleni (obok kół, żeby jej nie zasłaniały)
    let z = gl::MAIN_OUT + 0.7;
    let base = Vec3::new(gl::mlg_x(), GROUND, z);
    if l > 0.02 {
        // strzałka pod pasem, wbita w koła od dołu (długość proporcjonalna do nacisku)
        let len = 0.7 * l.min(2.2);
        c.arrow(base - Vec3::Y * len, Vec3::Y * len, C_PITCH, 4.0);
        c.tag(base - Vec3::Y * (len * 0.5) + Vec3::Z * 1.8, &format!("nacisk pasa {}% ciężaru", f(l * 100.0, 0)), C_PITCH);
    }
    let cyl = piv + (axle - piv) * 0.35;
    let rod = piv + (axle - piv) * 0.78 + Vec3::Y * rel;
    c.tag(cyl + Vec3::new(0.0, 0.3, 1.2), "cylinder: azot i olej", theme::PAPER_2);
    c.tag(rod + Vec3::new(0.0, 0.0, 1.4), &format!("tłoczysko – skok {} cm", f(stroke * 100.0, 0)), SKY);
    let mut i = Info::new(&c.p);
    i.head(
        if pr.land {
            if h > 0.02 {
                "podejście i wyrównanie – koła nad pasem, amortyzatory wysunięte".to_string()
            } else {
                format!("przyziemienie – obciążenie {}% ciężaru · {} kt", f(l * 100.0, 0), f(v * 1.944, 0))
            }
        } else {
            format!("obciążenie goleni {}% ciężaru na postoju", f(l * 100.0, 0))
        },
        theme::PAPER,
    );
    i.line(format!("skok amortyzatora {} cm (na postoju {} cm, najwięcej {} cm) · ciśnienie azotu {} bar", f(stroke * 100.0, 0), f(gl::STROKE_STATIC * 100.0, 0), f(gl::GAS_MAX * 100.0, 0), f(p, 0)), theme::PAPER_2);
    let curve: Vec<(f32, f32)> = (0..=80)
        .map(|k| {
            let (ss, pp) = gl::shock(k as f32 / 80.0 * 2.6);
            (ss * 100.0, pp)
        })
        .collect();
    let mark = (stroke * 100.0, p);
    i.draw(130.0, move |pnt, r| {
        plate(pnt, r);
        let inner = r.shrink2(vec2(10.0, 16.0));
        let mx = |x: f32| inner.left() + x / 50.0 * inner.width();
        let my = |y: f32| inner.bottom() - (y.min(400.0) / 400.0) * inner.height();
        let line: Vec<Pos2> = curve.iter().map(|&(x, y)| pos2(mx(x), my(y))).collect();
        pnt.add(Shape::line(line, Stroke::new(2.2_f32, SKY)));
        let st = gl::STROKE_STATIC * 100.0;
        pnt.add(Shape::dashed_line(&[pos2(mx(st), inner.top()), pos2(mx(st), inner.bottom())], Stroke::new(1.0_f32, Color32::from_white_alpha(80)), 4.0, 4.0));
        pnt.circle_filled(pos2(mx(mark.0), my(mark.1)), 5.0, YELLOW);
        txt(pnt, r.left_top() + vec2(6.0, 2.0), Align2::LEFT_TOP, "ciśnienie gazu (bar) a skok – gaz sprężynuje coraz mocniej", 10.0, theme::PAPER_2);
        txt(pnt, r.right_bottom() + vec2(-6.0, -2.0), Align2::RIGHT_BOTTOM, "skok 0–50 cm · przerywana – postój", 10.0, theme::PAPER_3);
    });
    if pr.land {
        let hist = s.hist.clone();
        i.draw(64.0, move |pnt, r| {
            plate(pnt, r);
            trace(pnt, r, &hist, 2.0, 300, C_PITCH);
            txt(pnt, r.left_top() + vec2(6.0, 2.0), Align2::LEFT_TOP, "obciążenie goleni w czasie – skok i gasnące wahania", 10.0, theme::PAPER_3);
        });
    }
    i.note("Olej przeciska się przez małe otwory i zamienia energię uderzenia w ciepło, więc samolot po przyziemieniu nie podskakuje. Nożyce pozwalają tłoczysku wsuwać się, ale nie obracać. Goleń przednia ugina się mniej – niesie tylko ok. 1/10 ciężaru.");
    i.show(c.app, "Amortyzator");
}

/* ======================= hamulce ======================= */

/// Kolor temperatury tarcz jak na ekranie kół: zielona, bursztynowa powyżej progu HOT.
fn temp_col(t: f32) -> Color32 {
    if t >= gl::T_HOT {
        ORANGE
    } else {
        C_PITCH
    }
}

pub(crate) fn brakes(c: &Ctx, pr: &Params) {
    let r = c.app.tl.roll;
    let (name, a_ab) = gl::AUTOBRAKE[pr.ab];
    // tarcze żarzą się w kołach głównych, gdy się nagrzeją (widać tylko strony zwrócone do kamery)
    let glow = ((r.temp - 280.0) / 350.0).clamp(0.0, 1.0);
    let eye = c.app.scene.cam.eye();
    if glow > 0.0 {
        for side in [1.0f32, -1.0] {
            for dz in [-0.465f32, 0.465] {
                // bok koła zwrócony od środka goleni (tarcza świeci przez felgę)
                let o = dz.signum() * side;
                let face = Vec3::new(gl::mlg_x(), GROUND + 0.584, side * (gl::MLG_Z + dz) + 0.12 * o);
                let w = c.world.transform_point3(face);
                let n = c.world.transform_vector3(Vec3::Z * o);
                if n.dot(eye - w) <= 0.0 {
                    continue;
                }
                if let Some(s) = c.pr(face) {
                    let col = Color32::from_rgb(255, (170.0 - 120.0 * glow) as u8, 40);
                    c.p.circle_filled(s, 14.0, col.gamma_multiply(0.18 * glow));
                    c.p.circle_filled(s, 6.0, col.gamma_multiply(0.75 * glow));
                }
            }
        }
    }
    let (d_pred, t_pred) = gl::rollout(a_ab);
    let mut i = Info::new(&c.p);
    i.head(
        if pr.ab == 0 { format!("{name} – hamują tylko odwracacze i opór, ok. {} m/s²", f(a_ab, 1)) } else { format!("autobrake {name} – opóźnienie {} m/s² ({} g)", f(a_ab, 1), f(a_ab / 9.81, 2)) },
        theme::PAPER,
    );
    let (st, col) = if r.v <= 0.0 {
        ("samolot stoi – hamulce stygną", C_PITCH)
    } else if r.t < 1.0 {
        ("przyziemienie – koła się rozkręcają, wysuwają się spoilery", YELLOW)
    } else if pr.ab == 0 {
        ("dobieg – tarcze prawie się nie grzeją, ale droga jest długa", ORANGE)
    } else {
        ("hamowanie: tarcze zamieniają ruch w ciepło", ORANGE)
    };
    i.head(st, col);
    i.line(format!("prędkość {} kt ({} km/h) · droga {} m · czas {} s", f(r.v * 1.944, 0), f(r.v * 3.6, 0), f(r.dist, 0), f(r.t, 1)), theme::PAPER_2);
    i.line(format!("przewidywany dobieg: {} m w {} s (pas ma 3000 m, przyziemienie 400 m za progiem)", f(d_pred, 0), f(t_pred, 0)), theme::PAPER_2);
    let hist = c.app.tl.hist.clone();
    i.draw(64.0, move |pnt, rr| {
        plate(pnt, rr);
        trace(pnt, rr, &hist, gl::V_TD, 300, SKY);
        txt(pnt, rr.left_top() + vec2(6.0, 2.0), Align2::LEFT_TOP, "prędkość w czasie dobiegu", 10.0, theme::PAPER_3);
    });
    // temperatury jak na ekranie kół: cztery koła główne (1–2 lewa goleń, 3–4 prawa)
    let temp = r.temp;
    i.draw(58.0, move |pnt, rr| {
        plate(pnt, rr);
        txt(pnt, rr.left_top() + vec2(6.0, 2.0), Align2::LEFT_TOP, "temperatura tarcz (°C) – jak na ekranie kół WHEEL", 10.0, theme::PAPER_3);
        let w = (rr.width() - 40.0) / 4.0;
        for k in 0..4 {
            let x = rr.left() + 10.0 + k as f32 * w + if k >= 2 { 20.0 } else { 0.0 };
            let b = Rect::from_min_size(pos2(x, rr.top() + 18.0), vec2(w - 8.0, 32.0));
            pnt.rect_stroke(b, 4.0, Stroke::new(1.0_f32, Color32::from_white_alpha(50)), eframe::egui::StrokeKind::Inside);
            txt(pnt, b.center_top() + vec2(0.0, 2.0), Align2::CENTER_TOP, format!("{}", k + 1), 9.5, theme::PAPER_3);
            txt(pnt, b.center_bottom() - vec2(0.0, 3.0), Align2::CENTER_BOTTOM, format!("{}", (temp / 5.0).round() * 5.0), 13.0, temp_col(temp));
            if temp >= gl::T_HOT {
                txt(pnt, b.right_top() + vec2(-3.0, 2.0), Align2::RIGHT_TOP, "HOT", 9.0, ORANGE);
            }
        }
    });
    i.note("Hamują tylko cztery koła główne – tarczami z kompozytu węglowego. Układ przeciwpoślizgowy pilnuje, żeby żadne koło się nie zablokowało (jak ABS). Powyżej 300 °C ekran kół pokazuje ostrzeżenie HOT – wtedy przed kolejnym startem trzeba poczekać, aż hamulce ostygną.");
    i.show(c.app, "Hamulce i autobrake");
}

/* ======================= sterowanie na ziemi ======================= */

pub(crate) fn steer(c: &Ctx, pr: &Params) {
    let sign = if pr.tiller >= 0.0 { 1.0 } else { -1.0 };
    let y = GROUND + 0.03;
    let w = |x: f32, z: f32| Vec3::new(x, y, z * sign);
    let line = |pts: &[Vec3], col: Color32, width: f32, dashed: bool| {
        let s: Vec<Pos2> = pts.iter().filter_map(|q| c.pw(*q)).collect();
        if s.len() < 2 {
            return;
        }
        if dashed {
            c.p.add(Shape::dashed_line(&s, Stroke::new(width, col), 7.0, 6.0));
        } else {
            c.p.add(Shape::line(s, Stroke::new(width, col)));
        }
    };
    let (lname, lw) = gl::LEVELS[pr.lvl];
    let Some(u) = gl::u_turn(pr.tiller) else {
        let mut i = Info::new(&c.p);
        i.head("koła przednie na wprost – samolot jedzie prosto", theme::PAPER);
        i.show(c.app, "Zawracanie na pasie");
        return;
    };
    let zn = u.z_min - gl::EDGE_CLR;
    let zf = zn + lw;
    let x_end = gl::turn_x() - u.r.nose - 6.0;
    let x_far = x_end + 110.0;
    // nawierzchnia (koniec pasa przed samolotem), linia środkowa, zapas od krawędzi
    let q: Vec<Pos2> = [w(x_end, zn), w(x_far, zn), w(x_far, zf), w(x_end, zf)].iter().filter_map(|p| c.pw(*p)).collect();
    if q.len() == 4 {
        c.p.add(Shape::convex_polygon(q, Color32::from_rgba_unmultiplied(40, 44, 50, 150), Stroke::new(2.0_f32, Color32::from_white_alpha(210))));
    }
    line(&[w(x_end + 4.0, zn + lw / 2.0), w(x_far, zn + lw / 2.0)], Color32::from_white_alpha(170), 2.0, true);
    line(&[w(x_end + gl::EDGE_CLR, zn + gl::EDGE_CLR), w(x_far, zn + gl::EDGE_CLR)], ORANGE, 1.6, true);
    line(&[w(x_end + gl::EDGE_CLR, zf - gl::EDGE_CLR), w(x_far, zf - gl::EDGE_CLR)], ORANGE, 1.6, true);
    line(&[w(x_end + gl::EDGE_CLR, zn + gl::EDGE_CLR), w(x_end + gl::EDGE_CLR, zf - gl::EDGE_CLR)], ORANGE, 1.6, true);
    // ślady: koła przednie, zewnętrzne koła głównych, końcówki skrzydeł (przewidywane i przejechane)
    let th_now = c.app.tl.th;
    let tip = gl::tip();
    let tracks: [(f32, f32, Color32, &str); 5] = [
        (gl::nose_x(), 0.0, YELLOW, "koła przednie"),
        (gl::mlg_x(), gl::MAIN_OUT, SKY, ""),
        (gl::mlg_x(), -gl::MAIN_OUT, SKY, "koła główne"),
        (tip.x, tip.z, PURPLE, "końcówka skrzydła"),
        (tip.x, -tip.z, PURPLE, ""),
    ];
    for (x, z, col, name) in tracks {
        let arc = |a: f32, b: f32| -> Vec<Vec3> {
            (0..=48)
                .map(|k| {
                    let th = a + (b - a) * k as f32 / 48.0;
                    let (px, pz) = gl::turned(u.r.rc, th, x, z);
                    w(px, pz)
                })
                .collect()
        };
        if pr.hint {
            line(&arc(0.0, std::f32::consts::PI), col.gamma_multiply(0.6), 1.6, true);
        }
        if th_now > 0.01 {
            line(&arc(0.0, th_now), col, 3.0, false);
        }
        if !name.is_empty() && pr.hint {
            // koła główne – podpis na początku łuku, z dala od podpisu kół przednich
            let th = if x == gl::mlg_x() { 0.12 * std::f32::consts::PI } else { std::f32::consts::FRAC_PI_2 };
            let (px, pz) = gl::turned(u.r.rc, th, x, z);
            c.tag_w(w(px, pz) + Vec3::Y * 0.8, name, col);
        }
    }
    if let Some(s) = c.pw(w(gl::turn_x(), u.r.rc)) {
        c.p.circle_stroke(s, 6.0, Stroke::new(2.0_f32, C_YAW));
        c.tag_at(s + vec2(0.0, -20.0), "środek zakrętu", C_YAW);
    }
    let off = gl::first_off(&u, lw);
    if let Some((th, px, pz)) = off {
        if th_now >= th - 1e-3 {
            if let Some(s) = c.pw(w(px, pz)) {
                c.p.circle_stroke(s, 14.0, Stroke::new(3.0_f32, C_ROLL));
                c.tag_at(s + vec2(0.0, -26.0), "za blisko krawędzi – stop!", C_ROLL);
            }
        }
    }
    let mut i = Info::new(&c.p);
    i.head(format!("skręt kół przednich {}° w {} · {lname}", f(pr.tiller.abs(), 0), if sign > 0.0 { "lewo" } else { "prawo" }), theme::PAPER);
    i.line(format!("środek zakrętu {} m od osi kadłuba · łuk kół przednich r = {} m · końcówki skrzydła r = {} m", f(u.r.rc, 1), f(u.r.nose, 1), f(u.r.tip, 1)), theme::PAPER_2);
    i.line(format!("do zawrócenia potrzeba {} m nawierzchni (z zapasem 3 m z obu stron), dostępne {} m", f(u.need, 0), f(lw, 0)), theme::PAPER_2);
    match off {
        None => i.head("samolot się mieści – zawraca, nie wjeżdżając w zapas przy krawędzi", C_PITCH),
        Some((th, _, _)) => i.head(format!("nie zmieści się – po obrocie o {}° koło wjeżdża w zapas przy krawędzi", f(th.to_degrees(), 0)), C_ROLL),
    }
    i.note("Samolot nie jeździ do tyłu: obraca się wokół punktu na przedłużeniu osi kół głównych, które się nie skręcają. Pilot podjeżdża najpierw pod przeciwną krawędź (pomarańczowa linia to zapas 3 m), a potem skręca koła do oporu.");
    i.show(c.app, "Zawracanie na pasie");
}

/// Podpisy części z odnośnikami w zakładkach, które zaglądają do wnęki, do kół i pod klapy (lewa strona).
pub(crate) fn labels(c: &Ctx) {
    use crate::model::{a320_bayfit, a320_cabcrew, a320_cabfit, a320_flaps, a320_gear, a320_gearbay, a320_lights, a320_window};
    let wheel = a320_gear::wheel_parked();
    let list: Vec<(Vec3, (f32, f32), &str)> = match c.app.tab().title {
        "Drzwi i wnęki podwozia" if c.app.live.plane.gear_doors > 0.9 => {
            let m = a320_gearbay::marks();
            vec![
                (m[0], (-190.0, 40.0), "drzwi kół głównych"),
                (m[1], (-190.0, -60.0), "zawias"),
                (m[2], (-120.0, -170.0), "siłownik drzwi"),
                (m[3], (-420.0, -190.0), "belka kilowa"),
                (m[4], (40.0, 170.0), "otwór na goleń w skrzydle"),
            ]
        }
        "Wnęka główna: zbiornik i rury" if c.app.live.plane.gear_doors > 0.9 => {
            let m = a320_bayfit::marks_rear();
            vec![
                (m[0], (-150.0, -120.0), "zbiornik płynu"),
                (m[1], (-190.0, 110.0), "wskaźnik ilości płynu"),
                (m[2], (150.0, -190.0), "klapa rewizyjna"),
                (m[3], (190.0, 120.0), "rury hydrauliki"),
                (m[4], (-190.0, 60.0), "zawory"),
                (m[5], (70.0, -230.0), "wiązka przewodów elektrycznych"),
                (m[6], (230.0, -40.0), "napęd wypuszczania awaryjnego"),
            ]
        }
        "Wnęka główna: akumulator i zawory" if c.app.live.plane.gear_doors > 0.9 => {
            let m = a320_bayfit::marks_front();
            vec![
                (m[0], (170.0, 40.0), "akumulator hydrauliczny"),
                (m[1], (-150.0, -230.0), "zawory sterowane prądem"),
                (m[2], (-120.0, 200.0), "filtr płynu"),
                (m[3], (20.0, 140.0), "skrzynka elektryczna"),
                (m[4], (-150.0, -110.0), "wał napędu klap"),
                (m[5], (-190.0, 120.0), "wisząca rama"),
            ]
        }
        "Wnęka główna: zespół PTU" if c.app.live.plane.gear_doors > 0.9 => {
            let m = a320_bayfit::marks_ptu();
            vec![
                (m[0], (190.0, -90.0), "strona układu zielonego"),
                (m[1], (-190.0, 90.0), "strona układu żółtego"),
                (m[2], (-60.0, -210.0), "wspólny wał"),
                (m[3], (190.0, 90.0), "zawory"),
            ]
        }
        "Wnęka przednia" if c.app.live.plane.gear_doors > 0.9 => {
            let m = a320_bayfit::marks_nose();
            vec![
                (m[0], (190.0, 60.0), "zawory skrętu kół i drzwi"),
                (m[1], (170.0, 110.0), "akumulator"),
                (m[2], (-190.0, 40.0), "skrzynka czujników"),
                (m[3], (-150.0, 170.0), "klapa do przedziału elektroniki"),
                (m[4], (130.0, -190.0), "zastrzał"),
                (m[5], (-190.0, -110.0), "siłownik chowania"),
                (m[6], (150.0, -110.0), "siłownik drzwi"),
            ]
        }
        "Lampy na końcu skrzydła" => {
            let m = a320_lights::marks_tip();
            vec![
                (m[0], (-60.0, -200.0), "przezroczysty klosz"),
                (m[1], (190.0, 130.0), "światło pozycyjne (czerwone)"),
                (m[2], (-190.0, 120.0), "stroboskop"),
                (m[3], (-210.0, -110.0), "wkręty ramki"),
            ]
        }
        "Lampy na ogonie" => {
            let m = a320_lights::marks_tail();
            vec![
                (m[0], (-190.0, 110.0), "białe światło pozycyjne"),
                (m[1], (190.0, 110.0), "stroboskop"),
                (m[2], (200.0, -20.0), "klosz"),
                (m[3], (-190.0, -130.0), "wylot APU"),
            ]
        }
        "Beacon z bliska" => {
            let m = a320_lights::marks_beacon();
            vec![
                (m[0], (-190.0, -110.0), "czerwony klosz"),
                (m[1], (190.0, -120.0), "rurka lampy błyskowej"),
                (m[2], (-190.0, 90.0), "odbłyśnik"),
                (m[3], (170.0, 110.0), "podstawa na śruby"),
            ]
        }
        "Reflektor lądowania" if c.app.live.plane.landing_ext > 0.97 => {
            let m = a320_lights::marks_landing();
            vec![
                (m[0], (-190.0, 80.0), "szyba"),
                (m[1], (150.0, 150.0), "obudowa z żebrami"),
                (m[2], (330.0, -130.0), "ramię"),
                (m[3], (300.0, -110.0), "silnik elektryczny"),
                (m[4], (60.0, -190.0), "zawias"),
                (m[5], (210.0, -30.0), "wnęka w skrzydle"),
            ]
        }
        "Reflektory na goleni przedniej" => {
            let m = a320_lights::marks_nose();
            vec![
                (m[0], (190.0, -110.0), "reflektor startu"),
                (m[1], (-190.0, -110.0), "reflektor kołowania"),
                (m[2], (190.0, 90.0), "zjazd z pasa – w lewo"),
                (m[3], (-190.0, 90.0), "zjazd z pasa – w prawo"),
            ]
        }
        "Fotel z bliska" => {
            let m = a320_cabfit::marks_seat();
            vec![
                (m[0], (-190.0, -30.0), "stolik"),
                (m[1], (-170.0, -110.0), "kieszeń z instrukcją"),
                (m[2], (150.0, -90.0), "podłokietnik"),
                (m[3], (170.0, -130.0), "pas"),
                (m[4], (-120.0, 110.0), "noga w szynie podłogi"),
                (m[5], (150.0, 90.0), "siatka na drobiazgi"),
                (m[6], (-130.0, -60.0), "zatrzask stolika"),
            ]
        }
        "Nad głową" if c.app.live.plane.cabin_open > 0.9 => {
            let m = a320_cabfit::marks_bins();
            vec![
                (m[0], (-120.0, 130.0), "klapa schowka"),
                (m[1], (-170.0, 90.0), "bagaż podręczny"),
                (m[2], (-60.0, -90.0), "ukryte światło"),
                (m[3], (120.0, 130.0), "panel nad fotelami"),
            ]
        }
        "Panel nad fotelem" => {
            let m = a320_cabfit::marks_psu();
            vec![
                (m[0], (-170.0, 90.0), "lampka do czytania"),
                (m[1], (-170.0, -90.0), "nawiew"),
                (m[2], (-90.0, 130.0), "wezwanie załogi"),
                (m[3], (190.0, -110.0), "zapiąć pasy, nie palić"),
                (m[4], (60.0, 150.0), "głośnik"),
                (m[5], (170.0, 110.0), "klapka masek tlenowych"),
            ]
        }
        "Okno z bliska" => {
            let m = a320_window::marks(c.app.live.plane.shade);
            vec![
                (m[0], (-170.0, -60.0), "roleta"),
                (m[1], (-170.0, 60.0), "szyba ochronna"),
                (m[2], (160.0, 70.0), "otworek wyrównujący ciśnienie"),
                (m[3], (-150.0, -40.0), "ramka w wykładzinie"),
            ]
        }
        "Z czego składa się okno" if c.app.live.plane.win_open > 0.95 => {
            let m = a320_window::marks_open();
            vec![
                (m[0], (-90.0, -90.0), "ramka z roletą"),
                (m[1], (-80.0, -120.0), "szyba ochronna"),
                (m[2], (-70.0, -130.0), "środkowa szyba"),
                (m[3], (-10.0, -130.0), "uszczelka"),
                (m[4], (120.0, -80.0), "szyba zewnętrzna"),
                (m[5], (-60.0, -95.0), "rama w kadłubie"),
            ]
        }
        "Stanowisko załogi" => {
            let m = a320_cabcrew::marks();
            vec![
                (m[0], (-150.0, 60.0), "składane siedzenie"),
                (m[1], (170.0, 60.0), "szelki"),
                (m[2], (-150.0, -70.0), "panel kabiny"),
                (m[3], (170.0, -40.0), "słuchawka"),
                (m[4], (-120.0, 90.0), "związana zasłona"),
            ]
        }
        "Wyjścia nad skrzydłem" => {
            let m = a320_cabfit::marks_exit();
            vec![
                (m[0], (170.0, 60.0), "klapa wyjścia"),
                (m[1], (190.0, -60.0), "pokrywa klamki z instrukcją"),
                (m[2], (150.0, 110.0), "dolny uchwyt"),
                (m[3], (120.0, -110.0), "znak wyjścia"),
            ]
        }
        "Kuchnia z bliska" => {
            let m = a320_cabfit::marks_galley();
            vec![
                (m[0], (110.0, 50.0), "wózek"),
                (m[1], (-210.0, 20.0), "blokada wózka"),
                (m[2], (-190.0, -60.0), "ekspres do kawy"),
                (m[3], (150.0, -60.0), "piekarnik"),
                (m[4], (110.0, 50.0), "skrzynki na zapasy"),
            ]
        }
        "Toaleta" if c.app.live.plane.cabin_open > 0.9 => {
            let m = a320_cabfit::marks_lav();
            vec![
                (m[0], (-150.0, 40.0), "muszla"),
                (m[1], (150.0, -90.0), "przycisk spłukiwania"),
                (m[2], (-150.0, 110.0), "umywalka"),
                (m[3], (-120.0, 70.0), "lustro"),
            ]
        }
        "Mechanizm klap" if c.app.live.plane.flap_open > 0.9 => {
            // z góry mechanizm zasłania skrzydło
            if c.world.inverse().transform_point3(c.app.scene.cam.eye()).y > -0.7 {
                return;
            }
            let m = a320_flaps::marks(c.app.live.plane.flaps);
            vec![
                (m[0], (150.0, -170.0), "przekładnia"),
                (m[1], (-190.0, 40.0), "korba"),
                (m[2], (-120.0, 150.0), "wózek z rolkami"),
                (m[3], (-150.0, 120.0), "belka prowadnicy"),
                (m[4], (40.0, 170.0), "szyna"),
                (m[5], (190.0, 90.0), "dźwignia owiewki"),
                (m[6], (170.0, -110.0), "wał napędowy"),
                (m[7], (190.0, -60.0), "klapa"),
            ]
        }
        "Koła i hamulce" => {
            let at = |x: f32, y: f32, z: f32| wheel + Vec3::new(x, y, z);
            vec![
                (at(-0.10, 0.45, 0.66), (-210.0, -60.0), "opona z rowkami na wodę"),
                (at(0.17, 0.12, 0.56), (330.0, 130.0), "felga z dwóch połówek"),
                (at(0.0, 0.0, 0.63), (250.0, 210.0), "osłona piasty"),
                (at(0.20, 0.10, -0.24), (190.0, -120.0), "tłoczki hamulca"),
            ]
        }
        _ => return,
    };
    let k = (c.app.scene.rect.height() / 1300.0).clamp(0.4, 1.2);
    for (q, (dx, dy), text) in list {
        let Some(s) = c.pr(q) else { continue };
        let t = s + vec2(dx, dy) * k;
        c.p.line_segment([s, t], Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 170)));
        c.p.circle_filled(s, 3.0, Color32::WHITE);
        c.tag_at(t, text, Color32::WHITE);
    }
}
