//! Fizyka silnika: atmosfera wzorcowa, uproszczony obieg Braytona dwuprzepływowego turbowentylatora
//! (stacje 0, 2, 13, 25, 3, 4, 45, 5, 9), ciąg i zużycie paliwa, sprężarka, komora spalania, wały,
//! obejście, dopalacz oraz scenariusze rozruchu i awarii (przebiegi przykładowe).

const CP: f32 = 1005.0;
const R: f32 = 287.0;
const G: f32 = 1.4;
const LHV: f32 = 43.0e6;

/// Atmosfera wzorcowa ISA: (temperatura K, ciśnienie Pa) na wysokości `h` m.
pub fn isa(h: f32) -> (f32, f32) {
    if h <= 11000.0 {
        let t = 288.15 - 0.0065 * h;
        (t, 101325.0 * (t / 288.15).powf(5.2559))
    } else {
        (216.65, 22632.0 * (-(h - 11000.0) / 6341.6).exp())
    }
}

/// Stacja silnika: ciśnienie całkowite (Pa), temperatura (K), prędkość przepływu (m/s).
#[derive(Clone, Copy, Debug, Default)]
pub struct Station {
    pub num: &'static str,
    /// Położenie wzdłuż osi (j. tablicowe modelu).
    pub x: f32,
    pub p: f32,
    pub t: f32,
    pub v: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Cycle {
    pub st: Vec<Station>,
    /// Ciąg (N).
    pub thrust: f32,
    /// Przepływ powietrza: całkowity i przez rdzeń (kg/s).
    pub mdot: f32,
    pub mdot_core: f32,
    pub v_core: f32,
    pub v_bypass: f32,
    pub v0: f32,
    /// Przepływ paliwa (kg/s).
    pub fuel: f32,
    /// Obroty względne N1, N2 (0–1,05).
    pub n1: f32,
    pub n2: f32,
    pub opr: f32,
    pub bpr: f32,
    pub t4: f32,
    pub p_amb: f32,
    pub t_amb: f32,
    /// Ciąg od strumienia obejściowego (N).
    pub thrust_bypass: f32,
}

/// Punkt pracy turbowentylatora: dźwignia 0–1, prędkość lotu, wysokość, stosunek obejścia.
pub fn cycle(throttle: f32, v0: f32, h: f32, bpr: f32) -> Cycle {
    let thr = throttle.clamp(0.0, 1.0);
    let (ta, pa) = isa(h);
    let n = 0.62 + 0.4 * thr; // N2 od biegu jałowego do startu
    let n1 = 0.21 + 0.84 * thr.powf(0.9);
    let m0 = v0 / (G * R * ta).sqrt();
    let t2 = ta * (1.0 + 0.2 * m0 * m0);
    let p2 = pa * (1.0 + 0.2 * m0 * m0).powf(3.5);
    let fpr = 1.0 + 0.5 * n1.powf(2.0);
    let opr = 1.0 + 46.0 * ((n - 0.62) / 0.4).clamp(0.0, 1.0).powf(1.25).max(0.03) + 2.0 * n1;
    let comp = |pr: f32, t: f32| t * (1.0 + (pr.powf(0.2857) - 1.0) / 0.88);
    let t13 = comp(fpr, t2);
    let p13 = p2 * fpr;
    let p25 = p2 * fpr * (1.0 + 1.6 * n1);
    let t25 = comp(p25 / p2, t2);
    let p3 = p2 * opr;
    let t3 = comp(opr, t2);
    let t4 = 950.0 + 820.0 * thr.powf(1.2);
    let p4 = p3 * 0.95;
    // turbina WP napędza sprężarkę WP, turbina NP – wentylator i sprężarkę NP
    let t45 = t4 - (t3 - t25) * 1.06;
    let p45 = p4 * (t45 / t4).powf(3.5 / 0.9);
    let t5 = (t45 - ((t25 - t2) + bpr * (t13 - t2)) * 1.06).max(t2 + 180.0);
    let p5 = (p45 * (t5 / t45).powf(3.5 / 0.9)).max(pa * 1.05);
    let nozzle = |p: f32, t: f32| (2.0 * CP * t * (1.0 - (pa / p).min(1.0).powf(0.2857))).max(0.0).sqrt();
    let v_core = nozzle(p5, t5).max(v0 + 40.0);
    let v_byp = nozzle(p13, t13).max(v0 + 10.0);
    let mdot = 1440.0 * (p2 / 101325.0) * (288.15 / t2).sqrt() * n1.powf(1.15);
    let core = mdot / (1.0 + bpr);
    let byp = mdot - core;
    let f_core = core * (v_core - v0);
    let f_byp = byp * (v_byp - v0);
    let fuel = core * CP * (t4 - t3) / (LHV * 0.99);
    let st = vec![
        Station { num: "0", x: 0.0, p: pa, t: ta, v: v0 },
        Station { num: "2", x: 140.0, p: p2, t: t2, v: 160.0 + 0.2 * v0 },
        Station { num: "25", x: 270.0, p: p25, t: t25, v: 150.0 },
        Station { num: "3", x: 445.0, p: p3, t: t3, v: 120.0 },
        Station { num: "4", x: 545.0, p: p4, t: t4, v: 60.0 },
        Station { num: "45", x: 590.0, p: p45, t: t45, v: 250.0 },
        Station { num: "5", x: 690.0, p: p5, t: t5, v: 300.0 },
        Station { num: "9", x: 880.0, p: pa, t: t5 * (pa / p5).powf(0.2857).max(0.7), v: v_core },
    ];
    Cycle { st, thrust: f_core + f_byp, mdot, mdot_core: core, v_core, v_bypass: v_byp, v0, fuel, n1, n2: n, opr, bpr, t4, p_amb: pa, t_amb: ta, thrust_bypass: f_byp }
}

impl Cycle {
    /// Wartość (p, T, v) w miejscu x przekroju – interpolacja między stacjami.
    pub fn at(&self, x: f32) -> (f32, f32, f32) {
        let s = &self.st;
        if x <= s[1].x {
            let k = (x / s[1].x).clamp(0.0, 1.0);
            return (s[0].p + (s[1].p - s[0].p) * k, s[0].t + (s[1].t - s[0].t) * k, s[0].v + (s[1].v - s[0].v) * k);
        }
        for w in s[1..].windows(2) {
            if x <= w[1].x {
                let k = (x - w[0].x) / (w[1].x - w[0].x);
                // w komorze spalania temperatura rośnie stopniowo, ciśnienie prawie stałe
                return (w[0].p + (w[1].p - w[0].p) * k, w[0].t + (w[1].t - w[0].t) * k.powf(0.7), w[0].v + (w[1].v - w[0].v) * k);
            }
        }
        let l = s.last().unwrap();
        (l.p, l.t, l.v)
    }
}

/* ------------------------------------------------------------------ obejście */

/// Sprawność napędowa i względne zużycie paliwa przy stosunku obejścia `bpr` (moc rdzenia stała).
pub fn bypass_tradeoff(bpr: f32, v0: f32) -> (f32, f32, f32) {
    let core_power = 30.0e6;
    let core = 60.0;
    let m = core * (1.0 + bpr);
    let vj = (v0 * v0 + 2.0 * core_power / m).sqrt();
    let eta_p = 2.0 / (1.0 + vj / v0);
    let thrust = m * (vj - v0);
    // opór i masa gondoli rosną szybciej niż zysk
    let penalty = 1.0 + 0.0022 * bpr.powf(2.2);
    (eta_p, thrust / penalty, vj)
}

/* ------------------------------------------------------------------ sprężarka */

/// Sprężarka WP: spręż całkowity, punkt pracy i zapas do pompażu (ułamek; < 0 – pompaż).
pub fn compressor(stages: u32, pis: f32, n2: f32, vsv: bool) -> (f32, f32, f32, f32) {
    let pr_design = pis.powi(stages as i32);
    let n = n2.clamp(0.3, 1.1);
    let flow = n.powf(1.1);
    let pr = 1.0 + (pr_design - 1.0) * n * n;
    // linia pompażu: przy małych obrotach bez przestawnych kierownic łopatki pracują pod złym kątem
    let surge = 1.0 + (pr_design - 1.0) * flow.powf(1.6) * if vsv { 1.35 } else { 1.35 - 0.9 * (0.9 - n).max(0.0) * 4.0 };
    let margin = (surge - pr) / pr.max(1.0);
    (pr, flow, surge, margin)
}

/* ------------------------------------------------------------------ wały */

/// Obroty wałów (obr./min) dla układu: (nazwa, obroty, kolor wału 0–2).
pub fn spools(layout: &str, throttle: f32) -> Vec<(&'static str, f32, u8)> {
    let k = 0.25 + 0.75 * throttle;
    match layout {
        "jet1" => vec![("wał sprężarki i turbiny", 12500.0 * k, 2)],
        "tf3" => vec![("N1 – wentylator i turbina NP", 2700.0 * k, 0), ("N2 – sprężarka i turbina pośrednia", 8000.0 * k, 1), ("N3 – sprężarka i turbina WP", 12600.0 * k, 2)],
        "gtf" => vec![("wentylator (przez przekładnię)", 3200.0 * k, 0), ("N1 – sprężarka i turbina NP", 10000.0 * k, 1), ("N2 – sprężarka WP", 22000.0 * k, 2)],
        _ => vec![("N1 – wentylator i sprężarka NP", 3600.0 * k, 0), ("N2 – sprężarka i turbina WP", 13000.0 * k, 2)],
    }
}

/* ------------------------------------------------------------------ scenariusze */

/// Wskaźniki silnika w danej chwili scenariusza.
#[derive(Clone, Debug, Default)]
pub struct Gauges {
    pub n1: f32,
    pub n2: f32,
    pub egt: f32,
    /// Przepływ paliwa (kg/h).
    pub ff: f32,
    pub oil_p: f32,
    pub oil_t: f32,
    pub vib: f32,
    pub starter: bool,
    pub ign: bool,
    pub fuel_on: bool,
    pub flame: bool,
    pub fire: bool,
    /// Komunikat ECAM (tytuł, kolor: 0 – biały, 1 – bursztynowy, 2 – czerwony) i lista czynności.
    pub ecam: Option<(&'static str, u8)>,
    pub actions: Vec<&'static str>,
    /// Opis tego, co się dzieje.
    pub caption: &'static str,
    pub done: bool,
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

fn ramp(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

/// Rozruch silnika: `scenario` – normal, hot, hung, wet; `t` – sekundy od startu.
pub fn start(scenario: &str, t: f32) -> Gauges {
    let mut g = Gauges { oil_t: 20.0, ..Default::default() };
    let dur = 60.0;
    g.done = t > dur;
    g.starter = t > 1.0 && t < 30.0;
    // obroty N2 rozkręcane rozrusznikiem do ok. 22–25%
    let n2_motor = 25.0 * ramp(t, 1.0, 12.0);
    g.ign = t > 7.0 && t < 30.0;
    g.fuel_on = t > 12.0;
    g.oil_p = 30.0 * ramp(t, 2.0, 15.0) + 40.0 * ramp(t, 15.0, 40.0);
    g.oil_t = 20.0 + 30.0 * ramp(t, 15.0, 60.0);
    let light = 14.0;
    match scenario {
        "hot" => {
            g.n2 = if t < light { n2_motor } else if t < 24.0 { lerp(25.0, 42.0, ramp(t, light, 24.0)) } else { lerp(42.0, 22.0, ramp(t, 24.0, 34.0)) };
            g.egt = if t < light { 30.0 } else if t < 24.0 { lerp(60.0, 905.0, ramp(t, light, 24.0)) } else { lerp(905.0, 180.0, ramp(t, 24.0, 55.0)) };
            g.flame = t > light && t < 24.0;
            g.fuel_on = t > 12.0 && t < 24.0;
            g.ign = t > 7.0 && t < 24.0;
            g.starter = t > 1.0 && t < 55.0;
            if t > 24.0 {
                g.ecam = Some(("ENG 1 START FAULT – EGT OVERLIMIT", 1));
                g.actions = vec!["Komputer silnika odcina paliwo i zapłon", "Rozrusznik dalej kręci silnikiem „na sucho”", "Schłodzenie i wydmuchanie resztek paliwa"];
                g.caption = "Gorący start: temperatura spalin przekroczyła granicę 750 °C – komputer przerwał rozruch";
            } else {
                g.caption = if t < light { "Rozrusznik kręci środkiem silnika" } else { "Zapłon – ale temperatura spalin rośnie za szybko!" };
            }
        }
        "hung" => {
            g.n2 = if t < light { n2_motor } else if t < 40.0 { lerp(25.0, 40.0, ramp(t, light, 26.0)) } else { lerp(40.0, 20.0, ramp(t, 40.0, 50.0)) };
            g.egt = if t < light { 30.0 } else if t < 40.0 { lerp(60.0, 640.0, ramp(t, light, 40.0)) } else { lerp(640.0, 200.0, ramp(t, 40.0, 58.0)) };
            g.flame = t > light && t < 40.0;
            g.fuel_on = t > 12.0 && t < 40.0;
            g.starter = t > 1.0 && t < 55.0;
            if t > 40.0 {
                g.ecam = Some(("ENG 1 START FAULT – HUNG START", 1));
                g.actions = vec!["Paliwo odcięte", "Rozrusznik kręci silnikiem, żeby go schłodzić"];
                g.caption = "Zawis: silnik się zapalił, ale obroty utknęły na ok. 40% – rozruch przerwany";
            } else {
                g.caption = if t < light { "Rozrusznik kręci środkiem silnika" } else { "Płomień jest, ale silnik nie chce przyspieszać…" };
            }
        }
        "wet" => {
            g.n2 = if t < 28.0 { n2_motor } else { lerp(25.0, 24.0, ramp(t, 28.0, 40.0)) };
            g.egt = 30.0 + 10.0 * ramp(t, 12.0, 28.0);
            g.flame = false;
            g.fuel_on = t > 12.0 && t < 27.0;
            g.starter = t > 1.0 && t < 55.0;
            if t > 27.0 {
                g.ecam = Some(("ENG 1 START FAULT – IGN FAULT", 1));
                g.actions = vec!["Paliwo odcięte", "Rozrusznik wydmuchuje niespalone paliwo z silnika"];
                g.caption = "Mokry start: paliwo płynęło, ale się nie zapaliło – trzeba je wydmuchać";
            } else {
                g.caption = if t < 12.0 { "Rozrusznik kręci środkiem silnika" } else { "Paliwo płynie… ale temperatura spalin nie rośnie" };
            }
        }
        _ => {
            g.n2 = if t < light { n2_motor } else if t < 30.0 { lerp(25.0, 50.0, ramp(t, light, 30.0)) } else { lerp(50.0, 64.0, ramp(t, 30.0, 45.0)) };
            g.egt = if t < light { 30.0 } else if t < 26.0 { lerp(60.0, 640.0, ramp(t, light, 26.0)) } else { lerp(640.0, 470.0, ramp(t, 26.0, 45.0)) };
            g.flame = t > light;
            g.caption = if t < 7.0 {
                "Zawór rozrusznika otwarty – powietrze z APU kręci rozrusznikiem"
            } else if t < 12.0 {
                "N2 rośnie, świece iskrzą"
            } else if t < light {
                "Przy ok. 22% N2 regulator wpuszcza paliwo"
            } else if t < 30.0 {
                "Zapłon! Temperatura spalin (EGT) gwałtownie rośnie"
            } else if t < 45.0 {
                "Ok. 50% N2: silnik przyspiesza sam, rozrusznik się wyłącza"
            } else {
                "Bieg jałowy – silnik pracuje samodzielnie"
            };
            if t > 45.0 {
                g.ecam = Some(("ENG 1 – AVAIL", 0));
            }
        }
    }
    g.n1 = (g.n2 - 22.0).max(0.0) * 0.5 * if g.flame || scenario == "normal" && t > light { 1.0 } else { 0.6 };
    if scenario == "normal" {
        g.n1 = lerp(0.0, 20.0, ramp(t, 18.0, 48.0));
    }
    g.ff = if g.fuel_on { if g.flame { 300.0 + 6.0 * g.n2 } else { 250.0 } } else { 0.0 };
    g
}

/// Awaria w locie: przebieg, wskaźniki i komunikaty.
pub fn failure(kind: &str, t: f32) -> Gauges {
    let cruise = Gauges { n1: 86.0, n2: 95.0, egt: 720.0, ff: 2600.0, oil_p: 85.0, oil_t: 105.0, vib: 0.4, fuel_on: true, flame: true, ..Default::default() };
    let mut g = cruise.clone();
    g.done = t > 45.0;
    let shutdown = |g: &mut Gauges, t0: f32| {
        let k = ramp(t, t0, t0 + 12.0);
        g.n1 = lerp(g.n1, 8.0, k);
        g.n2 = lerp(g.n2, 18.0, k);
        g.egt = lerp(g.egt, 180.0, k);
        g.ff = if t > t0 { 0.0 } else { g.ff };
        g.flame = t <= t0;
        g.fuel_on = t <= t0;
        g.oil_p = lerp(g.oil_p, 12.0, k);
    };
    match kind {
        "bird" => {
            if t > 5.0 {
                g.vib = lerp(0.4, 3.8, ramp(t, 5.0, 6.0));
                g.n1 = lerp(86.0, 78.0, ramp(t, 5.0, 7.0));
                g.egt = lerp(720.0, 800.0, ramp(t, 5.0, 8.0));
                g.ecam = Some(("ENG 1 VIBRATION", 1));
                g.actions = vec!["THR LEVER 1 – zmniejszyć ciąg", "Obserwować drgania i EGT", "Gdy drgania nie maleją – wyłączyć silnik"];
                g.caption = "Ptak uderzył w wentylator: łopaty są wygięte, silnik mocno drga";
            } else {
                g.caption = "Wznoszenie po starcie – przed samolotem stado ptaków";
            }
            if t > 20.0 {
                shutdown(&mut g, 20.0);
                g.vib = lerp(3.8, 1.2, ramp(t, 20.0, 30.0));
                g.caption = "Drgania nie maleją – załoga wyłącza silnik i zawraca na lotnisko";
            }
        }
        "fbo" => {
            if t > 4.0 {
                g.vib = 10.0;
                g.n1 = lerp(86.0, 30.0, ramp(t, 4.0, 6.0));
                g.ecam = Some(("ENG 1 FAIL", 2));
                g.actions = vec!["THR LEVER 1 – IDLE", "ENG MASTER 1 – OFF", "Rozważyć przyciski gaśnicze"];
                g.caption = "Urwana łopata: pancerz obudowy ją zatrzymał, ale niewyważony wirnik bardzo drga";
                shutdown(&mut g, 7.0);
            } else {
                g.caption = "Start – pełny ciąg";
            }
        }
        "flameout" => {
            if t > 6.0 {
                g.ecam = Some(("ENG 1 FLAMEOUT", 1));
                g.flame = t > 22.0;
                g.n2 = if t < 22.0 { lerp(95.0, 40.0, ramp(t, 6.0, 20.0)) } else { lerp(40.0, 92.0, ramp(t, 22.0, 40.0)) };
                g.n1 = g.n2 * 0.85;
                g.egt = if t < 22.0 { lerp(720.0, 250.0, ramp(t, 6.0, 15.0)) } else { lerp(250.0, 700.0, ramp(t, 22.0, 35.0)) };
                g.ign = t > 8.0;
                g.actions = vec!["ENG MODE – IGN (świece włączone ciągle)", "Silnik wiatrakuje – ponowny rozruch w locie", "Omijać najgęstszy opad"];
                g.caption = if t < 22.0 { "Ulewa zgasiła płomień – silnik wiatrakuje, kręcony pędem powietrza" } else { "Świece zapaliły mieszankę – silnik wrócił do pracy" };
            } else {
                g.caption = "Przelot przez ulewę – do silnika wpada ogromna ilość wody";
            }
        }
        "fire" => {
            if t > 4.0 {
                g.fire = t < 26.0;
                g.ecam = Some(("ENG 1 FIRE", 2));
                g.actions = vec!["THR LEVER 1 – IDLE", "ENG MASTER 1 – OFF", "ENG 1 FIRE P/B – PUSH (odcina paliwo, powietrze, prąd)", "AGENT 1 – DISCH (pierwsza butla gaśnicza)", "Po 30 s, gdy dalej się pali – AGENT 2"];
                shutdown(&mut g, 10.0);
                g.caption = if t < 20.0 { "Czujniki wykryły pożar pod osłoną silnika – dzwonek i czerwone światło" } else { "Gaz z butli gaśniczej zdusił ogień" };
            } else {
                g.caption = "Przelot – wszystko w normie";
            }
        }
        "oil" => {
            if t > 3.0 {
                g.oil_p = lerp(85.0, 10.0, ramp(t, 3.0, 25.0));
                g.oil_t = lerp(105.0, 160.0, ramp(t, 3.0, 25.0));
                g.ecam = Some((if t < 18.0 { "ENG 1 OIL LO PR" } else { "ENG 1 OIL HI TEMP" }, 1));
                g.actions = vec!["THR LEVER 1 – IDLE", "Gdy ciśnienie oleju poniżej granicy – ENG MASTER 1 – OFF"];
                g.caption = "Wyciek przy łożysku: ciśnienie oleju spada, temperatura rośnie";
                if t > 25.0 {
                    shutdown(&mut g, 25.0);
                    g.caption = "Silnik wyłączony, zanim łożysko się zatrze";
                }
            } else {
                g.caption = "Przelot – wszystko w normie";
            }
        }
        "ash" => {
            if t > 4.0 {
                g.egt = lerp(720.0, 900.0, ramp(t, 4.0, 14.0));
                g.ecam = Some(("ENG 1 EGT OVERLIMIT", 1));
                g.actions = vec!["Zawrócić o 180° – wylecieć z chmury pyłu", "THR LEVERS – IDLE (mniej topi się pył)", "Po wyjściu z chmury – ponowny rozruch"];
                g.caption = "Pył wulkaniczny topi się w komorze i osiada na łopatkach turbiny – nocą widać ognie św. Elma";
                if t > 16.0 {
                    shutdown(&mut g, 16.0);
                    g.caption = "Silnik zgasł – szkliwo zatkało kanały; po wyjściu z chmury da się go uruchomić";
                }
            } else {
                g.caption = "Przelot nocą – przed samolotem niewidoczna chmura pyłu";
            }
        }
        "turbine" => {
            if t > 4.0 {
                g.vib = lerp(0.4, 5.5, ramp(t, 4.0, 5.0));
                g.egt = lerp(720.0, 850.0, ramp(t, 4.0, 8.0));
                g.ecam = Some(("ENG 1 VIBRATION / EGT", 1));
                g.actions = vec!["THR LEVER 1 – IDLE", "ENG MASTER 1 – OFF"];
                g.caption = "Urwała się łopatka turbiny – obudowa ją zatrzymała, ale turbina straciła wyważenie";
                shutdown(&mut g, 10.0);
            } else {
                g.caption = "Wznoszenie – silnik na dużym ciągu";
            }
        }
        _ => {
            // pompaż
            if t > 4.0 && t < 14.0 {
                let bang = ((t - 4.0) * 1.3).fract() < 0.15;
                g.egt = 720.0 + 120.0 * ramp(t, 4.0, 10.0) + if bang { 60.0 } else { 0.0 };
                g.n1 = 86.0 - 10.0 * ramp(t, 4.0, 8.0);
                g.vib = if bang { 2.5 } else { 1.2 };
                g.ecam = Some(("ENG 1 STALL", 1));
                g.actions = vec!["THR LEVER 1 – IDLE", "Obserwować EGT i obroty", "Gdy pompaż ustał – powoli zwiększać ciąg"];
                g.caption = "Pompaż: przepływ w sprężarce zrywa się i cofa – huki, płomienie z wlotu i wylotu";
            } else if t >= 14.0 {
                g.n1 = lerp(76.0, 40.0, ramp(t, 14.0, 20.0));
                g.egt = lerp(840.0, 520.0, ramp(t, 14.0, 24.0));
                g.ecam = Some(("ENG 1 STALL", 1));
                g.actions = vec!["Dźwignia na biegu jałowym – pompaż ustał"];
                g.caption = "Po zmniejszeniu ciągu przepływ się uspokoił – silnik pracuje dalej";
            } else {
                g.caption = "Wznoszenie – silnik na dużym ciągu";
            }
        }
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takeoff_thrust_is_realistic() {
        let c = cycle(1.0, 0.0, 0.0, 9.3);
        assert!(c.thrust > 300e3 && c.thrust < 560e3, "ciąg {}", c.thrust);
        assert!(c.opr > 40.0 && c.opr < 60.0, "spręż {}", c.opr);
        let cr = cycle(0.85, 250.0, 11000.0, 9.3);
        assert!(cr.thrust < c.thrust * 0.4, "przelot {}", cr.thrust);
        assert!(c.thrust_bypass > c.thrust * 0.6);
    }

    #[test]
    fn scenarios_finish() {
        for s in ["normal", "hot", "hung", "wet"] {
            assert!(start(s, 100.0).done);
        }
        assert!(start("normal", 50.0).n2 > 55.0);
        assert!(start("hot", 26.0).ecam.is_some());
        for f in ["surge", "bird", "fbo", "flameout", "fire", "oil", "ash", "turbine"] {
            assert!(failure(f, 30.0).ecam.is_some(), "{f}");
        }
    }

    #[test]
    fn compressor_surges_without_vsv() {
        assert!(compressor(9, 1.3, 0.6, true).3 > 0.0);
        assert!(compressor(9, 1.3, 0.6, false).3 < 0.0);
    }
}
