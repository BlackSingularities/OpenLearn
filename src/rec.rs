//! Czarne skrzynki: rejestrator danych (FDR) i rozmów (CVR) w ogonie, nadajnik ELT, skąd biorą się dane,
//! budowa rejestratora, próby wytrzymałości i poszukiwania – przebiegi etapami.

use glam::Vec3;

use crate::model::a350::{self, GROUND};
use crate::story::{self, sm, st, Stage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecMode {
    Home,
    Data,
    Voice,
    Build,
    Tests,
    Search,
}

pub fn stages(m: RecMode) -> &'static [Stage] {
    match m {
        RecMode::Home => &[],
        RecMode::Data => {
            const S: &[Stage] = &[
                st("Czujniki mierzą", [56, 189, 248], 6.0, "Przez cały lot setki czujników mierzą, co robi samolot. Rurki Pitota mierzą prędkość, otworki w poszyciu – ciśnienie powietrza, z którego wylicza się wysokość. Czujniki w silnikach mierzą obroty i temperaturę, a czujniki przy sterach – ich wychylenie. Wyniki trafiają do komputerów samolotu."),
                st("Zbieranie danych", [167, 139, 250], 6.0, "Komputery przesyłają dane siecią do jednostki zbierającej dane w przedziale awioniki pod kokpitem. Ta wybiera, co trzeba zapisać, i układa wszystko w jeden równy strumień: kilka tysięcy parametrów, wiele z nich kilka razy na sekundę."),
                st("Przewodem do ogona", [245, 158, 11], 5.0, "Strumień danych biegnie przewodem pod podłogą kabiny aż do ogona, do rejestratora danych lotu – w skrócie FDR (z ang. Flight Data Recorder)."),
                st("Zapis w pamięci", [249, 115, 22], 7.0, "Rejestrator zapisuje wszystko w pamięci podobnej do tej w pendrivie, schowanej w pancernym module. Ekran w rogu pokazuje kilka zapisywanych wartości: wysokość, prędkość, przechylenie i obroty silników."),
                st("25 godzin w pętli", [239, 68, 68], 7.0, "Pamięć mieści co najmniej 25 ostatnich godzin lotu. Gdy się zapełni, najstarszy zapis jest zastępowany najnowszym – jak w kamerze samochodowej. Linie lotnicze na co dzień kopiują te dane i sprawdzają, czy loty przebiegają bezpiecznie, zanim cokolwiek złego się stanie."),
            ];
            S
        }
        RecMode::Voice => {
            const S: &[Stage] = &[
                st("Mikrofony w kokpicie", [56, 189, 248], 6.0, "Rejestrator rozmów w kokpicie – w skrócie CVR (z ang. Cockpit Voice Recorder) – nagrywa cztery ścieżki. Trzy to słuchawki z mikrofonem: kapitana, pierwszego oficera i trzeciego członka załogi. Czwarta to mikrofon na panelu nad głowami pilotów, który zbiera wszystkie dźwięki w kokpicie."),
                st("Co słychać na nagraniu", [167, 139, 250], 7.0, "Na nagraniu są rozmowy pilotów między sobą i przez radio z kontrolą ruchu lotniczego, komunikaty do pasażerów, a także dźwięki: alarmy, kliknięcia przełączników, szum silników. Badacze wypadków potrafią z nich wiele odczytać – na przykład obroty silników po wysokości ich dźwięku."),
                st("Przewodem do ogona", [245, 158, 11], 5.0, "Dźwięk biegnie przewodem do drugiego rejestratora w ogonie. Stoi on tuż obok rejestratora danych."),
                st("25 godzin nagrania", [249, 115, 22], 6.0, "Nowe samoloty nagrywają co najmniej 25 ostatnich godzin. Starsze nagrywały tylko 2 godziny, więc przy długim locie nagranie z początku kłopotów mogło już zostać nadpisane. Gdy pamięć się zapełni, najstarsze nagranie jest nadpisywane najnowszym."),
                st("Kasowanie i prywatność", [34, 197, 94], 8.0, "Po zakończonym locie piloci mogą skasować nagranie przyciskiem CVR ERASE na panelu nad głową. Przycisk działa tylko na ziemi, przy zaciągniętym hamulcu postojowym – w locie nie da się niczego usunąć. Nagrań wolno używać tylko do badania wypadków i incydentów, a nie do oceniania pilotów."),
            ];
            S
        }
        RecMode::Build => {
            const S: &[Stage] = &[
                st("Rejestrator na stole", [56, 189, 248], 6.0, "Mechanik wyjął rejestrator danych z półki w ogonie. Rejestrator stoi na podstawie, z której łatwo go odpiąć i wymienić. Jest mniej więcej wielkości pudełka na buty i waży ok. 5 kg."),
                st("Obudowa i elektronika", [167, 139, 250], 6.0, "Pod pokrywą jest zwykła elektronika: zasilacz i płytki, które odbierają dane i przygotowują je do zapisu. Ta część może się zniszczyć w wypadku i nic się nie stanie, bo zapisu w niej nie ma."),
                st("Moduł pamięci", [249, 115, 22], 6.0, "Najważniejsza część to pancerny walec z przodu – moduł pamięci odporny na zniszczenie. Tylko on musi przetrwać katastrofę i to jego badacze szukają wśród szczątków."),
                st("Warstwy ochrony", [239, 68, 68], 9.0, "W module są kolejne warstwy, jak w matrioszce. Pancerz ze stali albo tytanu chroni przed uderzeniem i zgnieceniem. Pod nim jest izolacja i blok, który w pożarze pochłania ciepło – zwykle z parafiny, która się topi i nie przepuszcza żaru dalej. W samym środku leży mała płytka z kośćmi pamięci."),
                st("Nadajnik podwodny", [56, 189, 248], 6.0, "Z przodu przykręcony jest mały walec – nadajnik podwodny. Gdy znajdzie się w wodzie, sam się włącza i co sekundę wysyła krótki sygnał dźwiękowy, przez co najmniej 90 dni."),
                st("Pomarańczowe, nie czarne", [245, 158, 11], 6.0, "„Czarne skrzynki” nigdy nie były czarne. Maluje się je na jaskrawy pomarańczowy kolor i okleja paskami odblaskowymi, żeby łatwo je znaleźć wśród szczątków. Na boku jest napis po angielsku i po francusku: „rejestrator lotu – nie otwierać”."),
            ];
            S
        }
        RecMode::Tests => {
            const S: &[Stage] = &[
                st("Uderzenie", [239, 68, 68], 6.0, "Moduł pamięci wystrzeliwuje się w stalową ścianę. Przez kilka tysięcznych sekundy działa na niego przeciążenie 3400 g, czyli siła 3400 razy większa od jego ciężaru."),
                st("Przebicie", [245, 158, 11], 6.0, "Na moduł spada z wysokości 3 m ciężar 227 kg zakończony stalowym kolcem. Pancerz nie może pęknąć."),
                st("Zgniatanie", [234, 179, 8], 6.0, "Prasa ściska moduł z siłą ok. 22 kN – jakby leżały na nim ponad 2 tony – przez 5 minut, po kolei z każdej strony."),
                st("Pożar", [249, 115, 22], 8.0, "Moduł leży przez godzinę w płomieniach o temperaturze 1100 °C – tak gorąco pali się paliwo lotnicze. W drugiej próbie spędza 10 godzin w 260 °C, jak w tlącym się pożarze wśród szczątków."),
                st("Głębia oceanu", [56, 189, 248], 7.0, "Moduł spędza 30 dni w zbiorniku pod takim ciśnieniem, jakie panuje 6000 m pod wodą. Inne egzemplarze moczy się w wodzie morskiej, paliwie i płynach z samolotu."),
                st("Dane ocalały", [34, 197, 94], 6.0, "Po próbach badacze otwierają moduł i odczytują pamięć. Zapis musi być kompletny. Dopiero gdy dany typ rejestratora przejdzie wszystkie próby, może być montowany w samolotach."),
            ];
            S
        }
        RecMode::Search => {
            const S: &[Stage] = &[
                st("Śledzenie w locie", [56, 189, 248], 7.0, "Samolot przez cały lot nadaje swoją pozycję – widzą go kontrolerzy ruchu lotniczego i sieć odbiorników na ziemi. Nowe samoloty, takie jak A350, mają też nadajnik, który w razie niebezpieczeństwa – na przykład gdy samolot nagle traci wysokość – sam zaczyna wysyłać pozycję przez satelity, jeszcze w powietrzu."),
                st("Sygnał do satelitów", [167, 139, 250], 7.0, "Przy uderzeniu włącza się nadajnik awaryjny ELT w ogonie. Przez antenę na grzbiecie samolotu wysyła sygnał radiowy na częstotliwości 406 MHz. Odbierają go satelity międzynarodowego systemu ratowniczego COSPAS-SARSAT i przekazują położenie służbom ratunkowym."),
                st("Sygnał spod wody", [249, 115, 22], 8.0, "Fale radiowe nie przechodzą przez wodę, więc po upadku do morza ELT niewiele pomoże. Wtedy włączają się nadajniki na rejestratorach: co sekundę wysyłają krótki pisk o częstotliwości 37,5 kHz – za wysokiej, żeby usłyszał go człowiek. Słychać go z odległości 2–3 km. Nowe samoloty latające nad oceanami mają też nadajnik o niższym tonie, przykręcony do kadłuba, słyszalny z dużo większej odległości."),
                st("Nasłuch ze statku", [34, 197, 94], 7.0, "Statki ciągną pod wodą czułe mikrofony – hydrofony – i pływają tam i z powrotem po obszarze poszukiwań. Gdy usłyszą pisk, wiedzą, gdzie szukać. Nadajnik działa przez co najmniej 90 dni."),
                st("Wydobycie", [234, 179, 8], 7.0, "Podwodny robot sterowany ze statku schodzi na dno, odnajduje pomarańczowy rejestrator i wynosi go na powierzchnię."),
                st("Odczyt w laboratorium", [245, 158, 11], 8.0, "W laboratorium komisji badania wypadków specjaliści wyjmują płytkę z pamięcią, czyszczą ją i podłączają do czytnika. Z danych odtwarzają lot sekunda po sekundzie, a z nagrania – rozmowy w kokpicie. Tak ustala się przyczynę wypadku, a potem zmienia przepisy i procedury, żeby się nie powtórzył."),
            ];
            S
        }
    }
}

/* ---------------------------------------------------------------- miejsca w samolocie */

/// Rejestrator danych i rozmów – nad sufitem kabiny, tuż przed tylną grodzią ciśnieniową (za przedziałem
/// odpoczynku personelu).
pub const FDR_P: Vec3 = Vec3::new(23.45, 1.42, 0.2);
pub const CVR_P: Vec3 = Vec3::new(24.2, 1.42, 0.2);
/// Nadajnik ELT w grzbiecie nad drzwiami 4 (za przedziałem odpoczynku personelu, nad kanałem klimatyzacji).
pub const ELT_X: f32 = 23.7;
/// Jednostka zbierająca dane (przedział awioniki) i mikrofon kokpitu.
pub const DAU_P: Vec3 = Vec3::new(-28.3, -2.0, 0.55);
pub const MIC_P: Vec3 = Vec3::new(-33.35 + a350::FWD, 0.92, 0.0);

pub fn elt_ant() -> Vec3 {
    a350::fus_pt(ELT_X, 0.0, 0.0)
}
pub fn elt_p() -> Vec3 {
    elt_ant() - Vec3::Y * 0.32
}
/// Stół obok ogona (lewa burta) i blat.
pub fn table() -> Vec3 {
    Vec3::new(22.8, GROUND, 5.4)
}
pub fn top() -> f32 {
    GROUND + 0.86
}
pub fn bench() -> Vec3 {
    Vec3::new(22.65, top(), 5.4)
}
pub fn test_p() -> Vec3 {
    Vec3::new(22.85, top(), 5.4)
}
fn pitot() -> Vec3 {
    a350::fus_pt(-33.6 + a350::FWD, 1.45, 0.04)
}
fn statics() -> Vec3 {
    a350::fus_pt(-31.0, 1.7, 0.03)
}

fn aft_run(end: Vec3) -> Vec<Vec3> {
    vec![DAU_P, Vec3::new(-26.5, -1.45, 0.9), Vec3::new(18.5, -1.45, 0.9), Vec3::new(21.2, 0.2, 1.1), Vec3::new(23.0, 1.3, 0.75), end]
}

/// Przewody: dane z czujników do jednostki zbierającej, dane i dźwięk do rejestratorów.
pub fn sensor_paths() -> Vec<Vec<Vec3>> {
    let e = a350::engine_origin();
    let ail = a350::wing_pt(27.0, 0.9, true);
    let elev = a350::htp_pt(5.0, 0.88);
    let rud = a350::vtp_pt(6.5, 0.88);
    vec![
        vec![pitot(), Vec3::new(-33.5 + a350::FWD, -1.8, 0.9), Vec3::new(-29.6, -2.0, 0.6), DAU_P],
        vec![statics(), Vec3::new(-30.2, -2.0, 0.6), DAU_P],
        vec![e, e + Vec3::new(1.2, 1.6, 0.0), Vec3::new(-4.0, -1.4, 2.2), Vec3::new(-24.0, -1.9, 0.6), DAU_P],
        vec![ail, Vec3::new(ail.x - 5.0, ail.y - 0.3, ail.z * 0.55), Vec3::new(-2.0, -1.3, 2.6), Vec3::new(-24.0, -1.9, 0.6), DAU_P],
        vec![elev, Vec3::new(28.0, 0.9, 0.4), Vec3::new(19.0, -1.45, 0.8), Vec3::new(-24.0, -1.9, 0.6), DAU_P],
        vec![rud, Vec3::new(29.0, 1.6, 0.2), Vec3::new(19.2, -1.4, 0.7), Vec3::new(-24.0, -1.85, 0.5), DAU_P],
    ]
}
pub fn sensors() -> Vec<Vec3> {
    sensor_paths().iter().map(|p| p[0]).collect()
}
pub fn fdr_path() -> Vec<Vec3> {
    aft_run(FDR_P)
}
pub fn cvr_path() -> Vec<Vec3> {
    aft_run(CVR_P)
}
pub fn mic_path() -> Vec<Vec3> {
    vec![MIC_P, Vec3::new(-32.6 + a350::FWD, 0.4, 0.7), Vec3::new(-30.2, -1.2, 0.7), DAU_P]
}
pub fn to_bench_path() -> Vec<Vec3> {
    let b = bench();
    vec![FDR_P, Vec3::new(FDR_P.x - 0.1, -1.6, 1.6), Vec3::new(b.x - 0.1, top() + 0.6, b.z - 0.4), b + Vec3::Y * 0.15]
}

/// Tryb lotu (podwozie schowane, bez płyty lotniska).
pub fn flight(m: RecMode) -> bool {
    matches!(m, RecMode::Data | RecMode::Voice | RecMode::Search)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub stage: i32,
    pub sensors: bool,
    pub to_dau: bool,
    pub to_fdr: bool,
    pub mic: bool,
    pub to_cvr: bool,
    pub fdr_glow: f32,
    pub cvr_glow: f32,
    /// 1 – sygnał śledzenia w locie, 2 – sygnał ELT do satelitów.
    pub elt: u8,
    pub ping: bool,
    pub bench: f32,
    pub lid: f32,
    pub csmu: f32,
    pub explode: f32,
    pub ulb: f32,
    pub turn: f32,
    /// Próba (−1 – brak, 0–5) i postęp próby.
    pub test: i32,
    pub test_p: f32,
    pub soot: f32,
}

pub fn state(m: RecMode, t: f32) -> State {
    let stg = stages(m);
    let s = story::stage_at(stg, t);
    let p = |i: usize| story::in_stage(stg, t, i);
    let done = |i: i32| s > i || s >= stg.len() as i32;
    let mut o = State { stage: s, test: -1, ..Default::default() };
    match m {
        RecMode::Home => {
            o.fdr_glow = 0.6;
            o.cvr_glow = 0.6;
        }
        RecMode::Data => {
            o.sensors = s >= 0;
            o.to_dau = s >= 1;
            o.to_fdr = s >= 2;
            o.fdr_glow = if s >= 3 { 1.0 } else if s >= 2 { 0.6 } else { 0.3 };
            o.cvr_glow = 0.25;
        }
        RecMode::Voice => {
            o.mic = s >= 0;
            o.to_cvr = s >= 2;
            o.cvr_glow = if s >= 3 { 1.0 } else if s >= 2 { 0.6 } else { 0.3 };
            o.fdr_glow = 0.25;
        }
        RecMode::Search => {
            o.elt = match s {
                0 => 1,
                1 => 2,
                _ => 0,
            };
            o.ping = (2..=4).contains(&s);
            o.fdr_glow = if s >= 2 { 0.8 } else { 0.4 };
            o.cvr_glow = o.fdr_glow;
        }
        RecMode::Build => {
            o.fdr_glow = if s <= 0 { 0.9 * (1.0 - sm(p(0) * 2.0 - 0.6)) } else { 0.0 };
            o.cvr_glow = 0.25;
            o.bench = if t < 0.0 { 0.0 } else { sm((t - 1.2) / 2.5) };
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
            o.ulb = if s == 4 { 1.0 } else { 0.0 };
            o.turn = if s == 5 || done(5) { sm(p(5) * 1.4) } else { 0.0 };
        }
        RecMode::Tests => {
            o.bench = 1.0;
            o.test = if s < 0 { -1 } else { s.min(5) };
            o.test_p = if (0..6).contains(&s) { p(s as usize) } else { 1.0 };
            o.soot = if s == 3 { sm(p(3) * 1.3) } else if s > 3 { 1.0 } else { 0.0 };
            o.explode = if s >= 5 { sm((p(5) - 0.15) * 2.5) } else { 0.0 };
        }
    }
    o
}

/// Ujęcia kamery etapów.
pub fn views(m: RecMode) -> Vec<(Vec3, Vec3)> {
    let v = |a: [f32; 3], b: [f32; 3]| (Vec3::from_array(a), Vec3::from_array(b));
    let b = bench();
    let tp = test_p();
    let t0 = top();
    let bench_cam = |dx: f32, dy: f32, dz: f32, tx: f32, ty: f32| (Vec3::new(b.x + dx, t0 + dy, b.z + dz), Vec3::new(b.x + tx, t0 + ty, b.z));
    let test_cam = |dx: f32, dy: f32, dz: f32, ty: f32| (Vec3::new(tp.x + 1.7 * dx, t0 + ty + 1.7 * (dy - ty), tp.z + 1.7 * dz), Vec3::new(tp.x - 0.05, t0 + ty, tp.z));
    let tail = v([27.6, 2.8, 5.8], [22.9, 1.3, 0.2]);
    match m {
        RecMode::Home => vec![],
        RecMode::Data => vec![v([-30.0, 12.0, 44.0], [-4.0, -1.0, 5.0]), v([-22.5, 0.5, 8.0], [-28.3, -2.0, 0.4]), v([8.0, 14.0, 40.0], [2.0, -0.5, 0.0]), tail, v([30.0, 5.0, 12.0], [21.0, 0.8, 0.0])],
        RecMode::Voice => vec![v([-21.5, 4.6, 12.5], [-31.4, 0.2, 0.0]), v([-19.5, 2.2, 13.5], [-30.0, 0.0, 0.0]), v([6.0, 14.0, 40.0], [-4.0, -0.5, 0.0]), tail, v([-19.5, 2.2, 13.5], [-30.0, 0.0, 0.0])],
        RecMode::Build => vec![
            (Vec3::new(b.x + 3.4, t0 + 1.5, b.z + 5.0), Vec3::new(b.x - 0.6, t0 + 1.3, b.z - 2.2)),
            bench_cam(0.55, 0.55, 0.75, -0.08, 0.1),
            bench_cam(0.85, 0.35, 0.55, 0.12, 0.1),
            bench_cam(0.55, 0.4, 0.75, -0.38, 0.12),
            bench_cam(0.65, 0.25, 0.5, -0.25, 0.1),
            bench_cam(-0.45, 0.45, 0.85, 0.0, 0.08),
        ],
        RecMode::Tests => vec![test_cam(-0.25, 0.35, 0.75, 0.1), test_cam(0.35, 0.55, 0.8, 0.25), test_cam(0.45, 0.4, 0.7, 0.15), test_cam(0.4, 0.35, 0.7, 0.12), test_cam(0.4, 0.4, 0.75, 0.2), test_cam(0.55, 0.35, 0.6, 0.08)],
        RecMode::Search => vec![v([4.0, 16.0, 42.0], [8.0, 0.0, 0.0]), v([32.0, 9.0, 16.0], [20.0, 2.5, 0.0]), v([27.5, 3.4, 7.5], [22.9, 1.4, 0.2])],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_opens_and_explodes() {
        let s = state(RecMode::Build, story::start(stages(RecMode::Build), 3) + 6.0);
        assert!(s.explode > 0.9 && s.csmu > 0.5);
        let s = state(RecMode::Tests, 2.0);
        assert_eq!(s.test, 0);
    }
}
