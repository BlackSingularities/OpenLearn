//! Elektryka A320 – przebiegi etapami modułu „Elektryka”: zasilanie z płyty, generator APU, generatory
//! silników, szyny i odbiorniki, lot awaryjny z turbiną RAT. Stan źródeł (IDG 1 i 2, APU GEN, EXT PWR,
//! akumulatory, przetwornica statyczna, generator awaryjny) i szyn (AC 1, AC 2, AC ESS, DC 1, DC 2, DC ESS,
//! DC BAT) z pierwszeństwem źródeł jak w A320: generator silnika, potem zasilanie z płyty, potem APU.
//! Przeniesione z modułu „Elektryka” wersji A350 i przerobione na układ A320.

use glam::Vec3;

use crate::model::a320_elec as m;
use crate::story::{self, sm, st, stage_at, total, Stage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElMode {
    /// Zasilanie z płyty: akumulatory, wózek GPU, EXT PWR.
    Gpu,
    /// Generator APU przejmuje sieć, wózek odjeżdża.
    Apu,
    /// Rozruch silników i ich generatory.
    Eng,
    /// Szyny AC, DC i ESS w locie, utrata generatora, APU w zastępstwie.
    Dist,
    /// Utrata obu silników: akumulatory, przetwornica, RAT i generator awaryjny.
    Rat,
}

const GPU: &[Stage] = &[
    st("Samolot bez zasilania", [100, 116, 139], 4.0, "Rano samolot stoi zimny i ciemny: nigdzie nie ma prądu, ekrany są zgaszone. Pierwsze, co robi mechanik albo pilot, to włączenie akumulatorów przyciskami BAT 1 i BAT 2 w kokpicie."),
    st("Akumulatory", [56, 189, 248], 5.0, "Dwa akumulatory w przedziale elektroniki pod kokpitem dają prąd stały 28 V. Na ziemi zasilają tylko szynę DC BAT i kilka urządzeń: oświetlenie, panel nad głową pilotów, rozrusznik APU. Ekrany wciąż są ciemne. Akumulatory starczyłyby najwyżej na pół godziny."),
    st("Podłączenie GPU", [250, 204, 21], 6.0, "Pod nos podjeżdża wózek z agregatem prądotwórczym (GPU). Mechanik wkłada grubą wtyczkę do gniazda w spodzie kadłuba, tuż za przednim podwoziem. W kokpicie zapala się zielony napis AVAIL na przycisku EXT PWR: prąd z lotniska jest gotowy."),
    st("Zasilanie z płyty", [34, 197, 94], 5.0, "Pilot wciska EXT PWR. Prąd z wózka – 115 V, 400 Hz, do 90 kVA – trafia na szyny prądu przemiennego AC 1 i AC 2. Prostowniki TR 1 i TR 2 zamieniają go na prąd stały dla szyn DC, a akumulatory zaczynają się ładować. Zapalają się ekrany."),
    st("Odbiorniki na ziemi", [167, 139, 250], 6.0, "Teraz działa wszystko: światła i wentylacja w kabinie, ekrany i komputery w kokpicie, kuchnie, pompy paliwa przy tankowaniu. Zasilanie z płyty jest tańsze i cichsze niż praca APU, dlatego na postoju używa się go, kiedy tylko się da."),
];

const APU: &[Stage] = &[
    st("Rozruch APU", [245, 158, 11], 5.0, "Zanim samolot odjedzie od stanowiska, piloci uruchamiają APU – mały silnik turbinowy w ogonie. Jego rozrusznik zasilają akumulatory. Samolot nadal bierze prąd z wózka."),
    st("APU gotowe", [56, 189, 248], 5.0, "APU rozpędziło się do pełnych obrotów: na ekranie pojawia się APU AVAIL, jego generator jest gotowy. Mimo to sieć dalej zasila wózek – w A320 zasilanie z płyty ma pierwszeństwo przed APU."),
    st("Przejście na APU", [34, 197, 94], 5.0, "Pilot wciska EXT PWR i wyłącza zasilanie z płyty. Sieć sama przechodzi na generator APU (90 kVA) – tyle samo mocy, co z wózka. APU daje też sprężone powietrze do klimatyzacji i do rozruchu silników."),
    st("GPU odjeżdża", [148, 163, 184], 6.0, "Mechanik wyjmuje wtyczkę, zamyka klapkę gniazda i odjeżdża wózkiem. Samolot nie potrzebuje już niczego z lotniska."),
];

const ENG: &[Stage] = &[
    st("Rozruch silników", [245, 158, 11], 6.0, "Silniki rozkręca sprężone powietrze z APU, najpierw drugi, potem pierwszy. Przez cały rozruch prąd daje generator APU."),
    st("Generatory silników", [34, 197, 94], 6.0, "Każdy silnik ma jeden generator IDG na skrzynce napędów pod gondolą. W środku jest przekładnia, która przy zmiennych obrotach silnika kręci generatorem zawsze tak samo szybko – dlatego prąd ma stałe 400 Hz. Gdy silnik pracuje równo, jego generator sam włącza się do sieci: GEN 1 zasila AC 1, GEN 2 – AC 2."),
    st("APU wyłączone", [148, 163, 184], 5.0, "Generator silnika ma pierwszeństwo przed APU, więc APU nic już nie zasila i można je wyłączyć. Dwa generatory po 90 kVA z zapasem pokrywają całe zapotrzebowanie samolotu – każdy z nich udźwignąłby całą sieć sam."),
];

const DIST: &[Stage] = &[
    st("Szyny AC", [34, 197, 94], 6.0, "Prąd z generatorów trafia do przedziału elektroniki pod kokpitem, na szyny prądu przemiennego AC 1 i AC 2. Zasilają duże urządzenia: kuchnie, wentylatory, pompy paliwa, ogrzewanie szyb i czujników, elektryczną pompę hydrauliczną."),
    st("Prostowniki i szyny DC", [56, 189, 248], 6.0, "Prostowniki TR 1 i TR 2 zamieniają prąd przemienny na stały 28 V – taki jak z akumulatora – dla szyn DC 1 i DC 2. Z nich zasilane są komputery, radia, zawory i oświetlenie. Przez szynę DC BAT akumulatory przez cały czas się doładowują."),
    st("Szyny awaryjne ESS", [239, 68, 68], 6.0, "Najważniejsze urządzenia – ekrany kapitana, komputery sterowania, radio, oświetlenie awaryjne – wiszą na szynach awaryjnych AC ESS i DC ESS. Normalnie zasila je AC 1, ale w razie potrzeby da się je zasilić także z generatora awaryjnego albo z akumulatorów."),
    st("Utrata generatora", [245, 158, 11], 7.0, "Generator drugiego silnika się psuje. Na ekranie ECAM pojawia się komunikat, a sieć sama się przełącza: łącznik szyn zamyka się i GEN 1 zasila obie szyny AC. Żeby go nie przeciążyć, komputery wyłączają część kuchni (GALY SHED)."),
    st("APU w zastępstwie", [167, 139, 250], 7.0, "Piloci uruchamiają APU – w A320 może ono pracować także w locie. Jego generator przejmuje szynę AC 2, a kuchnie znów działają. Samolot leci dalej bez ograniczeń."),
];

const RAT: &[Stage] = &[
    st("Lot normalny", [34, 197, 94], 4.0, "Przelot: generatory obu silników zasilają wszystkie szyny."),
    st("Utrata obu silników", [239, 68, 68], 4.0, "Bardzo rzadka sytuacja: oba silniki gasną, np. po zderzeniu ze stadem ptaków albo po przelocie przez chmurę pyłu wulkanicznego. Generatory przestają dawać prąd i szyny AC 1 i AC 2 gasną."),
    st("Akumulatory i przetwornica", [56, 189, 248], 5.0, "W ułamku sekundy akumulatory zasilają szynę DC ESS, a przetwornica statyczna (STAT INV) robi z ich prądu stałego prąd przemienny dla AC ESS. Działa tylko ekran lotu kapitana i górny ekran ECAM – akumulatory starczą na krótko."),
    st("RAT się wysuwa", [250, 204, 21], 5.0, "Z owiewki pod kadłubem automatycznie wysuwa się RAT – mała turbina wiatrowa z dwułopatowym śmigłem o średnicy ok. 1,6 m. Pęd powietrza zaczyna nią kręcić."),
    st("Generator awaryjny", [163, 230, 53], 6.0, "W A320 RAT nie wytwarza prądu sama: napędza pompę niebieskiego układu hydraulicznego, a ciśnienie płynu kręci generatorem awaryjnym (EMER GEN, ok. 5 kVA). Zasila on szyny AC ESS i DC ESS. Kapitan ma ekrany lotu i nawigacji, działają sterowanie i radio."),
    st("Szybowanie i lądowanie", [167, 139, 250], 7.0, "A320 bez silników szybuje: z każdego kilometra wysokości przelatuje ok. 17 km. Piloci próbują ponownie uruchomić silniki i APU i kierują się na najbliższe lotnisko. Tak było w 2009 r. nad Nowym Jorkiem, gdy A320 po zderzeniu z gęsiami bezpiecznie wodował na rzece Hudson."),
];

pub fn stages(m: ElMode) -> &'static [Stage] {
    match m {
        ElMode::Gpu => GPU,
        ElMode::Apu => APU,
        ElMode::Eng => ENG,
        ElMode::Dist => DIST,
        ElMode::Rat => RAT,
    }
}

/// Chwila przed pierwszym etapem (kamera dolatuje).
pub const LEAD: f32 = 0.6;

pub fn clock(m: ElMode, t: f32) -> f32 {
    (t - LEAD).clamp(0.0, total(stages(m)) + 0.5)
}
pub fn done(m: ElMode, t: f32) -> bool {
    t - LEAD > total(stages(m))
}
pub fn stage_now(m: ElMode, t: f32) -> i32 {
    let s = stages(m);
    stage_at(s, clock(m, t)).clamp(0, s.len() as i32 - 1)
}
/// Przebieg w locie (szyny, RAT); pozostałe na płycie.
pub fn flight(m: ElMode) -> bool {
    matches!(m, ElMode::Dist | ElMode::Rat)
}

/// Źródło zasilające szynę AC.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Src {
    #[default]
    None,
    Gen1,
    Gen2,
    Ext,
    Apu,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    pub stage: i32,
    pub flight: bool,
    /// Akumulatory włączone; zasilanie z płyty: wtyczka w gnieździe (AVAIL) i włączone (ON).
    pub bat: bool,
    pub ext_av: bool,
    pub ext: bool,
    /// Wózek GPU (0 – brak, 0–1 dojeżdża, 1 – stoi, 1–2 odjeżdża).
    pub gpu: f32,
    /// APU: obroty (0–1), obrót wirnika (rad), zawór upustowy (rozruch silników); gotowe (AVAIL).
    pub apu_n: f32,
    pub apu_rot: f32,
    pub apu_bleed: bool,
    pub apu_av: bool,
    /// Silniki (0–1) i ich generatory: włączone do sieci, awaria GEN 2.
    pub run: f32,
    pub gen1: bool,
    pub gen2: bool,
    pub gen2_fault: bool,
    /// RAT: wysunięcie, obroty śmigła (0–1), kąt śmigła; generator awaryjny i przetwornica statyczna.
    pub rat: f32,
    pub rat_spin: f32,
    pub rat_rot: f32,
    pub emer: bool,
    pub inv: bool,
    /// Źródła szyn AC 1 i AC 2, łącznik szyn zamknięty, odcięte kuchnie.
    pub src: [Src; 2],
    pub btc: bool,
    pub shed: bool,
    pub ac1: bool,
    pub ac2: bool,
    pub ac_ess: bool,
    pub dc1: bool,
    pub dc2: bool,
    pub dc_ess: bool,
    pub dc_bat: bool,
    pub ess_tr: bool,
    pub charge: bool,
    /// Ekrany kokpitu z prądem (kolejność jak `a320_du::LAYOUT`).
    pub screens: [bool; 6],
}

impl State {
    /// Szyny z pierwszeństwem źródeł jak w A320: własny generator silnika, zasilanie z płyty, APU, drugi generator.
    fn buses(&mut self) {
        let g = [self.gen1, self.gen2 && !self.gen2_fault];
        let side = |k: usize| {
            if g[k] {
                if k == 0 { Src::Gen1 } else { Src::Gen2 }
            } else if self.ext {
                Src::Ext
            } else if self.apu_av {
                Src::Apu
            } else if g[1 - k] {
                if k == 0 { Src::Gen2 } else { Src::Gen1 }
            } else {
                Src::None
            }
        };
        self.src = [side(0), side(1)];
        self.ac1 = self.src[0] != Src::None;
        self.ac2 = self.src[1] != Src::None;
        self.btc = self.ac1 && self.ac2 && !(g[0] && g[1]);
        // jeden generator silnika zasila obie szyny – kuchnie odcięte
        self.shed = self.flight && self.src[0] == self.src[1] && matches!(self.src[0], Src::Gen1 | Src::Gen2);
        let main = self.ac1 || self.ac2;
        self.inv = !main && !self.emer && self.bat && self.flight;
        self.ac_ess = main || self.emer || self.inv;
        self.ess_tr = !main && self.emer;
        self.dc1 = self.ac1;
        self.dc2 = self.ac2;
        self.dc_bat = self.dc1 || self.dc2 || self.bat;
        self.dc_ess = self.dc_bat || self.emer;
        self.charge = self.bat && (self.dc1 || self.dc2);
        self.screens = if main {
            [true; 6]
        } else if self.emer {
            [true, true, true, false, false, false]
        } else if self.inv {
            [true, false, true, false, false, false]
        } else {
            [false; 6]
        };
    }
}

/// Stan przebiegu w chwili `t` (czas przebiegu, po `clock`).
pub fn state(md: ElMode, t: f32) -> State {
    let stg = stages(md);
    let s = stage_at(stg, t).clamp(0, stg.len() as i32 - 1);
    let at = |i: usize| story::start(stg, i);
    let mut o = State { stage: s, flight: flight(md), ..Default::default() };
    // obroty APU od chwili `t0` (rozruch ok. 4 s) i kąt wirnika
    let apu_from = |o: &mut State, t0: f32| {
        o.apu_n = sm((t - t0) / 4.0);
        o.apu_rot = 60.0 * (t - t0 - 2.0).max(0.0);
        o.apu_av = o.apu_n > 0.97;
    };
    match md {
        ElMode::Gpu => {
            o.bat = s >= 1;
            o.gpu = if s >= 2 { sm((t - at(2)) / 3.8) } else { 0.0 };
            o.ext_av = t > at(2) + 4.6;
            o.ext = t > at(3) + 1.0;
        }
        ElMode::Apu => {
            o.bat = true;
            apu_from(&mut o, 0.5);
            o.ext = t < at(2) + 1.0;
            o.ext_av = t < at(3) + 0.8;
            o.gpu = if t < at(3) + 1.5 { 1.0 } else { 1.0 + sm((t - at(3) - 1.5) / 3.5) };
        }
        ElMode::Eng => {
            o.bat = true;
            o.apu_n = 1.0 - sm((t - at(2) - 1.0) / 3.0);
            o.apu_rot = 60.0 * t;
            o.apu_av = o.apu_n > 0.97;
            o.apu_bleed = s == 0;
            o.run = sm(t / 5.5);
            o.gen2 = t > at(1) + 0.8;
            o.gen1 = t > at(1) + 2.6;
        }
        ElMode::Dist => {
            o.bat = true;
            o.run = 1.0;
            o.gen1 = true;
            o.gen2 = true;
            o.gen2_fault = t > at(3) + 1.0;
            if s >= 4 {
                apu_from(&mut o, at(4) + 0.3);
            }
        }
        ElMode::Rat => {
            o.bat = true;
            let lost = t > at(1) + 0.6;
            o.run = 1.0 - 0.85 * sm((t - at(1) - 0.6) / 3.0);
            o.gen1 = !lost;
            o.gen2 = !lost;
            o.rat = sm((t - at(3) - 0.4) / 2.0);
            o.rat_spin = sm((t - at(3) - 1.6) / 2.2);
            o.rat_rot = 38.0 * (t - at(3) - 2.7).max(0.0);
            o.emer = t > at(4) + 1.5;
        }
    }
    o.buses();
    o
}

/// Sieć w zwykłym stanie samolotu poza laboratoriami (strona ELEC na dolnym ekranie): silniki, APU.
pub fn steady(run: bool, apu: bool, air: bool) -> State {
    let mut o = State { bat: true, flight: air, run: if run { 1.0 } else { 0.0 }, gen1: run, gen2: run, apu_av: apu, apu_n: if apu { 1.0 } else { 0.0 }, ..Default::default() };
    if !run && !apu && !air {
        // na postoju bez silników i APU – zasilanie z płyty
        o.ext = true;
        o.ext_av = true;
    }
    o.buses();
    o
}

/// Pozy dla modelu (`a320_elec::pose`): wózek, wtyczka, wysunięcie RAT, kąt śmigła.
pub fn pose(s: &State) -> [f32; 4] {
    [s.gpu, if s.ext_av { 1.0 } else { 0.0 }, s.rat, s.rat_rot]
}

/// Ujęcie etapu: oko, cel, z wnętrza.
pub fn view(md: ElMode, i: usize) -> (Vec3, Vec3, bool) {
    let v = |a: [f32; 3], b: [f32; 3]| (Vec3::from_array(a), Vec3::from_array(b), false);
    let r = |a: Vec3, b: Vec3| (a, b, false);
    let e = m::ebay();
    let sk = m::socket();
    let gp = m::gpu_park();
    let apu = crate::model::a320_apu::gen_center();
    let l = m::idg(1.0);
    let rt = m::idg(-1.0);
    let h = m::rat_hinge();
    let inl = crate::model::a320::engine_inlet();
    match md {
        ElMode::Gpu => match i {
            0 => v([-31.0, 2.0, -19.0], [-12.0, -2.2, -1.0]),
            1 => r(e + Vec3::new(6.5, -0.9, -11.0), e + Vec3::new(0.0, -0.5, 0.0)),
            2 => r(gp + Vec3::new(-6.5, 3.2, -9.0), gp + Vec3::new(1.2, 0.6, 1.4)),
            3 => r(sk + Vec3::new(4.0, -0.7, -6.5), sk + Vec3::new(-1.2, -0.4, -1.0)),
            _ => v([-36.0, 8.0, -30.0], [-5.0, -1.5, 0.0]),
        },
        ElMode::Apu => match i {
            0 => r(apu + Vec3::new(8.0, 2.5, -11.0), apu + Vec3::new(0.0, -0.3, 0.0)),
            1 => r(apu + Vec3::new(4.0, 1.5, -6.0), apu),
            2 => v([-24.0, 2.0, -18.0], [-6.0, -1.5, 0.0]),
            _ => r(gp + Vec3::new(-8.0, 3.5, -11.0), gp + Vec3::new(-1.5, 0.3, -2.0)),
        },
        ElMode::Eng => match i {
            0 => r(inl + Vec3::new(-9.0, 1.8, 9.5), inl + Vec3::new(1.2, 0.0, 0.0)),
            1 => r(l + Vec3::new(-4.5, -1.0, 5.5), l + Vec3::new(0.3, 0.2, 0.0)),
            _ => v([-16.0, 13.0, 38.0], [-4.0, -1.5, 0.0]),
        },
        ElMode::Dist => match i {
            0 => r(e + Vec3::new(4.0, 0.8, -7.0), e),
            1 => r(e + Vec3::new(3.0, -1.0, -5.5), e + Vec3::new(0.0, -0.2, 0.0)),
            2 => r(e + Vec3::new(1.5, 1.6, -6.0), e + Vec3::new(-1.5, 0.6, 0.0)),
            3 => r(rt + Vec3::new(-3.0, -0.6, -4.0), rt),
            _ => r(apu + Vec3::new(5.0, 2.0, -10.0), apu),
        },
        ElMode::Rat => match i {
            0 => v([-22.0, 6.0, -36.0], [-4.0, -1.0, 0.0]),
            1 => r(rt + Vec3::new(-7.0, 1.0, -7.0), rt),
            2 => r(e + Vec3::new(6.5, -0.9, -11.0), e + Vec3::new(0.0, -0.5, 0.0)),
            3 => r(h + Vec3::new(4.0, -1.2, -5.0), h + Vec3::new(0.3, -0.5, 0.0)),
            4 => r(h + Vec3::new(-2.6, -1.6, -2.8), h + Vec3::new(0.2, -0.9, 0.0)),
            _ => v([-30.0, -7.0, -28.0], [-4.0, -2.5, 0.0]),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priorities_and_emergency() {
        // na ziemi same akumulatory: ekrany ciemne, AC ESS bez prądu
        let s = state(ElMode::Gpu, story::start(GPU, 1) + 1.0);
        assert!(s.bat && !s.ac_ess && s.dc_bat && s.screens == [false; 6]);
        // zasilanie z płyty ma pierwszeństwo przed gotowym APU
        let s = state(ElMode::Apu, story::start(APU, 1) + 2.0);
        assert!(s.apu_av && s.src == [Src::Ext; 2]);
        let s = state(ElMode::Apu, story::start(APU, 2) + 2.0);
        assert_eq!(s.src, [Src::Apu; 2]);
        // generatory silników przed APU; utrata GEN 2 – GEN 1 na obu szynach, kuchnie odcięte
        let s = state(ElMode::Eng, story::start(ENG, 2) + 0.5);
        assert_eq!(s.src, [Src::Gen1, Src::Gen2]);
        let s = state(ElMode::Dist, story::start(DIST, 3) + 3.0);
        assert!(s.btc && s.shed && s.src == [Src::Gen1; 2]);
        let s = state(ElMode::Dist, story::start(DIST, 4) + 6.0);
        assert!(!s.shed && s.src == [Src::Gen1, Src::Apu]);
        // utrata obu silników: przetwornica, potem RAT i generator awaryjny
        let s = state(ElMode::Rat, story::start(RAT, 2) + 1.0);
        assert!(!s.ac1 && s.inv && s.ac_ess && s.screens[0] && !s.screens[1]);
        let s = state(ElMode::Rat, story::start(RAT, 4) + 3.0);
        assert!(s.emer && !s.inv && s.ess_tr && s.rat > 0.99 && s.screens[1] && !s.screens[3]);
        assert!(done(ElMode::Rat, LEAD + total(RAT) + 0.1));
    }
}
