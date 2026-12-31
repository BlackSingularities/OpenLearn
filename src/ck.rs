//! Kokpit A320 – przebiegi etapami modułu „Kokpit”: mapa ND (zasięg, zakręt na trasie, lotniska, inny samolot,
//! tryby ROSE i PLAN), ECAM (rozruch silników i pożar silnika w locie) i panel autopilota FCU. Stan ekranów,
//! okienek FCU, lampek i pokręteł w chwili `t`; lot liczony prostą symulacją (`fly`), przyspieszoną `RATE` razy.

use glam::{Vec2, Vec3};

use crate::model::a320_cockpit::{self as m, Knobs};
use crate::story::{self, sm, st, stage_at, total, Stage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CkMode {
    /// Mapa ND.
    Nd,
    /// ECAM: rozruch silników na ziemi.
    Start,
    /// ECAM: pożar silnika w locie.
    Fire,
    /// Panel autopilota.
    Fcu,
}

const BLUE: [u8; 3] = [56, 189, 248];
const GREEN: [u8; 3] = [34, 197, 94];
const ORANGE: [u8; 3] = [245, 158, 11];
const RED: [u8; 3] = [239, 68, 68];
const VIOLET: [u8; 3] = [167, 139, 250];
const YELLOW: [u8; 3] = [250, 204, 21];
const PINK: [u8; 3] = [232, 121, 249];
const GREY: [u8; 3] = [148, 163, 184];

const ND: &[Stage] = &[
    st("Mapa przed nosem", BLUE, 8.0, "Żółty znaczek na dole to nasz samolot, a nad nim jest to, co mamy przed sobą. Zielona linia to zaplanowana trasa, a romby to jej punkty. Biały to następny punkt, do którego lecimy. Jego nazwa, kierunek i odległość są w prawym górnym rogu."),
    st("Oddalenie mapy", VIOLET, 9.0, "Pokrętłem zasięgu pilot oddala mapę jak na telefonie: teraz widać 80, a potem 160 mil morskich przed samolotem. Mila morska to 1852 m, więc 160 mil to prawie 300 km."),
    st("Przybliżenie mapy", YELLOW, 6.0, "Zasięg 20 mil. Trasa jest ta sama, ale widać dokładniej to, co blisko. Przerywany łuk oznacza połowę zasięgu, czyli tutaj 10 mil."),
    st("Zakręt na trasie", GREEN, 13.0, "Samolot dolatuje do punktu i sam skręca, zanim do niego dotrze, żeby gładko wejść na następny odcinek. Obraca się mapa, a nie samolot: na ekranie nos jest zawsze u góry. Żółta kreska wskazuje kurs na podziałce, bez końcowego zera (24 to 240°)."),
    st("Lotniska", PINK, 6.0, "Przycisk ARPT dorysowuje lotniska jako różowe gwiazdki. Obok są przyciski innych warstw: punktów, radiolatarni i ograniczeń. Pilot włącza tylko to, czego teraz potrzebuje, bo inaczej mapa byłaby nieczytelna."),
    st("Inny samolot", ORANGE, 9.0, "Biały romb to inny samolot w pobliżu, wykryty przez system TCAS. Liczba −10 znaczy, że leci 1000 stóp (ok. 300 m) pod nami. To zwykły, bezpieczny odstęp na trasie. Gdyby samoloty się zbliżały, symbol zrobiłby się bursztynowy, a potem czerwony."),
    st("Widok dookoła i plan", GREY, 12.0, "W trybie ROSE samolot jest na środku, więc widać też to, co za nim. W trybie PLAN północ jest u góry, jak na papierowej mapie. Tak piloci sprawdzają trasę przed lotem."),
];

const START: &[Stage] = &[
    st("Przygotowanie", BLUE, 7.0, "Samolot stoi, prąd i sprężone powietrze daje APU. Pilot przekręca pokrętło ENG MODE na IGN/START. Na dolnym ekranie ECAM sama pojawia się strona ENGINE, bo za chwilę będzie potrzebna."),
    st("ENG MASTER 2 – włączony", ORANGE, 8.0, "Pilot przestawia dźwigienkę ENG MASTER 2 na ON. Dalej wszystko robi komputer silnika: otwiera zawór i sprężone powietrze rozkręca rdzeń. Na ekranie rosną obroty N2. Szare tło oznacza, że trwa rozruch."),
    st("Zapłon i paliwo", RED, 8.0, "Przy ok. 16% obrotów rdzenia włącza się świeca, a przy ok. 22% do komory wpływa paliwo. Mieszanka się zapala. Widać to po temperaturze spalin EGT, która szybko rośnie. Piloci pilnują, żeby nie była za wysoka."),
    st("Silnik pracuje sam", GREEN, 7.0, "Przy ok. 50% obrotów rozrusznik się odłącza, bo silnik rozpędza się już sam. Ustala się bieg jałowy: rdzeń ok. 58%, wentylator ok. 20%. Szare tło znika."),
    st("Teraz silnik 1", ORANGE, 14.0, "Drugi silnik rusza tak samo. Liczniki po lewej stronie ekranu to silnik 1 (lewy), po prawej – silnik 2 (prawy)."),
    st("Po rozruchu", GREEN, 8.0, "Pokrętło wraca na NORM. Strona ENGINE znika i pojawia się WHEEL z hamulcami i podwoziem, przydatna przy kołowaniu. ECAM sam wybiera stronę pasującą do etapu lotu."),
];

const FIRE: &[Stage] = &[
    st("Alarm", RED, 8.0, "Czujniki przy silniku 1 wykryły ogień. Świeci czerwona lampka MASTER WARN, rozlega się dzwonek, a na ekranie ECAM pojawia się czerwony tytuł ENG 1 FIRE. Pod nim jest niebieska lista: co po kolei zrobić. Naciśnięcie MASTER WARN wycisza dzwonek."),
    st("Dźwignia ciągu na IDLE", ORANGE, 8.0, "Pierwszy punkt listy: dźwignia ciągu 1 na bieg jałowy. Gdy pilot to zrobi, punkt sam znika z ekranu. Drugi silnik dostaje więcej mocy. A320 jest tak zbudowany, że może lecieć na jednym."),
    st("ENG MASTER 1 – wyłączony", ORANGE, 8.0, "Pilot odcina paliwo silnika 1. Drugi pilot najpierw potwierdza, że to właściwa dźwigienka. Pomyłka i wyłączenie zdrowego silnika byłyby groźniejsze niż sam pożar."),
    st("Przycisk ENG 1 FIRE", RED, 8.0, "Na panelu nad głową świeci czerwony przycisk pod klapką. Wciśnięcie odcina silnik od samolotu: zamyka paliwo, płyn hydrauliczny i powietrze, wyłącza generator. Zapala się SQUIB, czyli butle gaśnicze są gotowe."),
    st("Gaśnica", YELLOW, 11.0, "Lista każe odczekać 10 sekund, aż silnik zwolni. Wtedy pęd powietrza nie wywieje gazu gaśniczego. Potem pilot wciska AGENT 1 i pierwsza butla wyrzuca gaz do gondoli. Napis DISCH znaczy, że jest pusta. Jest też druga butla, gdyby pożar trwał dalej."),
    st("Ogień zgaszony", GREEN, 11.0, "Czerwone światło gaśnie. ECAM pokazuje stronę STATUS: co po wyłączeniu silnika nie działa i o czym pamiętać przy lądowaniu. Czerwone LAND ASAP zostaje, więc załoga leci na najbliższe odpowiednie lotnisko."),
];

const FCU: &[Stage] = &[
    st("Włączenie autopilota", GREEN, 8.0, "Pilot naciska AP1 i na przycisku zapalają się zielone kreski, a na PFD w prawym górnym rogu pojawia się napis AP1. Od teraz komputer steruje samolotem. Kreski w okienkach SPD i HDG oznaczają, że prędkość i kurs wybiera komputer według planu lotu."),
    st("Nowa wysokość", BLUE, 8.0, "Kontroler pozwala wznieść się wyżej. Pilot kręci pokrętłem ALT i ustawia 31 000 stóp (ok. 9450 m). Samo przekręcenie jeszcze nic nie robi. Dopiero gdy pilot pociągnie pokrętło do siebie, samolot zaczyna się wznosić."),
    st("Wznoszenie", VIOLET, 17.0, "Automat ciągu dodaje mocy (na PFD: THR CLB), a autopilot podnosi nos (OP CLB). Przed nową wysokością samolot sam łagodnie się wyrównuje. Potem na PFD jest ALT CRZ, czyli trzyma wysokość."),
    st("Nowy kurs", ORANGE, 16.0, "Kontroler prosi o skręt. Pilot ustawia pokrętłem HDG kurs 310° i pociąga je. Samolot przechyla się o 25° i skręca. Na mapie ND trasa jest teraz linią przerywaną, bo samolot już jej nie pilnuje."),
    st("Powrót na trasę", GREEN, 18.0, "Pilot wciska pokrętło HDG. Pociągnięcie znaczy „ja wybieram”, a wciśnięcie – „niech wybiera komputer”. W okienku wracają kreski z kropką, a samolot sam wraca na zieloną trasę."),
    st("Mniejsza prędkość", YELLOW, 12.0, "Tak samo działa prędkość: pilot ustawia 260 węzłów (ok. 480 km/h) i pociąga pokrętło. Automat ciągu zmniejsza moc silników. Dźwignie ciągu stoją cały czas w tym samym miejscu – w A320 nie ruszają się same."),
];

pub fn stages(md: CkMode) -> &'static [Stage] {
    match md {
        CkMode::Nd => ND,
        CkMode::Start => START,
        CkMode::Fire => FIRE,
        CkMode::Fcu => FCU,
    }
}

/// Chwila przed pierwszym etapem (kamera dolatuje).
pub const LEAD: f32 = 1.2;

pub fn clock(md: CkMode, t: f32) -> f32 {
    (t - LEAD).clamp(0.0, total(stages(md)))
}
pub fn done(md: CkMode, t: f32) -> bool {
    t - LEAD > total(stages(md))
}
pub fn stage_now(md: CkMode, t: f32) -> usize {
    let s = stages(md);
    stage_at(s, clock(md, t)).clamp(0, s.len() as i32 - 1) as usize
}
pub fn flight(md: CkMode) -> bool {
    md != CkMode::Start
}

/* ------------------------------------------------------------------ stan */

/// Tryb mapy ND.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NdMode {
    #[default]
    Arc,
    Rose,
    Plan,
}

/// Tryby autopilota na górze PFD (FMA): automat ciągu, pion, uzbrojony pion, poziom, uzbrojony poziom.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Fma {
    pub thr: &'static str,
    pub vert: &'static str,
    pub vert_arm: &'static str,
    pub lat: &'static str,
    pub lat_arm: &'static str,
}

/// Okienka FCU: None – kreski; kropka – wartość prowadzi komputer (tryb zarządzany).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fcu {
    pub spd: Option<f32>,
    pub spd_dot: bool,
    pub hdg: Option<f32>,
    pub hdg_dot: bool,
    pub alt: f32,
    pub vs: Option<f32>,
    pub ap1: bool,
    pub athr: bool,
}

impl Default for Fcu {
    fn default() -> Self {
        Self { spd: None, spd_dot: true, hdg: None, hdg_dot: true, alt: 29000.0, vs: None, ap1: true, athr: true }
    }
}

/// Rozruch jednego silnika: zawór rozrusznika, świeca, szare tło N2.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Starter {
    pub valve: bool,
    pub ign: bool,
    pub grey: bool,
}

/// Lista na dole ekranu E/WD przy pożarze i po nim.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Warn {
    #[default]
    None,
    /// Procedura ENG 1 FIRE: ile punktów wykonano.
    Fire(u8),
    Shut,
}

/// Miejsce w kokpicie, w którym pilot coś robi (kółko i podpis na obrazie).
pub type Act = (Vec3, &'static str);

#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub stage: usize,
    pub pitch: f32,
    pub bank: f32,
    pub ias: f32,
    pub alt: f32,
    pub vs: f32,
    pub hdg: f32,
    /// Położenie nad mapą (mile morskie: na wschód, na północ) i odcinek trasy.
    pub pos: Vec2,
    pub leg: usize,
    /// Trasa pilnowana przez autopilota (NAV) – linia ciągła na ND.
    pub nav: bool,
    pub fma: Fma,
    pub fcu: Fcu,
    pub nd: NdMode,
    pub range: f32,
    pub arpt: bool,
    /// Inny samolot: położenie nad mapą i różnica wysokości (setki stóp).
    pub traffic: Option<(Vec2, i32)>,
    pub n1: [f32; 2],
    pub n2: [f32; 2],
    pub egt: [f32; 2],
    pub ff: [f32; 2],
    pub start: [Starter; 2],
    /// Strona dolnego ekranu ECAM (`a320_du`): 0 WHEEL, 5 ENGINE, 6 STATUS, 7 CRUISE.
    pub page: u32,
    pub warn: Warn,
    /// Sekundy do odpalenia butli (odliczanie na liście ECAM).
    pub count: Option<u8>,
    /// Lampki: MASTER WARN, FIRE silnika 1, SQUIB, DISCH.
    pub master_warn: bool,
    pub fire: bool,
    pub squib: bool,
    pub disch: bool,
    pub knobs: Knobs,
    pub act: Option<Act>,
}

/* ------------------------------------------------------------------ trasa i lot */

/// Trasa (mile morskie na wschód i na północ) i nazwy punktów. Lot zaczyna się w pierwszym punkcie.
pub const ROUTE: [(Vec2, &str); 7] = [
    (Vec2::new(0.0, 0.0), "SUBIX"),
    (Vec2::new(-37.0, 0.0), "LOMRA"),
    (Vec2::new(-70.0, -24.0), "OKECI"),
    (Vec2::new(-112.0, -20.0), "BABKO"),
    (Vec2::new(-150.0, -50.0), "TUSIN"),
    (Vec2::new(-210.0, -48.0), "RUDKA"),
    (Vec2::new(-280.0, -90.0), "SOXER"),
];
/// Lotniska pokazywane po wciśnięciu ARPT.
pub const AIRPORTS: [(Vec2, &str); 5] = [
    (Vec2::new(-33.0, -11.0), "EPLL"),
    (Vec2::new(-48.0, -2.0), "EPBY"),
    (Vec2::new(-56.0, -20.0), "EPPO"),
    (Vec2::new(-20.0, 9.0), "EPMO"),
    (Vec2::new(-82.0, -33.0), "EPZG"),
];

/// Ile razy szybciej niż naprawdę płynie lot w przebiegach.
pub const RATE: f32 = 6.0;
const BANK: f32 = 25.0;
/// Początek lotu w laboratorium ND: tak, żeby zakręt nad drugim punktem wypadł w etapie o zakręcie.
const ND_X0: f32 = -17.0;

/// Kurs (°) z wektora mapy.
pub fn course(d: Vec2) -> f32 {
    d.x.atan2(d.y).to_degrees().rem_euclid(360.0)
}
/// Różnica kursów −180…180°.
pub fn turn(from: f32, to: f32) -> f32 {
    (to - from + 540.0).rem_euclid(360.0) - 180.0
}
/// Prędkość względem powietrza i ziemi (kt) dla prędkości przyrządowej i wysokości; wiatr 250°/15 kt pomijalnie mały.
pub fn tas(ias: f32, alt: f32) -> f32 {
    ias * (1.0 + alt / 1000.0 * 0.0185)
}

/// Polecenia dla autopilota w chwili `t`: kurs (None – trasa NAV), wysokość, prędkość.
struct Cmd {
    hdg: Option<f32>,
    alt: f32,
    spd: f32,
}

#[derive(Clone, Copy)]
struct Craft {
    pos: Vec2,
    hdg: f32,
    bank: f32,
    alt: f32,
    vs: f32,
    ias: f32,
    leg: usize,
}

/// Lot od początku przebiegu (`x0` – mile na wschód od pierwszego punktu trasy) do chwili `t` według poleceń `cmd`.
fn fly(x0: f32, t: f32, cmd: impl Fn(f32) -> Cmd) -> Craft {
    let mut c = Craft { pos: ROUTE[0].0 + Vec2::new(x0, 0.0), hdg: 270.0, bank: 0.0, alt: 29000.0, vs: 0.0, ias: 280.0, leg: 0 };
    const DT: f32 = 0.05;
    let n = (t / DT).ceil() as i32;
    for i in 0..n {
        let dt = DT.min(t - i as f32 * DT);
        let q = cmd(i as f32 * DT);
        let v = tas(c.ias, c.alt);
        // zmiana odcinka z wyprzedzeniem zakrętu
        let radius = (v * 0.5144).powi(2) / (9.81 * BANK.to_radians().tan()) / 1852.0;
        while c.leg + 2 < ROUTE.len() {
            let (a, b, d) = (ROUTE[c.leg].0, ROUTE[c.leg + 1].0, ROUTE[c.leg + 2].0);
            let dir = (b - a).normalize();
            let lead = radius * (turn(course(b - a), course(d - b)).abs().to_radians() * 0.5).tan() + 0.6;
            if (b - c.pos).dot(dir) < lead {
                c.leg += 1;
            } else {
                break;
            }
        }
        let want = q.hdg.unwrap_or_else(|| {
            // na trasie: kurs odcinka z poprawką na odejście od linii
            let (a, b) = (ROUTE[c.leg].0, ROUTE[c.leg + 1].0);
            let dir = (b - a).normalize();
            let off = (c.pos - a).perp_dot(dir);
            // odejście w prawo od linii (dodatnie) – poprawka w lewo
            course(dir) - (off * 9.0).clamp(-45.0, 45.0)
        });
        let bank = (turn(c.hdg, want) * 1.6).clamp(-BANK, BANK);
        c.bank += (bank - c.bank).clamp(-14.0 * dt, 14.0 * dt);
        c.hdg = (c.hdg + (9.81 * c.bank.to_radians().tan() / (v * 0.5144)).to_degrees() * RATE * dt).rem_euclid(360.0);
        let vs = ((q.alt - c.alt) * 4.0).clamp(-1500.0, 1500.0);
        c.vs += (vs - c.vs).clamp(-900.0 * dt, 900.0 * dt);
        c.alt += c.vs / 60.0 * RATE * dt;
        c.ias += (q.spd - c.ias).clamp(-0.55 * RATE * dt, 0.55 * RATE * dt);
        let h = c.hdg.to_radians();
        c.pos += Vec2::new(h.sin(), h.cos()) * v / 3600.0 * RATE * dt;
    }
    c
}

/* ------------------------------------------------------------------ przebiegi */

/// Przejście 0–1 między chwilami `a` i `b`.
fn ramp(t: f32, a: f32, b: f32) -> f32 {
    sm((t - a) / (b - a))
}
fn lerp(a: f32, b: f32, u: f32) -> f32 {
    a + (b - a) * u
}
/// Krótkie pociągnięcie (dodatnie) albo wciśnięcie (ujemne) pokrętła w chwili `a`.
fn poke(t: f32, a: f32) -> f32 {
    ramp(t, a, a + 0.3) * (1.0 - ramp(t, a + 0.5, a + 0.9))
}

fn cruise(s: &mut State, c: &Craft) {
    s.pos = c.pos;
    s.hdg = c.hdg;
    s.bank = c.bank;
    s.alt = c.alt;
    s.vs = c.vs;
    s.ias = c.ias;
    s.leg = c.leg;
    s.pitch = 2.5 + c.vs / 1500.0 * 2.0 + c.bank.abs() / 25.0 * 0.4;
    s.nav = true;
    s.fma = Fma { thr: "SPEED", vert: "ALT CRZ", lat: "NAV", ..Default::default() };
    let n = 82.0 + c.vs / 1500.0 * 7.0;
    s.n1 = [n, n + 0.1];
    s.n2 = [n * 0.35 + 61.0, n * 0.35 + 61.2];
    s.egt = [n * 9.0 - 170.0, n * 9.0 - 164.0];
    s.ff = [(n - 82.0) * 45.0 + 1280.0, (n - 82.0) * 45.0 + 1290.0];
    s.range = 40.0;
    s.page = 7;
    s.knobs = Knobs::default();
}

/// Rozruch silnika: `u` sekund od włączenia ENG MASTER → N1, N2, EGT, przepływ paliwa, rozrusznik.
fn spool(u: f32) -> (f32, f32, f32, f32, Starter) {
    if u <= 0.0 {
        return (0.0, 0.0, 20.0, 0.0, Starter::default());
    }
    // rozrusznik kręci do ok. 25%, po zapłonie rdzeń przyspiesza do 58%
    let n2 = if u < 7.0 { 25.0 * (u / 7.0).powf(0.8) } else { lerp(25.0, 58.4, sm((u - 7.0) / 9.0)) };
    let fuel = n2 >= 22.0;
    let lit = 5.98;
    let egt = 20.0 + 500.0 * sm((u - lit) / 5.5) - 95.0 * sm((u - 11.5) / 5.0);
    let n1 = 19.8 * sm((u - 5.0) / 11.0);
    let ff = if fuel { lerp(150.0, 290.0, sm((u - lit) / 9.0)) } else { 0.0 };
    let spin = n2 < 50.0;
    (n1, n2, egt, ff, Starter { valve: spin, ign: n2 >= 16.0 && spin, grey: n2 < 57.0 })
}

pub fn state(md: CkMode, t: f32) -> State {
    let stg = stages(md);
    let stage = stage_at(stg, t).clamp(0, stg.len() as i32 - 1) as usize;
    let at = |i: usize| story::start(stg, i);
    // czas od początku etapu `i`
    let u = |i: usize| t - at(i);
    let mut s = State { stage, range: 40.0, ..Default::default() };
    match md {
        CkMode::Nd => {
            let c = fly(ND_X0, t, |_| Cmd { hdg: None, alt: 29000.0, spd: 280.0 });
            cruise(&mut s, &c);
            // zasięg: 40 → 80 → 160 → 20 (pokrętło przeskakuje chwilę przed obrazem)
            let steps = [(at(1) + 2.0, 80.0f32), (at(1) + 5.5, 160.0), (at(2) + 1.0, 80.0), (at(2) + 1.5, 40.0), (at(2) + 2.0, 20.0), (at(6) + 0.4, 40.0), (at(6) + 6.4, 80.0)];
            for (a, r) in steps {
                if t >= a {
                    s.knobs.range += (m::range_pos(r) - s.knobs.range) * ramp(t, a, a + 0.25);
                    if t >= a + 0.25 {
                        s.range = r;
                    }
                }
            }
            s.arpt = t >= at(4) + 1.2 && t < at(6);
            let modes = [(at(6) + 1.0, NdMode::Rose), (at(6) + 6.5, NdMode::Plan)];
            for (a, q) in modes {
                if t >= a {
                    s.knobs.mode += (m::mode_pos(q) - s.knobs.mode) * ramp(t, a, a + 0.25);
                    if t >= a + 0.25 {
                        s.nd = q;
                    }
                }
            }
            if stage == 5 {
                // mija nas z przeciwka 1000 stóp niżej
                let now = fly(ND_X0, at(5) + 5.0, |_| Cmd { hdg: None, alt: 29000.0, spd: 280.0 });
                let h = (now.hdg + 176.0).to_radians();
                let d = Vec2::new(h.sin(), h.cos());
                let side = Vec2::new(d.y, -d.x) * 3.0;
                s.traffic = Some((now.pos + side + d * (u(5) - 5.0) * 430.0 / 3600.0 * RATE, -10));
            }
            s.act = match stage {
                1 if u(1) > 0.8 && u(1) < 7.5 => Some((m::KNOB_RANGE, "zasięg mapy")),
                2 if u(2) < 3.0 => Some((m::KNOB_RANGE, "zasięg mapy")),
                4 if u(4) > 0.6 && u(4) < 3.0 => Some((m::BTN_ARPT, "ARPT – lotniska")),
                6 if u(6) < 2.4 || (u(6) > 5.6 && u(6) < 7.8) => Some((m::KNOB_MODE, if u(6) < 3.0 { "tryb ROSE" } else { "tryb PLAN" })),
                _ => None,
            };
        }
        CkMode::Start => {
            let on = [at(4) + 1.6, at(1) + 1.6];
            for k in 0..2 {
                let (n1, n2, egt, ff, w) = spool(t - on[k]);
                (s.n1[k], s.n2[k], s.egt[k], s.ff[k], s.start[k]) = (n1, n2, egt, ff, w);
                s.knobs.master[k] = ramp(t, on[k] - 0.2, on[k] + 0.1);
            }
            s.knobs.thr = Some([0.0; 2]);
            let sel = ramp(t, at(0) + 2.6, at(0) + 2.9) * (1.0 - ramp(t, at(5) + 1.6, at(5) + 1.9));
            s.knobs.eng_mode = sel;
            s.page = if sel > 0.5 { 5 } else { 0 };
            s.fcu = Fcu { spd: Some(100.0), spd_dot: false, hdg: None, hdg_dot: true, alt: 5000.0, vs: None, ap1: false, athr: false };
            s.hdg = 270.0;
            s.act = match stage {
                0 if u(0) > 1.4 && u(0) < 4.5 => Some((m::ENG_MODE, "IGN/START")),
                1 if u(1) < 3.0 => Some((m::ENG_MASTER[1], "ENG MASTER 2 – ON")),
                4 if u(4) < 3.0 => Some((m::ENG_MASTER[0], "ENG MASTER 1 – ON")),
                5 if u(5) > 0.4 && u(5) < 3.0 => Some((m::ENG_MODE, "NORM")),
                _ => None,
            };
        }
        CkMode::Fire => {
            let c = fly(ND_X0, t, |_| Cmd { hdg: None, alt: 29000.0, spd: 280.0 });
            cruise(&mut s, &c);
            s.leg = c.leg;
            let alarm = 1.2;
            let idle = at(1) + 2.5;
            let off = at(2) + 2.8;
            let push = at(3) + 3.6;
            let shot = at(4) + 5.2;
            let out = at(5) + 1.0;
            s.fire = t > alarm && t < out;
            s.master_warn = t > alarm && t < alarm + 4.6;
            let done = [idle, off, push, shot].iter().filter(|a| t > **a + 0.3).count() as u8;
            s.warn = if t < alarm { Warn::None } else if t < out + 1.5 { Warn::Fire(done) } else { Warn::Shut };
            s.page = if t < alarm { 7 } else if t < out + 1.5 { 5 } else { 6 };
            s.count = (t > push).then(|| (10.0 * (1.0 - (t - push) / (shot - 0.8 - push))).ceil().clamp(0.0, 10.0) as u8);
            s.squib = t > push;
            s.disch = t > shot + 0.4;
            // lewy silnik: bieg jałowy, potem wolno zwalnia; prawy bierze więcej mocy
            let (i, x) = (ramp(t, idle, idle + 3.0), ramp(t, off + 0.2, off + 7.0));
            s.n1[0] = lerp(lerp(s.n1[0], 31.0, i), 9.0, x);
            s.n2[0] = lerp(lerp(s.n2[0], 66.0, i), 6.0, x);
            s.egt[0] = lerp(lerp(s.egt[0] + 60.0 * ramp(t, alarm, alarm + 3.0), 470.0, i), 210.0, x);
            s.ff[0] = if t > off + 0.3 { 0.0 } else { lerp(s.ff[0], 380.0, i) };
            let up = ramp(t, idle + 0.8, idle + 4.0);
            s.n1[1] += 10.0 * up;
            s.n2[1] += 3.0 * up;
            s.egt[1] += 110.0 * up;
            s.ff[1] += 900.0 * up;
            s.fma.thr = if t > idle + 0.8 { "THR MCT" } else { "SPEED" };
            s.knobs.thr = Some([lerp(0.6, 0.0, ramp(t, idle - 0.6, idle)), lerp(0.6, 0.8, ramp(t, idle + 0.3, idle + 1.0))]);
            s.knobs.master[0] = 1.0 - ramp(t, off - 0.2, off + 0.1);
            // klapka nad przyciskiem FIRE podniesiona na czas wciskania
            s.knobs.guard = ramp(t, at(3) + 1.6, at(3) + 2.4);
            s.act = match stage {
                0 if t > alarm + 0.4 && t < alarm + 5.2 => Some((m::MASTER_WARN, "MASTER WARN")),
                1 if u(1) > 0.6 && u(1) < 4.6 => Some((m::thr_grip(0, s.knobs.thr.map_or(0.6, |q| q[0])), "dźwignia ciągu 1 – IDLE")),
                2 if u(2) > 0.8 && u(2) < 5.0 => Some((m::ENG_MASTER[0], "ENG MASTER 1 – OFF")),
                3 if u(3) > 0.8 && u(3) < 6.0 => Some((m::FIRE_PB, "ENG 1 FIRE")),
                4 if t > shot - 1.2 && t < shot + 2.5 => Some((m::AGENT_1, "AGENT 1")),
                _ => None,
            };
        }
        CkMode::Fcu => {
            let ap = 3.0;
            let (alt_a, alt_b, alt_pull) = (at(1) + 1.2, at(1) + 4.0, at(1) + 5.4);
            let (hdg_a, hdg_b, hdg_pull, hdg_push) = (at(3) + 1.2, at(3) + 4.0, at(3) + 5.0, at(4) + 1.6);
            let (spd_a, spd_b, spd_pull) = (at(5) + 1.2, at(5) + 3.4, at(5) + 4.4);
            let new_hdg = 310.0;
            let c = fly(22.0, t, |q| Cmd { hdg: (q >= hdg_pull && q < hdg_push).then_some(new_hdg), alt: if q >= alt_pull { 31000.0 } else { 29000.0 }, spd: if q >= spd_pull { 260.0 } else { 280.0 } });
            cruise(&mut s, &c);
            s.range = 80.0;
            s.knobs.range = m::range_pos(80.0);
            s.fcu.ap1 = t > ap;
            // pokrętła klikają co 100 stóp, 1° i 1 węzeł
            s.fcu.alt = (lerp(29000.0, 31000.0, ramp(t, alt_a, alt_b)) / 100.0).round() * 100.0;
            s.knobs.fcu[2] = ramp(t, alt_a, alt_b) * 5.0;
            s.knobs.pull[2] = poke(t, alt_pull - 0.4);
            let in_hdg = t >= hdg_pull && t < hdg_push;
            s.nav = !in_hdg;
            if t >= hdg_a && t < hdg_push {
                s.fcu.hdg = Some(lerp(270.0, new_hdg, ramp(t, hdg_a, hdg_b)).round());
                s.fcu.hdg_dot = t < hdg_pull;
            }
            s.knobs.fcu[1] = ramp(t, hdg_a, hdg_b) * 2.6;
            s.knobs.pull[1] = poke(t, hdg_pull - 0.4) - poke(t, hdg_push - 0.4);
            if t >= spd_a {
                s.fcu.spd = Some(lerp(280.0, 260.0, ramp(t, spd_a, spd_b)).round());
                s.fcu.spd_dot = t < spd_pull;
            }
            s.knobs.fcu[0] = -ramp(t, spd_a, spd_b) * 3.0;
            s.knobs.pull[0] = poke(t, spd_pull - 0.4);
            let left = 31000.0 - c.alt;
            if t >= alt_pull && left > 20.0 {
                s.fma.thr = if left > 600.0 { "THR CLB" } else { "SPEED" };
                s.fma.vert = if left > 600.0 { "OP CLB" } else { "ALT*" };
                s.fma.vert_arm = if left > 600.0 { "ALT" } else { "" };
            }
            if in_hdg {
                s.fma.lat = "HDG";
            }
            // zwalnianie: automat ciągu zdejmuje moc
            let slow = ((c.ias - 260.0) / 6.0).clamp(0.0, 1.0) * ramp(t, spd_pull, spd_pull + 0.8);
            for k in 0..2 {
                s.n1[k] -= 32.0 * slow + if t > spd_pull { 3.0 * ramp(t, spd_pull, spd_pull + 3.0) } else { 0.0 };
                s.n2[k] -= 12.0 * slow;
                s.egt[k] -= 150.0 * slow;
                s.ff[k] -= 800.0 * slow;
            }
            s.act = match stage {
                0 if t > ap - 1.6 && t < ap + 1.6 => Some((m::BTN_AP1, "AP1")),
                1 if t > alt_a - 0.6 && t < alt_pull + 1.2 => Some((m::KNOB_FCU[2], if t < alt_pull - 0.5 { "ALT – przekręć" } else { "ALT – pociągnij" })),
                3 if t > hdg_a - 0.6 && t < hdg_pull + 1.0 => Some((m::KNOB_FCU[1], if t < hdg_pull - 0.5 { "HDG – przekręć" } else { "HDG – pociągnij" })),
                4 if u(4) > 0.4 && t < hdg_push + 1.2 => Some((m::KNOB_FCU[1], "HDG – wciśnij")),
                5 if t > spd_a - 0.6 && t < spd_pull + 1.0 => Some((m::KNOB_FCU[0], if t < spd_pull - 0.5 { "SPD – przekręć" } else { "SPD – pociągnij" })),
                _ => None,
            };
        }
    }
    s
}

/* ------------------------------------------------------------------ ujęcia */

/// Ujęcie w chwili `t` (czas przebiegu): numer (zmiana numeru – przelot kamery), oko, cel w układzie samolotu.
pub fn shot(md: CkMode, t: f32) -> (i32, Vec3, Vec3) {
    let stg = stages(md);
    let i = stage_at(stg, t).clamp(0, stg.len() as i32 - 1) as usize;
    let u = t - story::start(stg, i);
    let v = |n: i32, e: [f32; 3], q: [f32; 3]| (n, Vec3::from_array(e), Vec3::from_array(q));
    // ujęcia wspólne: sam ND, panel EFIS z ND, ekrany ECAM, dźwignie i panel ENG, panel FIRE, FCU, FCU z ekranami kapitana
    let nd = v(1, [-15.86, 0.390, 0.352], [-16.231, 0.282, 0.352]);
    let efis = v(2, [-15.62, 0.56, 0.27], [-16.2, 0.385, 0.265]);
    let ecam = v(3, [-15.68, 0.33, -0.013], [-16.2, 0.180, -0.013]);
    let eng = v(4, [-15.42, 0.30, 0.03], [-15.68, -0.07, 0.0]);
    let fcu = v(6, [-15.76, 0.605, 0.01], [-16.05, 0.538, 0.0]);
    let both = v(7, [-15.42, 0.60, 0.27], [-16.2, 0.385, 0.25]);
    match (md, i) {
        (CkMode::Nd, 1) => efis,
        (CkMode::Nd, 2) if u < 3.4 => efis,
        (CkMode::Nd, 4) if u < 3.0 => efis,
        (CkMode::Nd, 6) => efis,
        (CkMode::Nd, _) => nd,
        (CkMode::Start, 0) if u < 4.4 => eng,
        (CkMode::Start, 1 | 4) if u < 3.0 => eng,
        (CkMode::Start, 5) if u < 2.8 => eng,
        (CkMode::Start, _) => ecam,
        (CkMode::Fire, 0) => v(8, [-15.38, 0.56, 0.06], [-16.2, 0.34, 0.14]),
        (CkMode::Fire, 1) if u < 4.4 => v(9, [-15.30, 0.62, 0.20], [-15.88, 0.02, 0.0]),
        (CkMode::Fire, 2) if u < 5.0 => eng,
        (CkMode::Fire, 3 | 4) => v(5, [-15.10, 0.80, 0.08], [-15.36, 1.14, 0.08]),
        (CkMode::Fire, _) => ecam,
        (CkMode::Fcu, 0 | 1) => fcu,
        (CkMode::Fcu, 3) if u < 6.0 => fcu,
        (CkMode::Fcu, 4) if u < 3.0 => fcu,
        (CkMode::Fcu, 5) if u < 5.2 => fcu,
        (CkMode::Fcu, _) => both,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nd_ranges_modes_and_turn() {
        let a = |i| story::start(ND, i);
        assert_eq!(state(CkMode::Nd, 1.0).range, 40.0);
        assert_eq!(state(CkMode::Nd, a(2) - 0.5).range, 160.0);
        assert_eq!(state(CkMode::Nd, a(3)).range, 20.0);
        // zakręt nad LOMRA wypada w etapie o zakręcie i kończy się na nowym odcinku
        let (s0, s1) = (state(CkMode::Nd, a(3) + 1.0), state(CkMode::Nd, a(4) - 0.2));
        assert_eq!((s0.leg, s1.leg), (0, 1), "{:?} {:?}", s0.pos, s1.pos);
        assert!(turn(s0.hdg, 270.0).abs() < 1.0);
        let new = course(ROUTE[2].0 - ROUTE[1].0);
        assert!(turn(s1.hdg, new).abs() < 6.0, "{} {new}", s1.hdg);
        assert!(state(CkMode::Nd, a(4) + 2.0).arpt);
        assert_eq!(state(CkMode::Nd, a(6) + 3.0).nd, NdMode::Rose);
        assert_eq!(state(CkMode::Nd, a(6) + 9.0).nd, NdMode::Plan);
        // obcy samolot mija nas w odległości ok. 3 mil, zawsze widoczny w zasięgu 20
        let d = (0..90).map(|k| { let s = state(CkMode::Nd, a(5) + k as f32 * 0.1); (s.traffic.unwrap().0 - s.pos).length() }).fold(f32::MAX, f32::min);
        assert!((1.5..5.0).contains(&d), "{d}");
    }

    #[test]
    fn engines_start_one_after_another() {
        let a = |i| story::start(START, i);
        let s = state(CkMode::Start, a(2) + 0.5);
        assert!(s.start[1].valve && s.start[1].ign && s.n2[0] == 0.0 && s.page == 5, "{:?}", s.start);
        // paliwo dopiero po 22%, a temperatura rośnie po paliwie
        for k in 0..200 {
            let (_, n2, egt, ff, _) = spool(k as f32 * 0.1);
            assert!(ff == 0.0 || n2 >= 22.0);
            assert!(egt < 30.0 || ff > 0.0, "{n2} {egt}");
        }
        let s = state(CkMode::Start, a(4));
        assert!(s.n2[1] > 57.0 && !s.start[1].valve && s.n2[0] == 0.0);
        let s = state(CkMode::Start, total(START));
        assert!(s.n1.iter().all(|n| (n - 19.8).abs() < 0.3) && s.page == 0, "{:?}", s.n1);
    }

    #[test]
    fn fire_drill_in_order() {
        let a = |i| story::start(FIRE, i);
        assert_eq!(state(CkMode::Fire, 0.5).warn, Warn::None);
        for i in 1..5 {
            assert_eq!(state(CkMode::Fire, a(i)).warn, Warn::Fire(i as u8 - 1));
        }
        let s = state(CkMode::Fire, a(4) + 1.0);
        assert!(s.squib && !s.disch && s.count.is_some_and(|c| c > 0 && c < 10));
        let s = state(CkMode::Fire, total(FIRE));
        assert!(!s.fire && s.warn == Warn::Shut && s.page == 6 && s.n1[0] < 12.0 && s.n1[1] > 90.0);
    }

    #[test]
    fn fcu_climb_turn_and_back() {
        let a = |i| story::start(FCU, i);
        assert!(!state(CkMode::Fcu, 1.0).fcu.ap1 && state(CkMode::Fcu, 5.0).fcu.ap1);
        // samo przekręcenie nie rusza samolotu
        let s = state(CkMode::Fcu, a(1) + 4.8);
        assert!(s.fcu.alt == 31000.0 && (s.alt - 29000.0).abs() < 1.0);
        assert_eq!(state(CkMode::Fcu, a(2) + 3.0).fma.vert, "OP CLB");
        let s = state(CkMode::Fcu, a(3));
        assert!((s.alt - 31000.0).abs() < 25.0 && s.fma.vert == "ALT CRZ", "{} {}", s.alt, s.fma.vert);
        let s = state(CkMode::Fcu, a(4));
        assert!(turn(s.hdg, 310.0).abs() < 2.0 && !s.nav && s.fcu.hdg == Some(310.0), "{}", s.hdg);
        // po wciśnięciu HDG wraca na odcinek trasy
        let s = state(CkMode::Fcu, a(5) + 10.0);
        let (p, q) = (ROUTE[s.leg].0, ROUTE[s.leg + 1].0);
        let off = (s.pos - p).perp_dot((q - p).normalize()).abs();
        assert!(s.nav && s.fcu.hdg.is_none() && off < 1.5, "{off} {:?}", s.pos);
        assert!((state(CkMode::Fcu, total(FCU)).ias - 260.0).abs() < 1.0);
    }
}
