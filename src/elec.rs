//! Elektryka A350: źródła prądu (generatory silników, APU, zasilanie z płyty, akumulatory, RAT), szyny
//! AC, DC i awaryjne ESS oraz przebiegi zakładek modułu „Elektryka” rozpisane na etapy w czasie.

use glam::Vec3;

use crate::model::a350;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EMode {
    Home,
    Gpu,
    Apu,
    Eng,
    Dist,
    Rat,
}

/// Etap przebiegu: tytuł, kolor, czas trwania (s), opis.
pub struct Stage {
    pub title: &'static str,
    pub color: [u8; 3],
    pub dur: f32,
    pub text: &'static str,
}

const fn st(title: &'static str, color: [u8; 3], dur: f32, text: &'static str) -> Stage {
    Stage { title, color, dur, text }
}

pub fn stages(m: EMode) -> &'static [Stage] {
    match m {
        EMode::Home => &[],
        EMode::Gpu => {
            const S: &[Stage] = &[
            st("Samolot bez zasilania", [100, 116, 139], 4.0, "Rano samolot stoi zimny i ciemny: nigdzie nie ma prądu, ekrany są zgaszone. Pierwsze, co robi mechanik, to włączenie akumulatorów."),
            st("Akumulatory", [56, 189, 248], 5.0, "Cztery akumulatory pod kokpitem zasilają tylko najważniejsze urządzenia (przez szyny awaryjne ESS): oświetlenie awaryjne, część ekranów, radio. Starczą najwyżej na kilkadziesiąt minut, więc trzeba szybko podłączyć prawdziwe źródło prądu."),
            st("Podłączenie GPU", [250, 204, 21], 5.0, "Pod nos podjeżdża wózek z agregatem prądotwórczym (GPU). Mechanik wkłada grubą wtyczkę do gniazda w spodzie kadłuba. A350 ma podwójne gniazdo, bo potrzebuje dużo prądu – tyle, co kilkadziesiąt domów."),
            st("Zasilanie z płyty", [34, 197, 94], 5.0, "Pilot wciska w kokpicie przycisk zasilania zewnętrznego (EXT PWR). Prąd z wózka trafia na główne szyny prądu przemiennego AC 1 i AC 2. Przez prostowniki zasilone zostają też szyny prądu stałego DC, a akumulatory zaczynają się ładować."),
            st("Odbiorniki na ziemi", [167, 139, 250], 6.0, "Teraz działa wszystko: światła i wentylacja w kabinie, ekrany i komputery w kokpicie, kuchnie, pompy paliwa przy tankowaniu. Głośne i drogie w użyciu APU może zostać wyłączone."),
            ];
            S
        }
        EMode::Apu => {
            const S: &[Stage] = &[
            st("Rozruch APU", [245, 158, 11], 5.0, "Zanim samolot odjedzie od rękawu, piloci uruchamiają APU – mały silnik turbinowy w ogonie. Jego rozrusznik zasila osobny akumulator."),
            st("Generator APU", [34, 197, 94], 5.0, "APU napędza swoje generatory. Gdy rozpędzi się do pełnych obrotów, jego prąd przejmuje główne szyny – bez nawet chwilowej przerwy."),
            st("GPU odłączone", [148, 163, 184], 5.0, "Mechanik wyjmuje wtyczkę i odjeżdża wózkiem. Samolot nie potrzebuje już niczego z lotniska: APU daje prąd i sprężone powietrze do klimatyzacji i uruchamiania silników."),
            ];
            S
        }
        EMode::Eng => {
            const S: &[Stage] = &[
            st("Rozruch silników", [245, 158, 11], 6.0, "Silniki rozkręca sprężone powietrze z APU. Prąd nadal daje APU."),
            st("Generatory silników", [34, 197, 94], 6.0, "Każdy silnik napędza przez skrzynkę kół zębatych dwa generatory. Gdy silniki pracują równo, generatory włączają się do sieci: dwa z lewego silnika zasilają szynę AC 1, dwa z prawego – AC 2."),
            st("APU wyłączone", [148, 163, 184], 5.0, "Cztery generatory silników z zapasem pokrywają całe zapotrzebowanie samolotu. APU zostaje wyłączone – w locie jest tylko zapasowym źródłem prądu."),
            ];
            S
        }
        EMode::Dist => {
            const S: &[Stage] = &[
            st("Szyny AC", [34, 197, 94], 6.0, "Prąd z generatorów trafia do szaf rozdzielczych pod kokpitem. Główne szyny prądu przemiennego AC 1 i AC 2 zasilają duże urządzenia: kuchnie, wentylatory, elektryczne pompy hydrauliczne, ogrzewanie szyb, pompy paliwa."),
            st("Prostowniki i szyny DC", [56, 189, 248], 6.0, "Prostowniki zamieniają prąd przemienny na stały – taki jak z akumulatora – dla szyn DC 1 i DC 2. Z nich zasilane są komputery, radia, oświetlenie i zawory. Akumulatory są podłączone do szyn DC i przez cały czas się doładowują."),
            st("Szyny awaryjne ESS", [239, 68, 68], 6.0, "Najważniejsze urządzenia – ekrany kapitana, sterowanie samolotem, radio, oświetlenie awaryjne – są podłączone do szyn awaryjnych ESS. Te szyny można zasilić niemal z każdego źródła: z dowolnego generatora, z akumulatorów i z turbiny RAT."),
            st("Utrata generatora", [245, 158, 11], 7.0, "Gdy jeden generator się zepsuje, piloci widzą komunikat na ECAM, a sieć sama się przełącza: drugi generator tego silnika przejmuje jego szynę. Jeśli brakuje mocy, komputery wyłączają mniej ważne urządzenia, np. część kuchni i ekrany z filmami."),
            ];
            S
        }
        EMode::Rat => {
            const S: &[Stage] = &[
            st("Lot normalny", [34, 197, 94], 4.0, "Przelot: cztery generatory silników zasilają wszystkie szyny."),
            st("Utrata obu silników", [239, 68, 68], 4.0, "Bardzo rzadka sytuacja: oba silniki gasną, np. po przelocie przez chmurę pyłu wulkanicznego albo po zderzeniu ze stadem ptaków. Generatory przestają się kręcić i główne szyny tracą prąd."),
            st("Akumulatory przejmują ESS", [56, 189, 248], 4.0, "W ułamku sekundy akumulatory zasilają szyny awaryjne. Ekrany kapitana i komputery sterowania działają dalej – ale akumulatory starczą tylko na krótko."),
            st("RAT się wysuwa", [250, 204, 21], 5.0, "Spod kadłuba automatycznie wysuwa się RAT – mała turbina wiatrowa z dwułopatowym śmigłem. Pilot może ją też wysunąć przyciskiem w kokpicie."),
            st("RAT zasila szyny ESS", [163, 230, 53], 6.0, "Pęd powietrza kręci śmigłem, a ono – awaryjnym generatorem. RAT daje prąd dla szyn awaryjnych i napędza pompę hydrauliczną. Wystarcza to, żeby sterować samolotem, mieć ekrany i radio."),
            st("Szybowanie i lądowanie", [167, 139, 250], 6.0, "A350 bez silników szybuje jak szybowiec: z każdego kilometra wysokości przelatuje ok. 15–20 km. Piloci próbują ponownie uruchomić silniki i APU, a samolot kieruje się na najbliższe lotnisko. RAT pracuje aż do zatrzymania na ziemi."),
            ];
            S
        }
    }
}

pub fn total(m: EMode) -> f32 {
    stages(m).iter().map(|s| s.dur).sum()
}

fn start(m: EMode, i: usize) -> f32 {
    stages(m).iter().take(i).map(|s| s.dur).sum()
}

/// Etap w chwili `t` (−1 – przed startem; liczba etapów – po końcu).
pub fn stage_at(m: EMode, t: f32) -> i32 {
    if m == EMode::Home || t < 0.0 {
        return -1;
    }
    let mut a = 0.0;
    for (i, s) in stages(m).iter().enumerate() {
        if t < a + s.dur {
            return i as i32;
        }
        a += s.dur;
    }
    stages(m).len() as i32
}

fn sm(x: f32) -> f32 {
    let u = x.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub g1: bool,
    pub g2: bool,
    pub apu: bool,
    pub ext: bool,
    pub rat: bool,
    pub bat: bool,
    pub g1f: bool,
    pub g2f: bool,
    pub shed: bool,
    pub ac1: bool,
    pub ac2: bool,
    pub ac_ess: bool,
    pub dc1: bool,
    pub dc2: bool,
    pub dc_ess: bool,
    /// Wózek GPU (0 – brak, 1 – stoi i kabel w gnieździe), wysunięcie RAT i obroty śmigła RAT.
    pub gpu: f32,
    pub rat_out: f32,
    pub rat_spin: f32,
    pub n1: f32,
    pub apu_on: bool,
    pub flight: bool,
    pub stage: i32,
}

/// Źródła, szyny, wózek, RAT i silniki w chwili `t` (−1 – przed startem przebiegu).
pub fn state(m: EMode, t: f32) -> State {
    let s = stage_at(m, t);
    let at = |i: usize| start(m, i);
    let mut o = State { stage: s, ..Default::default() };
    match m {
        EMode::Home => {
            o.ext = true;
            o.bat = true;
            o.gpu = 1.0;
        }
        EMode::Gpu => {
            o.bat = s >= 1;
            o.gpu = if t < 0.0 { 0.0 } else { sm((t - at(2)) / 3.0) };
            o.ext = s >= 3;
        }
        EMode::Apu => {
            o.apu_on = t >= 0.0;
            o.gpu = if t < 0.0 { 1.0 } else { 1.0 - sm((t - at(2) - 1.0) / 3.0) };
            o.apu = s >= 1;
            o.ext = s < 1 || t < 0.0 || s < 2;
            o.bat = true;
        }
        EMode::Eng => {
            o.apu_on = s < 2 || t < 0.0;
            o.n1 = if t < 0.0 { 0.0 } else { 21.0 * sm(t / 5.0) };
            o.g1 = s >= 1;
            o.g2 = s >= 1;
            o.apu = s < 1 || t < 0.0;
            o.bat = true;
        }
        EMode::Dist => {
            o.flight = true;
            o.n1 = 85.0;
            let lost = s == 3;
            o.g1 = true;
            o.g2 = true;
            o.bat = true;
            o.g2f = lost;
            o.shed = lost;
        }
        EMode::Rat => {
            o.flight = true;
            let out = t >= at(1);
            o.n1 = if out { 85.0 - 74.0 * sm((t - at(1)) / 3.0) } else { 85.0 };
            o.rat_out = if t < 0.0 { 0.0 } else { sm((t - at(3)) / 2.2) };
            o.rat_spin = if o.rat_out > 0.6 { sm((t - at(3) - 1.5) / 2.0) } else { 0.0 };
            o.g1 = !out;
            o.g2 = !out;
            o.rat = s >= 4;
            o.bat = true;
            o.g1f = out;
            o.g2f = out;
        }
    }
    let any = (o.g1 && !o.g1f) || (o.g2 && !o.g2f) || o.apu || o.ext;
    o.ac1 = any;
    o.ac2 = any;
    o.ac_ess = any || o.rat || o.bat;
    o.dc1 = any;
    o.dc2 = any;
    o.dc_ess = any || o.rat || o.bat;
    o
}

/* ---------------------------------------------------------------- miejsca w samolocie */

/// Przedział awioniki (szafy rozdzielcze pod kokpitem).
pub const EBAY: Vec3 = Vec3::new(-28.6, -2.15, 0.0);
pub const APU_GEN: Vec3 = Vec3::new(32.6, 1.05, 0.0);
pub const RAT_X: f32 = -9.2;
pub const RAT_Z: f32 = -1.35;
pub const RAT_L: f32 = 1.45;

pub fn ext_socket() -> Vec3 {
    let (x, z) = (-30.4f32, -0.55f32);
    let (yc, h, w) = a350::fus_sec(x);
    let k = (1.0 - (z.abs() / w).powf(2.2)).max(0.0).powf(1.0 / 2.2);
    Vec3::new(x, yc - h * k - 0.01, z)
}

pub fn rat_hinge() -> Vec3 {
    Vec3::new(RAT_X, a350::belly_y(RAT_X, RAT_Z) + 0.06, RAT_Z)
}

/// Koniec ramienia RAT przy wysunięciu `a` (0 – schowany wzdłuż spodu, 1 – pionowo w dół).
pub fn rat_tip(a: f32) -> Vec3 {
    let ang = std::f32::consts::FRAC_PI_2 * a;
    rat_hinge() + Vec3::new(RAT_L * ang.cos(), -RAT_L * ang.sin(), 0.0)
}

pub fn gpu_pos() -> Vec3 {
    Vec3::new(-33.5, a350::GROUND, -4.6)
}

/// Generator na skrzynce napędów silnika (1 – lewy, −1 – prawy).
pub fn gen_at(side: f32) -> Vec3 {
    let e = a350::engine_origin();
    Vec3::new(e.x + 1.0, e.y - 1.0, side * (e.z + 0.0)) + Vec3::new(0.0, 0.0, -side * 0.75)
}

/// Przewód od generatora do przedziału awioniki.
fn feeder(side: f32) -> Vec<Vec3> {
    let e = a350::engine_origin();
    let g = gen_at(side);
    vec![g, g + Vec3::new(0.4, 0.7, 0.0), Vec3::new(e.x + 1.4, e.y + 1.7, side * e.z), Vec3::new(-4.0, -1.35, side * 2.2), Vec3::new(-12.0, -1.9, side * 0.7), Vec3::new(-24.0, -1.95, side * 0.4), EBAY + Vec3::new(0.4, 0.2, side * 0.25)]
}

/// Strugi prądu: przewód, kolor i czy płynie (dla danego stanu).
pub fn flows(s: &State) -> Vec<(Vec<Vec3>, [u8; 3], bool)> {
    let ext = ext_socket();
    let rat = rat_tip(1.0);
    let src = [163, 230, 53];
    let dist = [125, 211, 252];
    let use_ = [253, 230, 138];
    let any_ac = s.ac1 || s.ac2;
    vec![
        (feeder(1.0), src, s.g1 && !s.g1f),
        (feeder(-1.0), src, s.g2 && !s.g2f),
        (vec![APU_GEN, Vec3::new(28.0, 0.2, 0.3), Vec3::new(20.0, -1.75, 0.35), Vec3::new(-12.0, -1.95, 0.2), Vec3::new(-24.0, -2.0, 0.15), EBAY + Vec3::new(0.4, 0.1, 0.1)], [245, 158, 11], s.apu),
        (vec![ext, ext + Vec3::new(0.0, 0.35, 0.0), EBAY + Vec3::new(-0.3, -0.2, -0.3), EBAY], [250, 204, 21], s.ext),
        (vec![rat, Vec3::new(RAT_X + 0.05, rat_hinge().y + 0.1, RAT_Z), Vec3::new(-12.0, -2.1, -0.6), Vec3::new(-24.0, -2.05, -0.3), EBAY + Vec3::new(0.4, 0.0, -0.1)], src, s.rat),
        (vec![EBAY, Vec3::new(-29.5, -0.6, 0.0), Vec3::new(-31.2, 0.5, 0.0)], dist, s.ac_ess),
        (vec![EBAY, Vec3::new(-27.0, -0.4, 0.6), Vec3::new(-26.0, 1.9, 0.6), Vec3::new(16.0, 1.9, 0.6)], use_, any_ac),
        (vec![EBAY, Vec3::new(-26.0, -1.8, -0.4), Vec3::new(7.4, -1.8, -0.4), Vec3::new(8.6, -0.2, -0.95)], use_, any_ac && !s.shed),
        (vec![EBAY, Vec3::new(-24.0, -2.1, 0.5), Vec3::new(-6.0, -1.8, 1.2), Vec3::new(-4.0, -1.5, 4.5), Vec3::new(0.0, -1.4, 9.5)], use_, any_ac),
        (vec![EBAY, Vec3::new(-28.8, -1.2, 0.2), Vec3::new(-30.5, 0.2, 0.3)], [239, 68, 68], s.ac_ess),
    ]
}

/// Ujęcia kamery etapów (oko, cel).
pub fn views(m: EMode) -> Vec<(Vec3, Vec3)> {
    let e = a350::engine_origin();
    let v = |a: [f32; 3], b: [f32; 3]| (Vec3::from_array(a), Vec3::from_array(b));
    let h = rat_hinge();
    let g = gen_at(-1.0);
    match m {
        EMode::Home => vec![],
        EMode::Gpu => vec![v([-44.0, 2.0, -22.0], [-28.0, -3.0, -1.0]), v([-25.5, -3.2, -6.5], [-28.6, -2.2, 0.0]), v([-38.0, -3.5, -12.0], [-31.5, -4.8, -2.5]), v([-24.0, -3.0, -9.0], [-28.5, -2.4, -0.5]), v([-48.0, 10.0, -34.0], [-12.0, -1.5, 0.0])],
        EMode::Apu => vec![v([44.0, 4.0, -18.0], [32.0, 0.8, 0.0]), v([12.0, 5.0, -22.0], [5.0, -1.5, 0.0]), v([-40.0, -2.0, -16.0], [-31.5, -4.5, -2.5])],
        EMode::Eng => vec![(Vec3::new(e.x - 9.0, e.y + 2.0, -e.z - 10.0), Vec3::new(e.x + 1.0, e.y, -e.z)), (Vec3::new(e.x - 2.0, e.y - 1.5, -e.z - 5.5), g), v([-14.0, 14.0, -40.0], [-6.0, -1.5, 0.0])],
        EMode::Dist => vec![v([-22.0, 1.0, -9.0], [-28.6, -2.1, 0.0]), v([-24.0, -2.5, -6.0], [-28.6, -2.2, 0.0]), v([-26.0, 0.5, -6.5], [-30.0, -0.6, 0.0]), v([-4.0, 14.0, -34.0], [-6.0, -1.2, 0.0])],
        EMode::Rat => vec![
            v([-20.0, 6.0, -36.0], [-6.0, -1.0, 0.0]),
            (Vec3::new(e.x - 8.0, e.y + 1.0, -e.z - 9.0), Vec3::new(e.x + 1.0, e.y, -e.z)),
            v([-24.0, -1.0, -7.0], [-28.6, -2.2, 0.0]),
            (Vec3::new(RAT_X + 4.5, h.y - 1.2, RAT_Z - 5.0), Vec3::new(RAT_X + 0.4, h.y - 0.6, RAT_Z)),
            (Vec3::new(RAT_X - 2.4, h.y - 1.9, RAT_Z - 2.4), Vec3::new(RAT_X + 0.2, h.y - 1.25, RAT_Z)),
            v([-30.0, -6.0, -28.0], [-8.0, -3.0, 0.0]),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rat_powers_ess_after_engines_fail() {
        let s = state(EMode::Rat, 30.0);
        assert!(!s.ac1 && s.ac_ess && s.rat && s.rat_out > 0.99);
        let s = state(EMode::Gpu, 2.0);
        assert!(!s.ac1 && !s.bat);
    }
}
