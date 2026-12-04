//! Symulacja kokpitu A350 dla zakładek modułu „Kokpit”: stan lotu i ekranów w chwili `t` scenariusza
//! (start, zakręt, podejście, zmiana zasięgu ND, rozruch i pożar silnika, sidestick, autopilot, uruchamianie
//! kokpitu „zimnego i ciemnego”, pulpit z dźwigniami).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CkMode {
    Home,
    Screens,
    Pfd,
    Nd,
    Ecam,
    Stick,
    Fcu,
    Overhead,
    Pedestal,
}

/// Stan kokpitu w chwili scenariusza.
#[derive(Clone, Debug)]
pub struct CkState {
    pub pitch: f32,
    pub bank: f32,
    pub ias: f32,
    pub mach: Option<f32>,
    pub alt: f32,
    pub alt_sel: f32,
    pub vs: f32,
    pub hdg: f32,
    pub hdg_sel: f32,
    pub spd_sel: f32,
    pub fma: [&'static str; 5],
    pub ground: bool,
    pub gear_down: bool,
    pub flaps: f32,
    pub conf: &'static str,
    pub n1: f32,
    pub n2: f32,
    pub egt: f32,
    pub thr_lever: f32,
    pub nd_range: f32,
    pub stick: (f32, f32),
    pub ap: bool,
    pub athr: bool,
    /// Ekrany zgaszone (zimny i ciemny kokpit) – jasność 0–1.
    pub screens_on: f32,
    pub warning: Option<(&'static str, Vec<&'static str>, bool)>,
    pub memo: Vec<&'static str>,
    /// Podświetlony przycisk lub przełącznik (opis).
    pub action: &'static str,
    /// Przełączniki panelu górnego włączone (bateria, zasilanie, APU, pompy, światła…).
    pub overhead: [bool; 8],
    pub spoilers: f32,
}

fn sm(x: f32) -> f32 {
    let u = x.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}
fn lerp(a: f32, b: f32, u: f32) -> f32 {
    a + (b - a) * u.clamp(0.0, 1.0)
}

pub const CRUISE_FMA: [&str; 5] = ["SPEED", "ALT CRZ", "NAV", "", "AP1\n1FD2\nA/THR"];

pub fn cruise() -> CkState {
    CkState {
        pitch: 2.5,
        bank: 0.0,
        ias: 280.0,
        mach: Some(0.85),
        alt: 37000.0,
        alt_sel: 37000.0,
        vs: 0.0,
        hdg: 84.0,
        hdg_sel: 84.0,
        spd_sel: 280.0,
        fma: CRUISE_FMA,
        ground: false,
        gear_down: false,
        flaps: 0.0,
        conf: "CONF 0",
        n1: 84.6,
        n2: 92.0,
        egt: 690.0,
        thr_lever: 0.55,
        nd_range: 80.0,
        stick: (0.0, 0.0),
        ap: true,
        athr: true,
        screens_on: 1.0,
        warning: None,
        memo: vec![],
        action: "",
        overhead: [true; 8],
        spoilers: 0.0,
    }
}

/// Długość scenariusza (s) – po nim przycisk „Jeszcze raz”.
pub fn duration(m: CkMode, scn: i32) -> f32 {
    match (m, scn) {
        (CkMode::Pfd, 0) => 40.0,
        (CkMode::Pfd, 1) => 30.0,
        (CkMode::Pfd, _) => 40.0,
        (CkMode::Nd, _) => 26.0,
        (CkMode::Ecam, 0) => 40.0,
        (CkMode::Ecam, _) => 30.0,
        (CkMode::Stick, _) => 24.0,
        (CkMode::Fcu, _) => 32.0,
        (CkMode::Overhead, _) => 36.0,
        (CkMode::Pedestal, _) => 44.0,
        _ => 0.0,
    }
}

pub fn state(m: CkMode, scn: i32, t: f32) -> CkState {
    let mut s = cruise();
    let run = t >= 0.0;
    let t = t.max(0.0);
    match m {
        CkMode::Home | CkMode::Screens => {}
        CkMode::Pfd => match scn {
            0 => {
                // start z pasa: rozbieg, oderwanie przy ok. 150 kt, wznoszenie
                s = ground_state();
                if run {
                    s.thr_lever = 0.85;
                    s.fma = ["MAN FLX", "SRS", "RWY", "", "1FD2\nA/THR"];
                    s.n1 = lerp(21.0, 88.0, t / 4.0);
                    s.n2 = lerp(64.0, 95.0, t / 4.0);
                    s.egt = lerp(450.0, 780.0, t / 5.0);
                    let roll = (t - 3.0).max(0.0);
                    s.ias = (roll * 8.0).min(175.0);
                    if t > 22.0 {
                        let k = t - 22.0;
                        s.pitch = lerp(0.0, 15.0, k / 4.0);
                        s.ground = k < 2.0;
                        s.alt = (k - 2.0).max(0.0).powf(1.4) * 70.0;
                        s.vs = if k > 2.0 { 2600.0 } else { 0.0 };
                        s.fma = ["MAN FLX", "SRS", "RWY TRK", "", "1FD2\nA/THR"];
                        s.gear_down = k < 6.0;
                        s.action = if k < 6.0 { "rotacja – sidestick do siebie" } else { "podwozie w górę" };
                    } else {
                        s.action = "rozbieg – dźwignie w FLX";
                    }
                    s.stick = (0.0, if (22.0..26.0).contains(&t) { 0.7 } else { 0.0 });
                }
            }
            1 => {
                // zakręt w przelocie: przechylenie 25°, nowy kurs
                if run {
                    let bank = if t < 3.0 { 0.0 } else if t < 7.0 { 25.0 * sm((t - 3.0) / 4.0) } else if t < 19.0 { 25.0 } else { 25.0 * (1.0 - sm((t - 19.0) / 4.0)) };
                    s.bank = bank;
                    s.hdg = 84.0 + 3.0 * ((t - 5.0).max(0.0)).min(16.0) * (bank / 25.0).max(0.3);
                    s.hdg = s.hdg.min(130.0);
                    s.hdg_sel = 130.0;
                    s.fma = ["SPEED", "ALT CRZ", "HDG", "", "AP1\n1FD2\nA/THR"];
                    s.pitch = 2.5 + bank / 25.0 * 0.8;
                    s.action = "kurs 130° na FCU – samolot sam skręca";
                }
            }
            _ => {
                // podejście i lądowanie
                s.alt = 3000.0;
                s.ias = 140.0;
                s.mach = None;
                s.spd_sel = 140.0;
                s.gear_down = true;
                s.flaps = 1.0;
                s.conf = "FULL";
                s.fma = ["SPEED", "G/S", "LOC", "CAT 3\nDUAL", "AP1+2\n1FD2\nA/THR"];
                s.n1 = 52.0;
                s.alt_sel = 3000.0;
                s.vs = -700.0;
                if run {
                    s.alt = (3000.0 - t * 85.0).max(0.0);
                    s.vs = if s.alt > 40.0 { -700.0 } else { -150.0 };
                    if s.alt < 50.0 {
                        s.fma = ["RETARD", "FLARE", "", "CAT 3\nDUAL", "AP1+2\n1FD2"];
                        s.pitch = 5.5;
                        s.n1 = 21.0;
                        s.thr_lever = 0.0;
                    }
                    if s.alt <= 0.0 {
                        s.ground = true;
                        s.fma = ["", "ROLL OUT", "", "CAT 3\nDUAL", "1FD2"];
                        s.ias = (140.0 - (t - 3000.0 / 85.0) * 7.0).max(20.0);
                        s.pitch = 0.0;
                        s.spoilers = 1.0;
                        s.vs = 0.0;
                        s.action = "przyziemienie – spojlery i ciąg wsteczny";
                    } else {
                        s.action = "podejście po ścieżce ILS";
                    }
                }
            }
        },
        CkMode::Nd => {
            if run {
                s.nd_range = if t < 6.0 { 80.0 } else if t < 11.0 { 40.0 } else { 20.0 };
                if t > 13.0 {
                    let u = ((t - 13.0) / 10.0).min(1.0);
                    s.bank = if u < 0.85 { 25.0 * sm(u * 5.0) } else { 25.0 * (1.0 - sm((u - 0.85) * 6.6)) };
                    s.hdg = 84.0 + 50.0 * sm(u);
                    s.hdg_sel = 134.0;
                    s.fma = ["SPEED", "ALT CRZ", "HDG", "", "AP1\n1FD2\nA/THR"];
                    s.action = "nowy kurs – mapa obraca się";
                } else {
                    s.action = "pokrętło zasięgu na panelu EFIS";
                }
            }
        }
        CkMode::Ecam => {
            if scn == 0 {
                s = ground_state();
                if run {
                    s.overhead = [true; 8];
                    let e1 = sm((t - 4.0) / 14.0);
                    s.n2 = lerp(0.0, 64.0, e1);
                    s.n1 = lerp(0.0, 21.0, sm((t - 9.0) / 10.0));
                    s.egt = if t > 9.0 { lerp(20.0, 560.0, sm((t - 9.0) / 4.0)) - lerp(0.0, 110.0, sm((t - 14.0) / 6.0)) } else { 20.0 };
                    s.memo = if t < 20.0 { vec!["ENG 1 START", "IGN A"] } else { vec!["ENG 1 AVAIL"] };
                    s.action = if t < 4.0 { "ENG START – IGN/START" } else if t < 9.0 { "ENG 1 MASTER – ON" } else { "rozruch – N2, potem paliwo i zapłon" };
                } else {
                    s.n1 = 0.0;
                    s.n2 = 0.0;
                    s.egt = 20.0;
                }
            } else if run {
                let lines_all = ["THR LEVER 1 ......IDLE", "ENG 1 MASTER ........OFF", "ENG 1 FIRE P/B ......PUSH", "AGENT 1 ..........DISCH"];
                if t >= 3.0 {
                    let done = (((t - 6.0) / 4.0).floor().max(0.0) as usize).min(4);
                    let lines: Vec<&'static str> = lines_all.iter().skip(done).copied().collect();
                    if t < 25.0 {
                        s.warning = Some(("ENG 1 FIRE", lines, t < 10.0));
                    }
                    s.n1 = if done >= 1 { lerp(84.6, 0.0, (t - 10.0) / 6.0) } else { 84.6 };
                    s.egt = if done >= 1 { lerp(940.0, 200.0, (t - 10.0) / 8.0) } else { 940.0 };
                    s.action = match done {
                        0 => "MASTER WARN – czerwony alarm i dzwonek",
                        1 => "dźwignia ciągu 1 – IDLE",
                        2 => "ENG 1 MASTER – OFF",
                        3 => "przycisk ENG 1 FIRE wciśnięty",
                        _ => "gaszenie – AGENT 1 DISCH",
                    };
                }
            }
        }
        CkMode::Stick => {
            if run {
                let seg = |a: f32, b: f32| sm((t - a) / 1.0) * (1.0 - sm((t - b) / 1.0));
                let side = seg(2.0, 5.0) - seg(13.0, 16.0);
                let pitch = seg(7.0, 10.0) * 0.6 - seg(18.0, 20.0) * 0.4;
                s.stick = (side, pitch);
                s.ap = false;
                s.fma = ["SPEED", "ALT", "HDG", "", "1FD2\nA/THR"];
                let bank_int = (|| {
                    let mut b = 0.0f32;
                    let steps = (t / 0.1) as i32;
                    for i in 0..steps {
                        let tt = i as f32 * 0.1;
                        let sd = sm((tt - 2.0) / 1.0) * (1.0 - sm((tt - 5.0) / 1.0)) - sm((tt - 13.0) / 1.0) * (1.0 - sm((tt - 16.0) / 1.0));
                        b = (b + sd * 1.5).clamp(-33.0, 33.0);
                    }
                    b
                })();
                s.bank = bank_int;
                s.pitch = 2.5 + pitch * 4.0;
                s.hdg = 84.0 + bank_int * 0.4;
                s.action = if side.abs() > 0.1 { "sidestick w bok – samolot się przechyla" } else if pitch.abs() > 0.1 { "sidestick do siebie – nos w górę" } else { "sidestick puszczony – samolot trzyma położenie" };
            }
        }
        CkMode::Fcu => {
            s.ap = false;
            s.fma = ["SPEED", "ALT", "NAV", "", "1FD2\nA/THR"];
            if run {
                s.ap = t > 3.0;
                if s.ap {
                    s.fma = ["SPEED", "ALT", "NAV", "", "AP1\n1FD2\nA/THR"];
                }
                if t > 8.0 {
                    s.alt_sel = 39000.0;
                    let u = ((t - 10.0) / 12.0).clamp(0.0, 1.0);
                    s.alt = lerp(37000.0, 39000.0, u);
                    s.vs = if u > 0.0 && u < 1.0 { 1500.0 } else { 0.0 };
                    s.pitch = 2.5 + if u > 0.0 && u < 1.0 { 2.0 } else { 0.0 };
                    s.fma = if u < 1.0 { ["THR CLB", "OP CLB", "NAV", "", "AP1\n1FD2\nA/THR"] } else { ["SPEED", "ALT", "NAV", "", "AP1\n1FD2\nA/THR"] };
                }
                if t > 16.0 {
                    s.hdg_sel = 120.0;
                    let u = ((t - 17.0) / 9.0).clamp(0.0, 1.0);
                    s.hdg = lerp(84.0, 120.0, sm(u));
                    s.bank = if u > 0.0 && u < 1.0 { 22.0 * (std::f32::consts::PI * u).sin() } else { 0.0 };
                    s.fma[2] = "HDG";
                }
                if t > 26.0 {
                    s.spd_sel = 290.0;
                    s.ias = lerp(280.0, 290.0, (t - 26.0) / 5.0);
                }
                s.action = if t < 3.0 { "AP1 – włączony" } else if t < 8.0 { "autopilot trzyma wysokość" } else if t < 16.0 { "pokrętło ALT – 39 000 ft, pociągnięte" } else if t < 26.0 { "pokrętło HDG – 120°, pociągnięte" } else { "pokrętło SPD – 290 kt" };
            }
        }
        CkMode::Overhead => {
            s = ground_state();
            s.screens_on = 0.0;
            s.overhead = [false; 8];
            if run {
                let on = |a: f32| t > a;
                s.overhead = [on(2.0), on(6.0), on(12.0), on(16.0), on(20.0), on(24.0), on(28.0), on(31.0)];
                s.screens_on = if t > 6.0 { sm((t - 6.0) / 3.0) } else if t > 2.0 { 0.25 } else { 0.0 };
                s.action = match () {
                    _ if t < 2.0 => "kokpit zimny i ciemny",
                    _ if t < 6.0 => "BAT 1 i BAT 2 – ON",
                    _ if t < 12.0 => "EXT PWR – zasilanie z płyty",
                    _ if t < 16.0 => "APU MASTER SW i START",
                    _ if t < 20.0 => "pompy paliwa – ON",
                    _ if t < 24.0 => "ADIRS – ustawianie nawigacji",
                    _ if t < 28.0 => "światła: NAV, BEACON",
                    _ => "znaki w kabinie: SEAT BELTS",
                };
                if t > 16.0 {
                    s.memo = vec!["APU AVAIL"];
                }
            }
        }
        CkMode::Pedestal => {
            s = ground_state();
            if run {
                let e = sm((t - 2.0) / 10.0);
                s.n2 = lerp(0.0, 64.0, e);
                s.n1 = lerp(0.0, 21.0, sm((t - 6.0) / 8.0));
                s.egt = lerp(20.0, 450.0, sm((t - 6.0) / 6.0));
                s.flaps = if t > 16.0 { 0.25 * sm((t - 16.0) / 3.0) } else { 0.0 };
                s.conf = if t > 17.0 { "CONF 1+F" } else { "CONF 0" };
                if t > 22.0 {
                    s.thr_lever = 0.85;
                    s.n1 = lerp(21.0, 88.0, (t - 22.0) / 4.0);
                    s.egt = lerp(450.0, 780.0, (t - 22.0) / 5.0);
                    s.ias = ((t - 24.0).max(0.0) * 8.0).min(170.0);
                    s.fma = ["MAN FLX", "SRS", "RWY", "", "1FD2\nA/THR"];
                }
                if t > 34.0 {
                    s.ground = false;
                    s.pitch = lerp(0.0, 15.0, (t - 34.0) / 4.0);
                    s.alt = (t - 35.0).max(0.0).powf(1.4) * 70.0;
                    s.gear_down = t < 38.0;
                    s.vs = 2600.0;
                }
                if t > 40.0 {
                    s.flaps = 0.25 * (1.0 - sm((t - 40.0) / 3.0));
                }
                s.action = match () {
                    _ if t < 16.0 => "ENG MASTER 1 i 2 – ON (rozruch)",
                    _ if t < 22.0 => "dźwignia klap – 1 (CONF 1+F)",
                    _ if t < 34.0 => "dźwignie ciągu – FLX",
                    _ if t < 38.0 => "rotacja i podwozie w górę",
                    _ => "klapy w górę",
                };
            }
        }
    }
    s
}

/// Na ziemi przed lotem: silniki stoją, samolot stoi na pasie.
pub fn ground_state() -> CkState {
    CkState {
        pitch: 0.0,
        ias: 0.0,
        mach: None,
        alt: 0.0,
        alt_sel: 5000.0,
        hdg: 270.0,
        hdg_sel: 270.0,
        spd_sel: 150.0,
        fma: ["", "", "", "", "1FD2"],
        ground: true,
        gear_down: true,
        n1: 21.0,
        n2: 64.0,
        egt: 450.0,
        thr_lever: 0.0,
        nd_range: 10.0,
        ap: false,
        athr: false,
        ..cruise()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takeoff_lifts_off() {
        let s = state(CkMode::Pfd, 0, 35.0);
        assert!(!s.ground && s.alt > 100.0);
        let s = state(CkMode::Ecam, 1, 5.0);
        assert!(s.warning.is_some());
    }
}
