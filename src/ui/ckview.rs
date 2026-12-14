//! Ekrany kokpitu w każdej zakładce: obraz PFD, ND i ECAM (oraz ekranów pomocniczych) trafia na prawdziwe
//! wyświetlacze w kokpicie 3D – nie ma osobnych ekranów w rogu sceny. Stan ekranów bierze się ze stanu samolotu
//! (lot czy postój, silniki, klapy, podwozie, drzwi…) i ze strony ECAM pasującej do modułu; nakładki modułów,
//! które liczą własne wskazania (APU, rozruch silnika, cykl, radar…), oddają je do „odbiornika” (`put_*`),
//! a ten nadpisuje obraz w następnej klatce.

use std::cell::RefCell;

use super::cockpit::{col, ecam, nd, pfd};
use crate::app::App;
use crate::ck::{self, CkState};
use crate::lesson::Anim;

/// Wskazania oddane przez nakładkę modułu w tej klatce.
#[derive(Default)]
pub struct Sink {
    pub pfd: Option<pfd::Pfd>,
    pub nd: Option<(nd::Nd, bool)>,
    pub ecam: Option<ecam::Ecam>,
    /// Parametry lotu policzone przez nakładkę (przebiegi z prawdziwymi wartościami): trafiają do stanu
    /// kokpitu, więc PFD, ND, ISIS, FCU i ekrany pomocnicze pokazują to samo.
    pub flight: Option<Flight>,
}

/// Lot w tej chwili: położenie, prędkości, wysokości, nastawy FCU i tryby autopilota.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub pitch: f32,
    pub bank: f32,
    pub ias: f32,
    pub mach: Option<f32>,
    pub alt: f32,
    pub alt_sel: f32,
    pub vs: f32,
    pub hdg: f32,
    pub spd_sel: f32,
    pub fma: [&'static str; 5],
    pub spoilers: f32,
    /// Kurs wybrany na FCU (°), kurs drogi lotniczej z planu lotu (°) i czy prędkość jest wybrana ręcznie.
    pub hdg_sel: f32,
    pub course: f32,
    pub spd_selected: bool,
    /// Położenie samolotu względem trasy (NM: w prawo, do przodu) – po zejściu z drogi lotniczej.
    pub pos: (f32, f32),
}

pub fn put_flight(app: &App, f: Flight) {
    app.sink.borrow_mut().flight = Some(f);
}

pub type SinkCell = RefCell<Sink>;

pub fn put_pfd(app: &App, p: pfd::Pfd) {
    app.sink.borrow_mut().pfd = Some(p);
}
pub fn put_nd(app: &App, n: nd::Nd, wx: bool) {
    app.sink.borrow_mut().nd = Some((n, wx));
}
pub fn put_ecam(app: &App, e: ecam::Ecam) {
    app.sink.borrow_mut().ecam = Some(e);
}

/// Wszystko, co pokazują ekrany kokpitu w tej chwili.
pub struct Displays {
    /// Stan lotu dla ekranów pomocniczych (MEMO, MFD, skrzynka ATC, profil pionowy, mapa, ISIS).
    pub s: CkState,
    pub pfd: pfd::Pfd,
    pub nd: nd::Nd,
    /// ND z obrazem radaru pogodowego.
    pub wx: bool,
    pub ecam: ecam::Ecam,
}

/// Strona ECAM dla zakładki (moduł, tytuł).
fn page_for(app: &App, module: &str, title: &str) -> Option<ecam::Page> {
    use ecam::Page as P;
    match module {
        "usterzenie" => Some(P::Fctl),
        // skrzydło: zakładki, w których ruszają się klapy, sloty, spojlery i lotki
        "skrzydlo" if matches!(title, "Klapy i sloty" | "Klapy i sloty w przekroju" | "Spojlery" | "Lotki i przechylanie" | "Siły w zakręcie") => Some(P::Fctl),
        "podwozie" => Some(P::Wheel),
        "drzwi" => Some(P::Door),
        "apu" => Some(P::Apu),
        "silnik" if app.tab().refuel => Some(P::Fuel),
        "silnik" => Some(P::Eng),
        "elektryka" => Some(P::Elec),
        "kadlub" => Some(P::Cruise),
        _ => None,
    }
}

/// Strona ECAM pasująca do otwartej zakładki (None – zakładka bez własnej strony).
pub fn tab_page(app: &App) -> Option<ecam::Page> {
    let m = app.loc.module?;
    page_for(app, app.topic().modules[m].id, app.tab().title)
}

/// Dane strony ECAM z bieżącego stanu samolotu.
fn sd(app: &App, page: ecam::Page) -> ecam::SdPage {
    let p = &app.live.plane;
    let air = p.air > 0.5;
    match page {
        ecam::Page::Fctl => {
            let sp = p.spoilers * 50.0;
            let sp_l = [sp + (-p.roll).max(0.0) * 25.0; 7];
            let sp_r = [sp + p.roll.max(0.0) * 25.0; 7];
            let k = (p.flaps * 4.0).round() as i32;
            ecam::SdPage::Fctl(ecam::Fctl {
                sp_l,
                sp_r,
                ail_l: p.roll * 25.0,
                ail_r: -p.roll * 25.0,
                elev: -p.pitch * 25.0,
                rudder: p.yaw * 30.0,
                pitch_trim: if air { 0.6 } else { 2.4 },
                slat: (p.flaps * 1.3).min(1.0),
                flap: p.flaps,
                conf: Some(["CONF 0", "CONF 1", "CONF 2", "CONF 3", "FULL"][k.clamp(0, 4) as usize]),
            })
        }
        ecam::Page::Wheel => {
            let hot = matches!(app.running.as_ref().map(|r| r.anim), Some(Anim::Touchdown));
            ecam::SdPage::Wheel(ecam::Wheel {
                brake_t: [if hot { 210.0 } else if air { 60.0 } else { 35.0 }; 12],
                tyre: [212.0; 12],
                steer: true,
                park_brk: !air && !hot,
                gear: if p.gear_up < 0.02 { ecam::GearInd::Down } else if p.gear_up > 0.98 { ecam::GearInd::Up } else { ecam::GearInd::Transit },
                doors: crate::model::gear::doors(p.gear_up).0,
                accu: (3.5, 3.5),
            })
        }
        ecam::Page::Door => {
            let mut open = [false; 8];
            for (k, o) in open.iter_mut().enumerate() {
                *o = p.doors[k] > 0.04 || (k == 0 && p.door > 0.04);
            }
            ecam::SdPage::Door(ecam::Door { open, armed: [air; 8], cargo: [false; 3] })
        }
        ecam::Page::Apu => ecam::SdPage::Apu(ecam::Apu {
            n: 100.0,
            egt: 385.0,
            egt_limit: 1050.0,
            avail: true,
            flap_open: true,
            gen_on: true,
            gen_load: 38.0,
            gen_v: 115.0,
            gen_hz: 400.0,
            bleed_open: true,
            bleed_psi: 42.0,
            fuel_used: Some(96.0),
            low_oil: false,
            fault: None,
        }),
        ecam::Page::Cruise => ecam::SdPage::Cruise(ecam::Cruise { ff: (ff_of(app), ff_of(app)), fu: if air { (9000.0, 9000.0) } else { (0.0, 0.0) }, delta_p: if air { 8.4 } else { 0.0 }, cab_alt: if air { 6000.0 } else { 300.0 }, cab_vs: 0.0, ldg_elev: 300.0, temps: [22.0, 23.0, 22.0] }),
        ecam::Page::Fuel => {
            let (_, t) = super::refuel::stage(app.refuel_t);
            ecam::SdPage::Fuel(ecam::Fuel { l: t[0] * 1000.0, c: t[1] * 1000.0, r: t[2] * 1000.0, fu: (0.0, 0.0), block: None, pumps: true, temps: (15.0, 15.0), all_ff: 0.0 })
        }
        ecam::Page::Eng => {
            let n1 = n1_of(app);
            let e = if n1 > 0.0 { ecam::EngData { ff: ff_of(app), n2: 60.0 + 0.38 * n1, n3: 68.0 + 0.3 * n1, oil_q: 18.5, oil_t: 90.0, oil_p: 48.0, vib: [0.3, 0.2, 0.2] } } else { ecam::EngData { ff: 0.0, n2: 0.0, n3: 0.0, oil_q: 18.5, oil_t: 18.0, oil_p: 0.0, vib: [0.0; 3] } };
            ecam::SdPage::Eng([e, e])
        }
        ecam::Page::Elec => match super::elec_ui::elec_state(app) {
            Some((_, s)) => ecam::SdPage::Elec(ecam::Elec { gen: [s.g1, s.g1, s.g2, s.g2], gen_fault: [s.g1f, s.g1f && s.g2f, s.g2f, s.g1f && s.g2f], apu: s.apu, ext: s.ext, rat: s.rat, bat: s.bat, ac1: s.ac1, ac2: s.ac2, ac_ess: s.ac_ess, dc1: s.dc1, dc2: s.dc2, dc_ess: s.dc_ess, shed: s.shed }),
            None => ecam::SdPage::Elec(ecam::Elec { gen: [air; 4], gen_fault: [false; 4], apu: !air, ext: false, rat: false, bat: true, ac1: true, ac2: true, ac_ess: true, dc1: true, dc2: true, dc_ess: true, shed: false }),
        },
    }
}

/// N1 silników z ciągu modelu (bieg jałowy ok. 20%, stoją – 0). W zakładkach modułu silnika obroty liczy scena
/// silnika (przepustnica, tryb pracy, włączony silnik) – ekran pokazuje to samo, co kręci się w scenie.
fn n1_of(app: &App) -> f32 {
    let p = &app.live.plane;
    if app.engine_mode().is_some() {
        let n1 = app.eng.n1 * 100.0;
        return if n1 > 1.0 { n1 } else { 0.0 };
    }
    if p.air > 0.5 {
        20.0 + 75.0 * p.thrust.max(0.25)
    } else if p.thrust > 0.01 {
        20.0 + 80.0 * p.thrust
    } else {
        0.0
    }
}

/// Przepływ paliwa na silnik (kg/h) z N1 – stojący silnik nie spala nic.
fn ff_of(app: &App) -> f32 {
    let n1 = n1_of(app);
    if n1 > 0.0 {
        600.0 + 25.0 * n1
    } else {
        0.0
    }
}

/// Stan lotu z modelu: w powietrzu – przelot (klapy, podwozie i położenie samolotu z modelu), na ziemi – postój.
fn state_of(app: &App) -> CkState {
    let p = &app.live.plane;
    let n1 = n1_of(app);
    let mut s = if p.air > 0.5 { ck::cruise() } else { ck::ground_state() };
    s.n1 = n1;
    s.n2 = if n1 > 0.0 { 60.0 + 0.38 * n1 } else { 0.0 };
    s.egt = if n1 > 0.0 { 400.0 + 3.4 * n1 } else { 20.0 };
    s.flaps = p.flaps;
    s.conf = ["CONF 0", "CONF 1", "CONF 2", "CONF 3", "FULL"][((p.flaps * 4.0).round() as usize).min(4)];
    s.spoilers = p.spoilers;
    s.gear_down = p.gear_up < 0.5;
    s.thr_lever = p.ck.thr;
    if p.air > 0.5 {
        s.pitch = p.att_pitch.to_degrees() + 2.5;
        s.bank = p.bank.to_degrees();
        s.hdg = 84.0 + p.att_yaw.to_degrees();
        if s.flaps > 0.1 || s.gear_down {
            // klapy albo podwozie wypuszczone – samolot nisko i wolno
            s.alt = 2000.0;
            s.alt_sel = 5000.0;
            s.ias = 165.0;
            s.spd_sel = 165.0;
            s.mach = None;
            s.fma = ["SPEED", "CLB", "NAV", "", "AP1\n1FD2\nA/THR"];
            s.nd_range = 20.0;
        }
    } else if n1 <= 0.0 {
        s.screens_on = 1.0;
    }
    s
}

/// Ekrany kokpitu w tej chwili (None – poza lekcją albo bez samolotu).
pub fn displays(app: &App) -> Option<Displays> {
    if app.screen != crate::app::Screen::Lesson {
        return None;
    }
    let time = app.time as f32;
    if let Some((_, _, s, _)) = super::ck_ui::ck_state(app) {
        let (pf, ndd, ec) = (super::ck_ui::pfd_of(&s, time), super::ck_ui::nd_of(&s), super::ck_ui::ecam_of(&s, time));
        return Some(Displays { s, pfd: pf, nd: ndd, wx: false, ecam: ec });
    }
    let mut s = state_of(app);
    let mut pf = super::ck_ui::pfd_of(&s, time);
    let mut ndd = super::ck_ui::nd_of(&s);
    let mut ec = super::ck_ui::ecam_of(&s, time);
    if s.ground {
        ndd.range = 10.0;
        ndd.target = "RW27R";
        ndd.route = Vec::new();
        ndd.wpts = Vec::new();
        ec.thr_mode = None;
    }
    // strona ECAM tematu zakładki
    let p = &app.live.plane;
    let air = p.air > 0.5;
    let page = app.loc.module.and_then(|m| page_for(app, app.topic().modules[m].id, app.tab().title));
    let page = page.unwrap_or(if air { ecam::Page::Cruise } else { ecam::Page::Door });
    ec.page = Some(sd(app, page));
    let mut memo = Vec::new();
    if !air && app.loc.module.is_some_and(|m| app.topic().modules[m].id == "podwozie") {
        memo.push(("AUTO BRK MED".to_string(), col::GREEN));
    }
    if p.spoilers > 0.3 && !air {
        memo.push(("GND SPLRS".to_string(), col::GREEN));
    }
    if !air && s.n1 <= 0.0 {
        memo.push(("PARK BRK".to_string(), col::GREEN));
    }
    ec.memo = memo;
    ec.page = ec.page.or(Some(sd(app, ecam::Page::Eng)));
    if app.tab().refuel {
        ec.fob = Some(super::refuel::stage(app.refuel_t).1.iter().sum::<f32>() * 1000.0);
    }
    // wskazania policzone przez nakładkę modułu
    let mut wx = false;
    {
        let k = app.sink.borrow();
        if let Some(fl) = k.flight {
            s.pitch = fl.pitch;
            s.bank = fl.bank;
            s.ias = fl.ias;
            s.mach = fl.mach;
            s.alt = fl.alt;
            s.alt_sel = fl.alt_sel;
            s.vs = fl.vs;
            s.hdg = fl.hdg;
            s.hdg_sel = fl.hdg_sel;
            s.spd_sel = fl.spd_sel;
            s.fma = fl.fma;
            s.spoilers = fl.spoilers;
            pf = super::ck_ui::pfd_of(&s, time);
            pf.spd_selected = fl.spd_selected;
            pf.hdg_sel = (fl.fma[2] == "HDG").then_some(fl.hdg_sel);
            pf.track = Some(fl.hdg + 2.0);
            ndd = super::ck_ui::nd_of(&s);
            // ND: trasa leży wzdłuż drogi lotniczej, a samolot skręca względem niej (w trybie HDG trasa jest
            // przerywana – samolot jej nie śledzi)
            ndd.base_hdg = fl.course;
            ndd.ac.hdg = fl.hdg - fl.course;
            (ndd.ac.x, ndd.ac.y) = fl.pos;
            ndd.off_route = fl.fma[2] == "HDG";
            ndd.hdg_sel = pf.hdg_sel;
        }
        if let Some(x) = &k.pfd {
            pf = x.clone();
        }
        if let Some((x, w)) = &k.nd {
            ndd = x.clone();
            wx = *w;
        }
        if let Some(x) = &k.ecam {
            ec = x.clone();
        }
    }
    pf.time = time;
    ec.time = time;
    Some(Displays { s, pfd: pf, nd: ndd, wx, ecam: ec })
}

/// ECAM silników w zakładkach rozruchu i awarii (EWD z N1 i EGT, strona ENG, alarm z procedurą).
pub fn engine_ecam(app: &App, g: &crate::sim::Gauges, fail: bool) {
    let e = ecam::EngData { ff: g.ff, n2: g.n2 * 0.93, n3: g.n2, oil_q: if fail && g.oil_p < 25.0 { 3.2 } else { 18.5 }, oil_t: g.oil_t, oil_p: g.oil_p, vib: [g.vib.min(10.0), g.vib * 0.6, g.vib * 0.4] };
    let idle = ecam::EngData { ff: 850.0, n2: 64.0, n3: 72.0, oil_q: 18.5, oil_t: 85.0, oil_p: 48.0, vib: [0.3, 0.2, 0.2] };
    let mut memo = Vec::new();
    if !fail {
        if g.starter {
            memo.push(("ENG 1 START".to_string(), col::GREEN));
        }
        if g.ign {
            memo.push(("IGN A".to_string(), col::GREEN));
        }
    }
    let warning = g.ecam.map(|(title, c)| ecam::Warning {
        title: title.to_string(),
        color: match c {
            2 => col::RED,
            1 => col::AMBER,
            _ => col::GREEN,
        },
        lines: g.actions.iter().map(|a| format!("-{a}")).collect(),
        master: c == 2,
    });
    let ec = ecam::Ecam {
        thr_mode: if fail { Some(("CLB", 92.4)) } else { None },
        n1: (g.n1, if fail { 84.6 } else { 0.0 }),
        egt: (g.egt, if fail { 688.0 } else { 18.0 }),
        egt_limit: if fail { 1000.0 } else { 750.0 },
        memo,
        warning,
        page: Some(ecam::SdPage::Eng([e, if fail { ecam::EngData { ff: 2400.0, n2: 88.0, n3: 95.0, oil_t: 110.0, oil_p: 60.0, ..idle } } else { ecam::EngData { ff: 0.0, n2: 0.0, n3: 0.0, oil_t: 18.0, oil_p: 0.0, vib: [0.0; 3], ..idle } }])),
        tat: if fail { -36.0 } else { 18.0 },
        sat: if fail { -66.0 } else { 18.0 },
        isa: 3.0,
        flt: if fail { "03:41".into() } else { "00:00".into() },
        gw: Some(310000.0),
        gwcg: Some(29.1),
        fob: Some(98000.0),
        time: app.time as f32,
        ..Default::default()
    };
    put_ecam(app, ec);
}
