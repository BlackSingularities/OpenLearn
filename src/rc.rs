//! Rejestratory lotu A320 – przebiegi etapami: budowa rejestratora (na stole przy ogonie), próby wytrzymałości
//! modułu pamięci i poszukiwania po wypadku (nadajnik ELT, nadajnik podwodny, wydobycie, odczyt). Przeniesione
//! z modułu „Czarne skrzynki” wersji A350.

use glam::Vec3;

use crate::model::a320_rec as r;
use crate::story::{self, sm, st, stage_at, total, Stage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecMode {
    /// Co jest w środku: rejestrator na stole, pokrywa, moduł pamięci warstwa po warstwie, nadajnik podwodny.
    Build,
    /// Próby wytrzymałości modułu pamięci: uderzenie, przebicie, zgniatanie, pożar, głębia.
    Tests,
    /// Odnajdywanie po wypadku: śledzenie, ELT, sygnał spod wody, nasłuch, wydobycie, odczyt.
    Search,
}

const BUILD: &[Stage] = &[
    st("Rejestrator na stole", [56, 189, 248], 6.0, "Mechanik wyjął rejestrator parametrów lotu z półki w ogonie i położył go na stole obok samolotu. Rejestrator wsuwa się w podstawę na półce i przykręca – łatwo go odpiąć i wymienić. Jest mniej więcej wielkości pudełka na buty i waży ok. 5 kg."),
    st("Obudowa i elektronika", [167, 139, 250], 6.0, "Pod pokrywą jest zwykła elektronika: zasilacz i płytki, które odbierają dane i przygotowują je do zapisu. Ta część może się zniszczyć w wypadku i nic się nie stanie, bo zapisu w niej nie ma."),
    st("Moduł pamięci", [249, 115, 22], 6.0, "Najważniejsza część to pancerny walec z przodu – moduł pamięci odporny na zniszczenie. Tylko on musi przetrwać katastrofę i to jego badacze szukają wśród szczątków."),
    st("Warstwy ochrony", [239, 68, 68], 9.0, "W module są kolejne warstwy, jak w matrioszce. Pancerz ze stali albo tytanu chroni przed uderzeniem i zgnieceniem. Pod nim jest izolacja i blok, który w pożarze pochłania ciepło – zwykle z parafiny, która się topi i nie przepuszcza żaru dalej. W samym środku leży mała płytka z kośćmi pamięci, jak w pendrivie."),
    st("Nadajnik podwodny", [56, 189, 248], 6.0, "Z przodu przykręcony jest mały walec – nadajnik podwodny. Gdy znajdzie się w wodzie, sam się włącza i co sekundę wysyła krótki sygnał dźwiękowy, przez co najmniej 90 dni."),
    st("Pomarańczowe, nie czarne", [245, 158, 11], 6.0, "„Czarne skrzynki” nigdy nie były czarne. Maluje się je na jaskrawy pomarańczowy kolor i okleja paskami odblaskowymi, żeby łatwo je znaleźć wśród szczątków. Na boku jest napis po angielsku i po francusku: „rejestrator lotu – nie otwierać”."),
];

const TESTS: &[Stage] = &[
    st("Uderzenie", [239, 68, 68], 6.0, "Moduł pamięci wystrzeliwuje się w stalową ścianę. Przez kilka tysięcznych sekundy działa na niego przeciążenie 3400 g, czyli siła 3400 razy większa od jego ciężaru."),
    st("Przebicie", [245, 158, 11], 6.0, "Na moduł spada z wysokości 3 m ciężar 227 kg zakończony stalowym kolcem. Pancerz nie może pęknąć."),
    st("Zgniatanie", [234, 179, 8], 6.0, "Prasa ściska moduł z siłą ok. 22 kN – jakby leżały na nim ponad 2 tony – przez 5 minut, po kolei z każdej strony."),
    st("Pożar", [249, 115, 22], 8.0, "Moduł leży przez godzinę w płomieniach o temperaturze 1100 °C – tak gorąco pali się paliwo lotnicze. W drugiej próbie spędza 10 godzin w 260 °C, jak w tlącym się pożarze wśród szczątków."),
    st("Głębia oceanu", [56, 189, 248], 7.0, "Moduł spędza 30 dni w zbiorniku pod takim ciśnieniem, jakie panuje 6000 m pod wodą. Inne egzemplarze moczy się w wodzie morskiej, paliwie i płynach z samolotu."),
    st("Dane ocalały", [34, 197, 94], 6.0, "Po próbach badacze otwierają moduł i odczytują pamięć. Zapis musi być kompletny. Dopiero gdy dany typ rejestratora przejdzie wszystkie próby, może być montowany w samolotach."),
];

const SEARCH: &[Stage] = &[
    st("Śledzenie w locie", [56, 189, 248], 7.0, "Samolot przez cały lot nadaje swoją pozycję – widzą go kontrolerzy ruchu lotniczego i sieć odbiorników na ziemi i na satelitach. Najnowsze egzemplarze mają też nadajnik, który w razie niebezpieczeństwa – na przykład gdy samolot nagle traci wysokość – sam zaczyna wysyłać pozycję, jeszcze w powietrzu."),
    st("Sygnał do satelitów", [167, 139, 250], 7.0, "Przy silnym uderzeniu włącza się nadajnik awaryjny ELT pod sufitem tylnej części kabiny. Przez antenę na grzbiecie kadłuba wysyła sygnał radiowy na częstotliwości 406 MHz. Odbierają go satelity międzynarodowego systemu ratowniczego COSPAS-SARSAT i przekazują położenie służbom ratunkowym."),
    st("Sygnał spod wody", [249, 115, 22], 8.0, "Fale radiowe nie przechodzą przez wodę, więc po upadku do morza ELT niewiele pomoże. Wtedy włączają się nadajniki na rejestratorach: co sekundę wysyłają krótki pisk o częstotliwości 37,5 kHz – za wysokiej, żeby usłyszał go człowiek. Słychać go z odległości 2–3 km."),
    st("Nasłuch ze statku", [34, 197, 94], 7.0, "Statki ciągną pod wodą czułe mikrofony – hydrofony – i pływają tam i z powrotem po obszarze poszukiwań. Gdy usłyszą pisk, wiedzą, gdzie szukać. Nadajnik działa przez co najmniej 90 dni."),
    st("Wydobycie", [234, 179, 8], 7.0, "Podwodny robot sterowany ze statku schodzi na dno, odnajduje pomarańczowy rejestrator i wynosi go na powierzchnię."),
    st("Odczyt w laboratorium", [245, 158, 11], 8.0, "W laboratorium komisji badania wypadków specjaliści wyjmują płytkę z pamięcią, czyszczą ją i podłączają do czytnika. Z danych odtwarzają lot sekunda po sekundzie, a z nagrania – rozmowy w kokpicie. Tak ustala się przyczynę wypadku, a potem zmienia przepisy i procedury, żeby się nie powtórzył."),
];

pub fn stages(m: RecMode) -> &'static [Stage] {
    match m {
        RecMode::Build => BUILD,
        RecMode::Tests => TESTS,
        RecMode::Search => SEARCH,
    }
}

/// Chwila przed pierwszym etapem (kamera dolatuje).
pub const LEAD: f32 = 0.6;

pub fn clock(m: RecMode, t: f32) -> f32 {
    (t - LEAD).clamp(0.0, total(stages(m)) + 0.5)
}
pub fn done(m: RecMode, t: f32) -> bool {
    t - LEAD > total(stages(m))
}
pub fn stage_now(m: RecMode, t: f32) -> i32 {
    let s = stages(m);
    stage_at(s, clock(m, t)).clamp(0, s.len() as i32 - 1)
}

/// Przebieg w locie (podwozie schowane), na stole – samolot stoi.
pub fn flight(m: RecMode) -> bool {
    m == RecMode::Search
}

/// Stan przebiegu w chwili `t` (czas przebiegu, po `clock`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    pub stage: i32,
    /// 1 – pozycja w locie, 2 – sygnał ELT do satelitów; pisk nadajnika podwodnego.
    pub elt: u8,
    pub ping: bool,
    /// Stół: rejestrator wjeżdża na blat, pokrywa, moduł pamięci rozłożony, nadajnik odsunięty, obrót.
    pub bench: f32,
    pub lid: f32,
    pub csmu: f32,
    pub explode: f32,
    pub ulb: f32,
    pub turn: f32,
    /// Próba (−1 – brak, 0–5) i jej postęp; okopcenie modułu po pożarze.
    pub test: i32,
    pub test_p: f32,
    pub soot: f32,
}

pub fn state(m: RecMode, t: f32) -> State {
    let stg = stages(m);
    let s = stage_at(stg, t).clamp(0, stg.len() as i32 - 1);
    let p = |i: usize| story::in_stage(stg, t, i);
    let mut o = State { stage: s, test: -1, ..Default::default() };
    match m {
        RecMode::Build => {
            o.bench = sm((t - 0.4) / 2.5);
            o.lid = match s {
                1 => sm(p(1) * 3.0),
                2 => 1.0 - sm(p(2) * 3.0),
                _ => 0.0,
            };
            o.csmu = if s == 2 || s == 3 { 1.0 } else { 0.0 };
            o.explode = match s {
                3 => sm((p(3) - 0.1) * 2.2),
                4 => 1.0 - sm(p(4) * 3.0),
                _ => 0.0,
            };
            o.ulb = if s == 4 { sm(p(4) * 3.0) } else { 0.0 };
            o.turn = if s == 5 { sm(p(5) * 1.4) } else { 0.0 };
        }
        RecMode::Tests => {
            o.bench = 1.0;
            o.test = s;
            o.test_p = p(s as usize);
            o.soot = if s == 3 { sm(p(3) * 1.3) } else if s > 3 { 1.0 } else { 0.0 };
        }
        RecMode::Search => {
            o.elt = match s {
                0 => 1,
                1 => 2,
                _ => 0,
            };
            o.ping = (2..=4).contains(&s);
        }
    }
    o
}

/// Pozy części na stole dla modelu: [na blacie, pokrywa, rozłożenie modułu, nadajnik, obrót, moduł na próbach].
pub fn pose(m: RecMode, s: &State) -> Option<[f32; 6]> {
    match m {
        RecMode::Build => Some([s.bench, s.lid, s.explode, s.ulb, s.turn, 0.0]),
        RecMode::Tests => Some([1.0, 0.0, 0.0, 0.0, 0.0, 1.0]),
        RecMode::Search => None,
    }
}

/// Ujęcie etapu: oko, cel, z wnętrza.
pub fn view(m: RecMode, i: usize) -> (Vec3, Vec3, bool) {
    let b = r::bench();
    let tp = r::test_p();
    let t0 = r::top();
    let bench_cam = |dx: f32, dy: f32, dz: f32, tx: f32, ty: f32| (Vec3::new(b.x + dx, t0 + dy, b.z + dz), Vec3::new(b.x + tx, t0 + ty, b.z), false);
    let test_cam = |dx: f32, dy: f32, dz: f32, ty: f32| (Vec3::new(tp.x + 1.7 * dx, t0 + ty + 1.7 * (dy - ty), tp.z + 1.7 * dz), Vec3::new(tp.x - 0.05, t0 + ty, tp.z), false);
    match m {
        RecMode::Build => match i {
            0 => (Vec3::new(b.x + 2.6, t0 + 1.3, b.z + 3.6), Vec3::new(b.x - 0.4, t0 + 0.4, b.z - 1.4), false),
            1 => bench_cam(0.55, 0.55, 0.75, -0.08, 0.1),
            2 => bench_cam(0.85, 0.35, 0.55, 0.12, 0.1),
            3 => bench_cam(0.55, 0.4, 0.75, -0.38, 0.12),
            4 => bench_cam(0.65, 0.25, 0.5, -0.25, 0.1),
            _ => bench_cam(-0.45, 0.45, 0.85, 0.0, 0.08),
        },
        RecMode::Tests => match i {
            0 => test_cam(-0.25, 0.35, 0.75, 0.1),
            1 => test_cam(0.35, 0.55, 0.8, 0.25),
            2 => test_cam(0.45, 0.4, 0.7, 0.15),
            3 => test_cam(0.4, 0.35, 0.7, 0.12),
            4 => test_cam(0.4, 0.4, 0.75, 0.2),
            _ => test_cam(0.55, 0.35, 0.6, 0.08),
        },
        RecMode::Search => {
            let ant = r::elt_ant();
            let rec = r::fdr();
            match i {
                0 => (Vec3::new(-6.0, 9.0, -30.0), Vec3::new(4.0, 0.0, 0.0), false),
                1 => (ant + Vec3::new(5.5, 3.2, -7.0), ant + Vec3::new(0.6, -0.3, 0.0), false),
                _ => (rec + Vec3::new(1.6, 0.5, -2.4), rec + Vec3::new(-0.3, -0.1, 0.2), false),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_opens_and_explodes() {
        let s = state(RecMode::Build, story::start(BUILD, 3) + 6.0);
        assert!(s.explode > 0.9 && s.csmu > 0.5);
        let s = state(RecMode::Tests, 2.0);
        assert_eq!(s.test, 0);
        let s = state(RecMode::Search, story::start(SEARCH, 2) + 1.0);
        assert!(s.ping && s.elt == 0);
        assert!(done(RecMode::Search, LEAD + total(SEARCH) + 0.1));
    }
}
