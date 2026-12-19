//! Kadłub A320 od środka (jak w dawnej wersji): przebiegi etapami – droga powietrza klimatyzacji i ciśnienie
//! w kabinie w skróconym locie oraz nagła dekompresja z maskami tlenowymi i zniżaniem awaryjnym. Liczby A320:
//! przelot na FL370, kabina najwyżej ok. 8000 ft (na pułapie FL398), różnica ciśnień do 8,06 psi, zawory
//! bezpieczeństwa przy 8,6 psi, maski wypadają przy kabinie na 14 000 ft, zniżanie awaryjne do FL100.

use glam::Vec3;

use crate::model::a320::pt;
use crate::model::a320_air as air;
use crate::story::{sm, st, stage_at, total, Stage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FusMode {
    Press,
    Decomp,
}

const PRESS: &[Stage] = &[
    st("Upust z silnika", [255, 90, 31], 7.0, "Powietrze do kabiny pochodzi ze sprężarki silnika. Kanały w obudowie zbierają je z jednego z dwóch miejsc: zwykle ze środka sprężarki wysokiego ciśnienia (5. stopień), a gdy silnik pracuje słabo i ciśnienie jest tam za niskie – z jej końca (9. stopień). Takie powietrze ma 200–400 °C. W pylonie przechodzi przez chłodnicę owiewaną zimnym powietrzem z wentylatora i wychodzi z niej mające ok. 200 °C. Dalej rura biegnie wzdłuż przedniej krawędzi skrzydła do kadłuba."),
    st("Pakiety klimatyzacji", [226, 232, 240], 7.0, "Pod kadłubem, w owiewce pod środkową częścią skrzydła, stoją dwa pakiety klimatyzacji – tu widać prawy. Zawór na wejściu dawkuje, ile powietrza wpływa. Gorące powietrze oddaje najpierw ciepło w wymienniku – bloku z cienkimi kanałami, przez które z drugiej strony płynie lodowate powietrze zassane wlotem w spodzie owiewki. Potem trafia do maszyny chłodzącej: sprężarka jeszcze je ściska, a w turbinie gwałtownie się rozpręża i mocno ochładza – jak spray, który robi się zimny, gdy się go używa. Turbina kręci przy tym sprężarką i wentylatorem. Na końcu skraplacz i oddzielacz wyłapują krople wody."),
    st("Mieszalnik i recyrkulacja", [167, 139, 250], 7.0, "Przed środkową częścią skrzydła, pod podłogą, stoi mieszalnik – walec, tu przecięty na pół. Zimne, świeże powietrze z pakietów miesza się w nim z powietrzem z kabiny – mniej więcej 60 na 40. To powietrze zasysają spod podłogi dwa wentylatory recyrkulacji, a wcześniej przechodzi ono przez filtry HEPA – takie jak w szpitalach, zatrzymujące m.in. bakterie i wirusy. Dzięki temu pakiety mogą brać z silników mniej powietrza, a samolot spala mniej paliwa."),
    st("Nawiew i temperatura w strefach", [34, 211, 238], 14.0, "Z mieszalnika powietrze płynie rurami w ścianach kadłuba w górę, do kanałów nad sufitem. A320 ma trzy strefy: kokpit, przód i tył kabiny. Piloci obracają pokrętła COCKPIT, FWD CABIN i AFT CABIN na panelu AIR nad głowami. Tu kokpit dostaje cieplej, a kabina chłodniej – strona COND na ekranie pokazuje, jak strefy dochodzą do nowych nastaw. Pakiety dają powietrze dla najchłodniejszej strefy, a do pozostałych zawory trim – pomarańczowe, przy mieszalniku – dodają odrobinę gorącego powietrza prosto z silnika."),
    st("Kabina", [224, 242, 254], 7.0, "Szczeliny przy suficie wdmuchują powietrze, które opada wzdłuż ścian, płynie obok pasażerów i uchodzi kratkami przy podłodze. Powietrze płynie w poprzek kabiny, a nie wzdłuż niej, więc mniej przenosi się między rzędami. Całe powietrze w kabinie wymienia się co ok. 3 minuty. Jest przy tym bardzo suche – na tej wysokości powietrze prawie nie ma pary wodnej – dlatego w locie warto pić wodę."),
    st("Zawór wylotowy i ciśnienie", [148, 163, 184], 7.0, "Spod podłogi część powietrza wraca do mieszalnika, a reszta płynie do zaworu wylotowego – prostokątnego otworu z dwiema klapkami w prawej burcie, za drzwiami tylnej ładowni. Automat przymyka go albo otwiera. Do kabiny przez cały czas wpływa mniej więcej tyle samo powietrza, więc im bardziej zawór jest przymknięty, tym wyższe ciśnienie w środku. W przelocie na wysokości ok. 11 km w kabinie jest ciśnienie jak na ok. 2300 m."),
    st("Zniżanie i uszy", [56, 189, 248], 7.0, "Samolot schodzi z 11 km, ale kabina musi zejść tylko z ok. 2300 m do wysokości lotniska. Komputer zna ją z planu lotu, a automat powoli otwiera zawór wylotowy tak, by ciśnienie w kabinie rosło łagodnie – o ok. 100 m na minutę. Mimo to w uszach może zatykać: powietrze w uchu środkowym musi się wyrównać przez wąski kanał prowadzący do gardła. Pomaga przełykanie, ziewanie albo żucie gumy, a małym dzieciom – picie."),
    st("Lądowanie i zawory bezpieczeństwa", [34, 197, 94], 7.0, "Po wylądowaniu automat otwiera zawór wylotowy na oścież – kabina nie może być pod ciśnieniem, gdy otwiera się drzwi. Na wypadek awarii automatu w tylnej grodzi są dwa zawory bezpieczeństwa. Otwierają się same, bez prądu i komputera: gdy różnica ciśnień przekroczy 8,6 psi – nieco więcej niż w przelocie – albo gdy na zewnątrz zrobi się wyższe niż w środku, np. przy bardzo szybkim zniżaniu. Dzięki temu kadłub nigdy nie jest obciążony bardziej, niż go zbudowano."),
];

const DECOMP: &[Stage] = &[
    st("Przelot na 11,3 km", [34, 197, 94], 5.0, "Samolot leci wysoko, a w kabinie ciśnienie jest jak na wysokości ok. 2300 m. Wszystko jest normalnie."),
    st("Dekompresja", [239, 68, 68], 7.0, "Kabina nagle traci szczelność. Powietrze ucieka w ułamku sekundy, gwałtownie się ochładza, a para wodna zamienia się w mgłę. Robi się zimno, w uszach trzaska."),
    st("Maski tlenowe", [250, 204, 21], 7.0, "Gdy ciśnienie w kabinie spada do takiego, jak na ok. 4,3 km (14 000 stóp), klapki paneli nad fotelami same się otwierają i wypadają maski – po cztery na trzy fotele. Pociągnięcie maski uruchamia generator tlenu na ok. 13 minut. Najpierw maska dla siebie, potem dla dziecka."),
    st("Zniżanie awaryjne", [245, 158, 11], 32.0, "Piloci zakładają maski i od razu sprowadzają samolot na ok. 3 km, gdzie da się normalnie oddychać: na panelu autopilota ustawiają 10 000 stóp i kurs w bok od drogi lotniczej, silniki schodzą na bieg jałowy, wysuwają się hamulce aerodynamiczne, a prędkość rośnie do największej dopuszczalnej. Samolot opada ok. 2 km na minutę. Najpierw widać początek zniżania w prawdziwym tempie, potem przebieg przeskakuje o ok. 4 minuty – do chwili, gdy samolot wyrównuje lot."),
    st("Bezpieczna wysokość", [56, 189, 248], 8.0, "Samolot leci na ok. 3 km. Można oddychać bez masek, a załoga kieruje się na najbliższe lotnisko."),
];

pub fn stages(m: FusMode) -> &'static [Stage] {
    match m {
        FusMode::Press => PRESS,
        FusMode::Decomp => DECOMP,
    }
}

/// Chwila na dolot kamery przed pierwszym etapem; przebieg gra raz, potem „Jeszcze raz” w pasku.
pub const LEAD: f32 = 0.6;

/// Czas przebiegu dla czasu laboratorium `t`.
pub fn clock(m: FusMode, t: f32) -> f32 {
    (t - LEAD).clamp(0.0, total(stages(m)) + 0.5)
}
pub fn done(m: FusMode, t: f32) -> bool {
    t - LEAD > total(stages(m))
}

/// Bieżący etap.
pub fn stage_now(m: FusMode, t: f32) -> i32 {
    let s = stages(m);
    stage_at(s, clock(m, t)).clamp(0, s.len() as i32 - 1)
}

/// Lustro na prawą burtę (instalacja w `a320_air` – po lewej, pokazujemy prawą).
pub fn right(v: Vec3) -> Vec3 {
    Vec3::new(v.x, v.y, -v.z)
}
pub fn right_path(p: Vec<Vec3>) -> Vec<Vec3> {
    p.into_iter().map(right).collect()
}

/// Ujęcie etapu: oko, cel, z wnętrza kabiny (dekompresja – z przejścia, bez przekroju).
pub fn view(m: FusMode, i: usize) -> (Vec3, Vec3, bool) {
    let v = |e: Vec3, t: Vec3, inside: bool| (e, t, inside);
    match m {
        FusMode::Decomp => {
            // na stojąco w przejściu przed wyjściami nad skrzydłem, twarzą do tyłu: fotele i panele nad nimi
            v(pt(11.4, 5.15, 0.05), pt(15.6, 4.55, -0.95), true)
        }
        FusMode::Press => {
            let e = right(crate::model::a320::engine_inlet());
            let mx = air::mixer();
            let (o, n) = air::outflow();
            let (sv, _) = air::safety_valves()[0];
            match i {
                0 => v(e + Vec3::new(-2.8, 2.4, -6.0), e + Vec3::new(2.4, 0.6, 1.2), false),
                1 => v(right(air::acm()) + Vec3::new(1.3, -0.12, 3.3), right(air::acm()) + Vec3::new(-0.3, 0.02, 0.1), false),
                2 => v(mx + Vec3::new(1.1, 0.55, 2.4), mx + Vec3::new(-0.15, -0.05, -0.35), false),
                3 => v(pt(15.0, 8.5, 21.0), pt(14.0, 4.2, -0.5), false),
                4 => v(pt(19.0, 5.6, 4.8), pt(17.6, 4.6, -0.9), false),
                5 => v(o + n * 3.6 + Vec3::new(2.4, -1.0, 0.0), o, false),
                6 => v(pt(26.0, 12.0, -30.0), pt(19.0, 3.5, 0.0), false),
                _ => v(sv + Vec3::new(2.0, 0.6, 2.2), sv + Vec3::new(-0.3, -0.1, -0.1), false),
            }
        }
    }
}

/* ------------------------------------------------------------------ atmosfera i lot */

/// Wysokość przelotu, wysokość kabiny w przelocie (ft) i wysokość lotniska. A320: kabina najwyżej 8000 ft
/// na pułapie FL398; przy programie liniowym na FL370 wypada ok. 7440 ft – różnica ciśnień ok. 7,9 psi.
pub const CRZ: f32 = 37000.0;
pub const CAB_CRZ: f32 = 8000.0 * CRZ / 39800.0;
pub const FIELD: f32 = 300.0;
/// Wysokość, na którą zniża się po dekompresji (FL100).
pub const SAFE: f32 = 10000.0;
/// Największa prędkość przyrządowa i Mach A320 (VMO / MMO), Mach przelotowy.
const VMO: f32 = 350.0;
const MMO: f32 = 0.82;
const M_CRZ: f32 = 0.78;
/// Największa dopuszczalna różnica ciśnień i otwarcie zaworów bezpieczeństwa (psi).
pub const DP_MAX: f32 = 8.06;
pub const DP_SAFETY: f32 = 8.6;

fn p_isa(h: f32) -> f32 {
    14.696 * (1.0 - 6.8756e-6 * h).max(0.0).powf(5.2559)
}

/// Prędkość przyrządowa (kt) przy liczbie Macha `m` na wysokości `h` (ft).
pub fn cas_of_mach(m: f32, h: f32) -> f32 {
    let p = p_isa(h) / 14.696;
    let qc = p * ((1.0 + 0.2 * m * m).powf(3.5) - 1.0);
    661.47 * (5.0 * ((qc + 1.0).powf(1.0 / 3.5) - 1.0)).max(0.0).sqrt()
}
/// Liczba Macha przy prędkości przyrządowej `v` (kt) na wysokości `h` (ft).
pub fn mach_of_cas(v: f32, h: f32) -> f32 {
    let qc = (1.0 + 0.2 * (v / 661.47).powi(2)).powf(3.5) - 1.0;
    let p = p_isa(h) / 14.696;
    (5.0 * ((qc / p + 1.0).powf(1.0 / 3.5) - 1.0)).max(0.0).sqrt()
}
fn mach_shown(v: f32, h: f32) -> Option<f32> {
    let m = mach_of_cas(v, h);
    (m >= 0.5).then_some(m)
}

/// Wysokość kabiny przy wysokości lotu `h` (ft).
fn cab_of(h: f32) -> f32 {
    FIELD + (CAB_CRZ - FIELD) * ((h - FIELD) / (CRZ - FIELD)).clamp(0.0, 1.0)
}
/// Różnica ciśnień kabina – zewnątrz (psi) przy zwykłym programie kabiny.
pub fn cabin_dp(h: f32) -> f32 {
    (p_isa(cab_of(h)) - p_isa(h)).max(0.0)
}

/* ------------------------------------------------------------------ ciśnienie i klimatyzacja */

#[derive(Clone, Copy, Debug, Default)]
pub struct Press {
    pub alt: f32,
    pub cab: f32,
    pub dp: f32,
    pub cab_vs: f32,
    pub valve: f32,
    pub ias: f32,
    pub mach: Option<f32>,
    pub vs: f32,
    pub pitch: f32,
    pub ground: bool,
}

pub fn press_total() -> f32 {
    total(PRESS)
}

/// Lot pokazowy: wznoszenie przez pierwsze 3/8, przelot, zniżanie przez ostatnie 3/8, przyziemienie na końcu.
pub fn press(t: f32) -> Press {
    let total = press_total();
    let (c0, c1, td) = (total * 0.375, total * 0.625, total * 0.94);
    let t = t.clamp(0.0, total);
    let alt = if t < c0 {
        FIELD + (CRZ - FIELD) * sm(t / c0)
    } else if t < c1 {
        CRZ
    } else {
        FIELD + (CRZ - FIELD) * (1.0 - sm((t - c1) / (td - c1)))
    };
    let k = (alt - FIELD) / (CRZ - FIELD);
    let ratio = (CAB_CRZ - FIELD) / (CRZ - FIELD);
    let ground = t >= td;
    let agl = alt - FIELD;
    let cruise = cas_of_mach(M_CRZ, CRZ);
    let sched = |h: f32| if h < 10000.0 { 250.0 } else { 300f32.min(cas_of_mach(M_CRZ, h)) };
    let (ias, vs, pitch) = if t < c0 {
        let ias = if agl < 1500.0 { 150.0 + 100.0 * (agl / 1500.0) } else { sched(alt) };
        let vs = (3000.0 - 2000.0 * k) * ((CRZ - alt) / 1500.0).clamp(0.0, 1.0);
        (ias, vs, 14.0 - 11.0 * k.sqrt())
    } else if t < c1 {
        (cruise, 0.0, 2.5)
    } else if !ground {
        if agl > 3000.0 {
            let vs = if alt > 10000.0 { -2300.0 } else { -1500.0 };
            (sched(alt), vs * ((CRZ - alt) / 1500.0).clamp(0.3, 1.0), -1.0)
        } else {
            (135.0 + 115.0 * ((agl - 1000.0) / 2000.0).clamp(0.0, 1.0), -700.0 * (agl / 60.0).clamp(0.2, 1.0), 2.5)
        }
    } else {
        ((135.0 * (1.0 - (t - td) / 2.5)).max(0.0), 0.0, 0.0)
    };
    let cab_vs = if ground { 0.0 } else { (vs * ratio / 10.0).round() * 10.0 };
    // na ziemi zawór otwarty na oścież, w locie przymknięty (najbardziej w przelocie); sterownik ciągle nim
    // lekko porusza
    let a = 0.14 + 0.04 * (t * 0.9).sin() + 0.45 * (1.0 - k).powi(2);
    let gnd = (1.0 - sm(t / 1.2)).max(sm((t - td) / 1.5));
    let valve = a + (1.0 - a) * gnd;
    Press { alt, cab: cab_of(alt), dp: cabin_dp(alt), cab_vs, valve, ias, mach: mach_shown(ias, alt), vs, pitch, ground }
}

/// Temperatura (°C) nastawiona pokrętłem w położeniu `k` (−1 COLD – 1 HOT): 18–30 °C.
pub fn temp_of_knob(k: f32) -> f32 {
    24.0 + 6.0 * k.clamp(-1.0, 1.0)
}
fn knob_of_temp(c: f32) -> f32 {
    (c - 24.0) / 6.0
}

/// Temperatury trzech stref (kokpit, przód kabiny, tył kabiny): nastawy pokręteł, temperatura w strefie,
/// powietrze wdmuchiwane (po dodaniu gorącego powietrza trim), otwarcie zaworów trim, za mieszalnikiem.
#[derive(Clone, Copy, Debug)]
pub struct Temps {
    pub knob: [f32; 3],
    pub sel: [f32; 3],
    pub actual: [f32; 3],
    pub duct: [f32; 3],
    pub trim: [f32; 3],
    pub mixer: f32,
    pub since: f32,
}

/// Na początku etapu o strefach pilot podnosi temperaturę w kokpicie z 22 do 25 °C i obniża w kabinie
/// z 23,5 do 21 °C. Strefy dochodzą do nastaw w kilka sekund (naprawdę w kilka minut).
pub fn temps(t: f32) -> Temps {
    let set = crate::story::start(PRESS, 3) + 0.4;
    let since = t - set;
    let changed = since >= 0.0;
    let (ck0, ck1, cb0, cb1) = (22.0f32, 25.0f32, 23.5f32, 21.0f32);
    let sel = if changed { [ck1, cb1, cb1] } else { [ck0, cb0, cb0] };
    // strefy różnią się trochę (słońce, liczba osób) – automat wyrównuje je do nastawy
    let off = [0.0f32, -0.3, 0.4];
    let k = if changed { 1.0 - (-since / 2.5).exp() } else { 0.0 };
    let from = [ck0, cb0 + off[1], cb0 + off[2]];
    let actual: [f32; 3] = std::array::from_fn(|i| from[i] + (sel[i] - from[i]) * k);
    let need: [f32; 3] = std::array::from_fn(|i| sel[i] - 6.0 + 4.0 * (sel[i] - actual[i]));
    let mixer = need.iter().cloned().fold(f32::MAX, f32::min).clamp(6.0, 16.0);
    let duct: [f32; 3] = std::array::from_fn(|i| need[i].clamp(mixer, 45.0));
    let trim: [f32; 3] = std::array::from_fn(|i| ((duct[i] - mixer) / 25.0).clamp(0.0, 1.0));
    Temps { knob: sel.map(knob_of_temp), sel, actual, duct, trim, mixer, since }
}

/* ------------------------------------------------------------------ dekompresja */

#[derive(Clone, Copy, Debug, Default)]
pub struct Decomp {
    pub alt: f32,
    pub cab: f32,
    pub dp: f32,
    pub fog: f32,
    pub masks: f32,
    pub cab_vs: f32,
    pub ias: f32,
    pub mach: Option<f32>,
    pub vs: f32,
    pub pitch: f32,
    pub bank: f32,
    pub alt_sel: f32,
    pub spoilers: f32,
    pub idle: bool,
    /// Napis „ok. 4 minuty później” w chwili przeskoku (0–1).
    pub cut: f32,
}

/// Początek zniżania awaryjnego i chwila przeskoku w czasie (s od początku przebiegu).
pub const DES0: f32 = 19.0;
pub const CUT: f32 = 33.0;
/// Ile minut pomija przeskok (od ok. 36 000 ft do ok. 11 100 ft przy ok. 6000 ft/min).
pub const CUT_MIN: f32 = 4.1;

pub fn decomp(t: f32) -> Decomp {
    let (rup, tau) = (5.0f32, 0.8f32);
    let vmax = 6000.0f32;
    let tr = 10.0;
    let ramp_int = |x: f32| if x <= 1.0 { x * x * x - 0.5 * x * x * x * x } else { 0.5 + (x - 1.0) };
    let cruise_ias = cas_of_mach(M_CRZ, CRZ);
    let fast = |h: f32| (VMO - 10.0).min(cas_of_mach(MMO - 0.02, h));
    let (lead, tc) = (700.0f32, 6.2f32);
    let (alt, vs, ias, pitch, bank, spoilers);
    if t < DES0 {
        alt = CRZ;
        vs = 0.0;
        ias = cruise_ias;
        pitch = 2.5;
        bank = 0.0;
        spoilers = 0.0;
    } else if t < CUT {
        let u = t - DES0;
        let x = u / tr;
        alt = CRZ - vmax / 60.0 * tr * ramp_int(x);
        vs = -vmax * sm(x);
        ias = cruise_ias + (fast(alt) - cruise_ias) * sm(u / 14.0);
        pitch = 2.5 - 7.5 * sm(x);
        bank = -25.0 * sm((u - 1.0) / 3.0);
        spoilers = sm((u - 1.0) / 1.5);
    } else {
        let u = t - CUT;
        let pre = 4.0;
        if u < pre {
            alt = SAFE + lead + vmax / 60.0 * (pre - u);
            vs = -vmax;
        } else {
            let e = (-(u - pre) / tc).exp();
            alt = SAFE + lead * e;
            vs = -lead / tc * 60.0 * e;
        }
        ias = fast(SAFE);
        pitch = 3.0 + vs / vmax * 8.0;
        bank = 0.0;
        spoilers = 1.0 - sm((u - pre - 1.0) / 3.0);
    }
    let u = t - rup;
    let cab = if u < 0.0 { CAB_CRZ } else { CAB_CRZ + (alt - CAB_CRZ) * (1.0 - (-u / tau).exp()) };
    let dp = (p_isa(cab) - p_isa(alt)).max(0.0);
    let fog = if u < 0.0 { 0.0 } else { sm(u / 0.3) * (1.0 - sm((u - 3.0) / 4.0)) };
    let d_mask = rup + tau * (1.0 / (1.0 - (14000.0 - CAB_CRZ) / (CRZ - CAB_CRZ))).ln() + 0.3;
    let masks = if t < d_mask { 0.0 } else { ((t - d_mask) / 1.4).clamp(0.0, 1.0) };
    let cab_vs = if u < 0.0 { 0.0 } else if u < 4.0 * tau { (CRZ - CAB_CRZ) / tau * (-u / tau).exp() * 60.0 } else { vs };
    let alt_sel = if t < DES0 - 1.5 { CRZ } else { SAFE };
    let cut = if t >= CUT { 1.0 - sm((t - CUT - 2.5) / 1.0) } else { 0.0 };
    Decomp {
        alt,
        cab,
        dp,
        fog,
        masks,
        cab_vs: cab_vs.clamp(-9999.0, 9999.0),
        ias,
        mach: mach_shown(ias, alt),
        vs,
        pitch,
        bank,
        alt_sel,
        spoilers,
        idle: t > DES0 && t < CUT + 18.0,
        cut,
    }
}

/// Czas użytecznej świadomości bez tlenu (s) na wysokości kabiny (ft).
pub fn tuc(cab: f32) -> Option<f32> {
    let tab = [(15000.0f32, 1800.0f32), (18000.0, 1500.0), (22000.0, 420.0), (25000.0, 240.0), (28000.0, 150.0), (30000.0, 90.0), (35000.0, 45.0), (40000.0, 18.0), (43000.0, 12.0)];
    if cab < tab[0].0 {
        return None;
    }
    for i in 1..tab.len() {
        if cab <= tab[i].0 {
            let (a, ta) = tab[i - 1];
            let (b, tb) = tab[i];
            return Some(ta + (tb - ta) * (cab - a) / (b - a));
        }
    }
    Some(12.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cabin_pressure_within_limits() {
        // w przelocie różnica ciśnień poniżej dopuszczalnej, kabina poniżej 8000 ft
        let p = press(press_total() * 0.5);
        assert!(p.dp > 7.5 && p.dp < DP_MAX, "{}", p.dp);
        assert!(p.cab < 8000.0);
        // na ziemi zawór otwarty
        assert!(press(press_total()).valve > 0.95);
    }

    #[test]
    fn decompression_drops_masks() {
        let d = decomp(10.0);
        assert!(d.masks > 0.9 && d.cab > 14000.0);
        assert!(decomp(2.0).masks == 0.0);
        // po przeskoku samolot dochodzi do FL100
        assert!((decomp(CUT + 25.0).alt - SAFE).abs() < 100.0);
    }
}
