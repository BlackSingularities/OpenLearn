//! Kadłub od środka: przebiegi zakładek modułu „Kadłub i kabina” – droga powietrza klimatyzacji, dekompresja,
//! woda i toalety, załadunek ładowni i pożar w ładowni (etapy, ujęcia kamery, przewody z kierunkiem).

use glam::Vec3;

use crate::cy::CARGO_X;
use crate::model::a350;
use crate::model::cabin::{WASTE_X, WATER_X};
use crate::story::{st, Stage};

const D: [f32; 4] = a350::PAX_DOORS;
/// Butle gaśnicze ładowni: pod podłogą tuż za ładownią przednią, przed centropłatem.
pub const FIRE_BOTTLES_X: f32 = -7.0;
/// Butle gaśnicze stoją obok siebie po prawej stronie (od kamery): butla 1 bliżej burty.
pub const FIRE_BOTTLES_Z: [f32; 2] = [-1.25, -0.7];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FusMode {
    Press,
    Decomp,
    Water,
    Cargo,
    Fire,
}

pub fn stages(m: FusMode) -> &'static [Stage] {
    match m {
        FusMode::Press => {
            const S: &[Stage] = &[
                st("Upust z silnika", [255, 90, 31], 7.0, "Powietrze do kabiny pochodzi ze sprężarki silnika. Pierścieniowe kanały zbierają je z jednego z dwóch miejsc: zwykle ze środka sprężarki (ok. 300 °C), a gdy silnik pracuje słabo i ciśnienie jest tam za niskie – z jej końca (do ok. 500 °C). W pylonie gorące powietrze przechodzi przez chłodnicę owiewaną zimnym powietrzem z wentylatora i ochładza się do ok. 200 °C. Dalej rura biegnie wzdłuż przedniej krawędzi skrzydła do kadłuba."),
                st("Pakiety klimatyzacji", [226, 232, 240], 7.0, "Pod kadłubem, w osłonie między skrzydłami, pracują dwa urządzenia klimatyzacyjne – tzw. pakiety. Gorące powietrze oddaje ciepło w chłodnicach, przez które płynie powietrze z zewnątrz. Potem rozpręża się w małej turbinie, a rozprężający się gaz mocno się ochładza – tak samo jak spray, który robi się zimny, gdy się go używa. Z pakietu wychodzi osuszone powietrze o temperaturze kilku stopni."),
                st("Mieszalnik i recyrkulacja", [167, 139, 250], 7.0, "Pod podłogą stoi mieszalnik. Zimne, świeże powietrze z pakietów miesza się tu mniej więcej pół na pół z powietrzem z kabiny, które przeszło przez filtry HEPA – takie jak w szpitalach, zatrzymujące m.in. bakterie i wirusy. Dzięki temu pakiety mogą brać z silników mniej powietrza, a samolot spala mniej paliwa."),
                st("Nawiew i temperatura w strefach", [34, 211, 238], 7.0, "Z mieszalnika powietrze płynie rurami w bokach kadłuba w górę, do głównego kanału nad sufitem. Kabina jest podzielona na strefy i w każdej można ustawić inną temperaturę. Pakiety dają powietrze dla najchłodniejszej strefy, a do pozostałych zawory dodają odrobinę gorącego powietrza prosto z silnika."),
                st("Kabina", [224, 242, 254], 7.0, "Nawiewy nad schowkami wdmuchują powietrze, które opada wzdłuż ścian, płynie obok pasażerów i uchodzi kratkami przy podłodze. Powietrze płynie w poprzek kabiny, a nie wzdłuż niej, więc mniej przenosi się między rzędami. Całe powietrze w kabinie wymienia się co 2–3 minuty."),
                st("Zawór wylotowy i ciśnienie", [148, 163, 184], 7.0, "Spod podłogi część powietrza wraca do mieszalnika, a reszta płynie do zaworu wylotowego w spodzie kadłuba za skrzydłem. Automat przymyka go albo otwiera. Do kabiny przez cały czas wpływa mniej więcej tyle samo powietrza, więc im bardziej zawór jest przymknięty, tym wyższe ciśnienie w środku. W przelocie na wysokości ok. 12 km w kabinie jest ciśnienie jak na ok. 1800 m."),
            ];
            S
        }
        FusMode::Decomp => {
            const S: &[Stage] = &[
                st("Przelot na 12,5 km", [34, 197, 94], 5.0, "Samolot leci wysoko, a w kabinie ciśnienie jest jak na wysokości ok. 1800 m. Wszystko jest normalnie."),
                st("Dekompresja", [239, 68, 68], 3.0, "Kabina nagle traci szczelność. Powietrze ucieka w ułamku sekundy, gwałtownie się ochładza, a para wodna zamienia się w mgłę. Robi się zimno, w uszach trzaska."),
                st("Maski tlenowe", [250, 204, 21], 3.0, "Gdy ciśnienie w kabinie spada do takiego, jak na ok. 4 km, z paneli nad fotelami same wypadają maski tlenowe. Pociągnięcie maski uruchamia generator tlenu na ok. 12–15 minut. Najpierw maska dla siebie, potem dla dziecka."),
                st("Zniżanie awaryjne", [245, 158, 11], 32.0, "Piloci zakładają maski i od razu sprowadzają samolot na ok. 3 km, gdzie da się normalnie oddychać. Tutaj trwa to kilkadziesiąt sekund, w rzeczywistości ok. 4–5 minut."),
                st("Bezpieczna wysokość", [56, 189, 248], 8.0, "Samolot leci na ok. 3 km. Można oddychać bez masek, a załoga kieruje się na najbliższe lotnisko."),
            ];
            S
        }
        FusMode::Water => {
            const S: &[Stage] = &[
                st("Napełnianie na ziemi", [96, 165, 250], 8.0, "Przed lotem pod tylną część samolotu podjeżdża cysterna z wodą pitną i podłącza wąż do panelu w spodzie kadłuba. Woda płynie do dwóch zbiorników pod podłogą (razem ok. 1100 litrów). Na krótkie loty nalewa się mniej – każdy litr to dodatkowy ciężar, a więc więcej spalonego paliwa."),
                st("Zbiorniki pod ciśnieniem", [165, 180, 252], 8.0, "W samolocie nie ma pompy do wody. Nad wodą w zbiornikach jest sprężone powietrze i to ono wypycha wodę do rur – tak jak w syfonie do wody gazowanej. Rury są owinięte izolacją, a miejscami podgrzewane, żeby woda nie zamarzła."),
                st("Do kuchni i umywalek", [56, 189, 248], 8.0, "Główna rura biegnie pod podłogą wzdłuż całej kabiny. Przy każdych drzwiach odchodzą od niej rurki w górę – do kuchni (kawa, herbata, piekarniki) i do umywalek w toaletach."),
                st("Podgrzewacz i szara woda", [245, 158, 11], 8.0, "Pod każdą umywalką mały podgrzewacz daje ciepłą wodę. Zużyta woda z umywalek i zlewów (tzw. szara woda) nie wraca do zbiornika – spływa rurą do masztu pod kadłubem. Maszt jest podgrzewany, więc woda nie zamarza, tylko rozpyla się w powietrzu z dala od samolotu."),
                st("Toaleta podciśnieniowa", [161, 98, 7], 8.0, "Po naciśnięciu przycisku na chwilę otwiera się zawór pod muszlą. Zbiornik ścieków jest połączony z powietrzem na zewnątrz, gdzie w locie ciśnienie jest kilka razy niższe niż w kabinie. Ta różnica zasysa zawartość z prędkością ponad 100 km/h. Spłukanie zużywa tylko ok. 0,2 litra wody."),
                st("Zbiorniki ścieków i obsługa", [120, 113, 108], 8.0, "Ścieki trafiają do zbiorników z tyłu samolotu. Na ziemi i nisko, gdy różnica ciśnień jest za mała, pracuje dodatkowa pompa, która wytwarza podciśnienie. Po locie zbiorniki opróżnia na ziemi specjalny pojazd przez zawór z tyłu kadłuba – nigdy w powietrzu."),
            ];
            S
        }
        FusMode::Cargo => {
            const S: &[Stage] = &[
                st("Drzwi ładowni", [56, 189, 248], 5.0, "Drzwi ładowni w prawym boku kadłuba otwierają się do góry. Przy każdych stoi podnośnik: przedni pomost podjeżdża do progu drzwi i trzyma jego wysokość, a tylna platforma czeka na dole na kontener."),
                st("Kontenery LD3", [167, 139, 250], 6.0, "Bagaż i ładunek jadą w kontenerach LD3, które z jednej strony są ścięte, żeby pasowały do zaokrąglonego kadłuba. Przywozi je mały ciągnik z pociągiem czterech wózków. Kontener zsuwa się z wózka na platformę, a ciągnik podsuwa następny wózek."),
                st("Ładownia przednia", [245, 158, 11], 16.0, "Platforma unosi kontener do progu, kontener przejeżdża przez pomost i drzwi, a potem jedzie po rolkach w podłodze na swoje miejsce, gdzie blokują go zaczepy. Ładownię zapełnia się od jej końca: najpierw miejsca najdalej od drzwi. Gdy pociąg jest pusty, odjeżdża, a podjeżdża następny."),
                st("Ładownia tylna", [34, 197, 94], 14.0, "W tym samym czasie przy drugich drzwiach, za wnęką podwozia, zapełnia się tylna ładownia. Każdy kontener ma swoje miejsce w planie załadunku – obsługa sprawdza numer kontenera, zanim go zablokuje."),
                st("Środek ciężkości", [239, 68, 68], 8.0, "Pomosty zjeżdżają, drzwi się zamykają i ryglują, a ciągniki odjeżdżają z pustymi wózkami. Od tego, jak ciężar rozłoży się między przodem a tyłem, zależy środek ciężkości samolotu – gdyby był za daleko z przodu albo z tyłu, samolotem trudno byłoby sterować."),
            ];
            S
        }
        FusMode::Fire => {
            const S: &[Stage] = &[
                st("Zarzewie", [249, 115, 22], 8.0, "W jednym z kontenerów w przedniej ładowni zaczyna się tlić bagaż – np. uszkodzona bateria w walizce. Ładownia jest zamknięta i nikt jej nie widzi, a w samolocie przy pożarze liczą się minuty. Dlatego ładownie mają własną, samoczynną ochronę."),
                st("Wykrycie dymu", [239, 68, 68], 8.0, "W suficie ładowni są czujniki dymu – wentylatory przepuszczają przez nie próbki powietrza. Gdy dwa niezależne czujniki wyczują dym, w kokpicie zapala się czerwona lampka alarmu, rozlega się dzwonek, a ekran ECAM pokazuje komunikat o dymie w ładowni i listę czynności."),
                st("Odcięcie wentylacji", [148, 163, 184], 8.0, "Zawory odcinają wentylację ładowni, a wentylator i ogrzewanie się wyłączają. Ładownia staje się szczelna: ogień nie dostaje świeżego tlenu, a dym nie przedostaje się do kabiny. Ściany ładowni są ognioodporne i wytrzymują płomień."),
                st("Wyładowanie gaśnicze", [226, 232, 240], 8.0, "Pilot naciska przycisk i pierwsza butla w ułamku sekundy wyrzuca gaz gaśniczy przez dysze w suficie. Gaz wypełnia całą ładownię i przerywa spalanie. W takim stężeniu nie szkodzi ludziom i nie zostawia osadu."),
                st("Utrzymanie stężenia", [165, 180, 252], 8.0, "Gaz powoli ucieka z ładowni, a tlący się bagaż mógłby znowu się zapalić. Dlatego druga butla dopuszcza gaz małym strumieniem przez wiele godzin. Od tego zapasu zależy, jak daleko od lotniska samolot może latać, np. nad oceanem."),
                st("Lądowanie na najbliższym lotnisku", [34, 197, 94], 8.0, "Gaz tłumi pożar, ale go całkiem nie gasi. Dlatego załoga od razu leci na najbliższe odpowiednie lotnisko. Po lądowaniu ładownię otwiera dopiero straż pożarna z kamerą termowizyjną – świeże powietrze mogłoby na nowo rozpalić ogień."),
            ];
            S
        }
    }
}

pub fn views(m: FusMode) -> Vec<(Vec3, Vec3)> {
    let v = |a: [f32; 3], b: [f32; 3]| (Vec3::from_array(a), Vec3::from_array(b));
    let e = a350::engine_origin();
    match m {
        FusMode::Press => vec![
            (e + Vec3::new(2.0, 3.0, -12.0), e + Vec3::new(0.0, 0.5, -3.0)),
            v([-12.0, -6.5, -9.0], [-6.2, -3.6, 0.8]),
            v([-14.0, -2.0, -7.5], [-8.5, -2.4, 0.6]),
            v([-15.0, 15.0, -24.0], [-6.0, -1.2, 3.0]),
            v([-4.0, 3.0, -12.0], [-6.0, 0.0, 1.5]),
            v([10.0, -4.0, -12.0], [16.0, -2.4, 0.5]),
        ],
        FusMode::Decomp => vec![],
        FusMode::Water => vec![
            v([WATER_X - 4.0, -6.8, -6.5], [WATER_X + 0.4, -2.4, -0.3]),
            v([WATER_X - 4.0, -0.9, -5.2], [WATER_X, -1.8, 0.1]),
            v([-12.0, 3.2, -13.5], [-6.0, -0.6, 1.0]),
            v([D[1] + 5.0, 0.6, -5.2], [D[1] + 1.35, -0.9, 1.2]),
            v([D[2] - 1.4, 1.6, -8.5], [D[2] + 2.6, -1.0, 1.0]),
            v([WASTE_X - 3.5, -5.2, -6.5], [WASTE_X + 0.3, -2.2, 0.3]),
        ],
        FusMode::Cargo => vec![
            // drzwi i podnośniki – z zewnątrz, od prawej burty
            v([CARGO_X[0] + 7.0, -0.6, -15.0], [CARGO_X[0] + 0.5, -2.6, -4.5]),
            // pociąg wózków dojeżdża do podnośnika
            v([CARGO_X[0] + 15.0, 3.5, -28.0], [CARGO_X[0] + 1.0, -3.6, -8.0]),
            // od środka ładowni: kontenery wjeżdżają przez drzwi
            v([CARGO_X[0] + 5.2, 0.0, 16.0], [CARGO_X[0] + 1.2, -2.4, 0.0]),
            v([CARGO_X[1] + 1.4, 0.0, 16.0], [CARGO_X[1] - 2.6, -2.4, 0.0]),
            v([-6.0, 6.0, 48.0], [-4.0, -2.4, 0.0]),
        ],
        FusMode::Fire => vec![
            // tlący się kontener stoi w bliższym rzędzie (prawa burta)
            v([-13.2, -1.7, -5.8], [-16.7, -2.3, -1.4]),
            v([-13.6, -1.1, -5.4], [-17.0, -1.7, -1.6]),
            v([-18.5, -0.3, -6.8], [-16.0, -1.9, -0.8]),
            v([-2.5, -0.6, -6.5], [-9.5, -2.2, -0.6]),
            v([-14.0, -0.9, -5.8], [-17.0, -2.1, -1.2]),
            v([-32.0, 8.0, -30.0], [-8.0, -1.0, 0.0]),
        ],
    }
}

/// Przewody etapu: (etap, punkty, kolor).
pub fn flows(m: FusMode) -> Vec<(usize, Vec<Vec3>, [u8; 3])> {
    let e = a350::engine_origin();
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let mut out = Vec::new();
    match m {
        FusMode::Press => {
            out.push((0, vec![e + v(0.3, 0.6, 0.0), e + v(0.6, 1.4, 0.0), e + v(0.6, 2.2, 0.0), v(-4.6, -1.35, 6.0), v(-5.2, -1.6, 3.0), v(-6.4, -3.2, 1.4)], [255, 90, 31]));
            out.push((1, vec![v(-7.6, -4.6, 1.6), v(-6.8, -3.7, 1.4), v(-5.0, -3.6, 1.3), v(-3.4, -4.3, 1.6)], [226, 232, 240]));
            out.push((2, vec![v(-6.2, -3.3, 1.2), v(-8.0, -2.9, 0.8), v(-9.2, -2.5, 0.3)], [56, 189, 248]));
            out.push((2, vec![v(-12.0, -1.0, 2.3), v(-11.2, -1.7, 1.6), v(-9.6, -2.3, 0.6)], [167, 139, 250]));
            out.push((3, vec![v(-9.2, -2.5, 0.3), v(-9.0, -1.6, 2.4), v(-9.0, 1.2, 2.5), v(-9.0, 2.18, 0.3)], [34, 211, 238]));
            out.push((3, vec![v(-27.0, 2.18, 0.3), v(22.0, 2.18, 0.3)], [34, 211, 238]));
            for k in 0..10 {
                let x = -22.0 + k as f32 * 4.6;
                // obie burty: nawiew nad schowkami, opadanie wzdłuż okien, kratki wywiewne przy podłodze
                for s in [1.0f32, -1.0] {
                    out.push((4, vec![v(x, 1.7, 2.2 * s), v(x, 0.6, 2.45 * s), v(x, -0.7, 2.4 * s), v(x, -1.0, 2.2 * s)], [224, 242, 254]));
                }
            }
            out.push((5, vec![v(-2.0, -1.4, 2.2), v(8.0, -1.5, 2.0), v(15.0, -2.4, 1.0), v(18.7, -3.0, -0.6)], [148, 163, 184]));
        }
        FusMode::Water => {
            let w = WATER_X;
            let port = crate::cy::belly_port(w + 0.8);
            out.push((0, vec![v(port.x, port.y - 0.4, 0.6), v(port.x, port.y, 0.6), v(w + 0.6, -1.75, 0.3)], [96, 165, 250]));
            out.push((1, vec![v(w - 0.6, -1.75, -0.55), v(w + 0.6, -1.75, -0.55), v(w + 0.6, -1.75, 0.55), v(w - 0.6, -1.75, 0.55)], [165, 180, 252]));
            out.push((2, vec![v(w - 0.75, -1.3, 0.8), v(D[0] + 1.0, -1.3, 0.8)], [56, 189, 248]));
            for d in D {
                out.push((2, vec![v(d - 1.1, -1.3, 0.8), v(d - 1.1, -0.2, 1.2)], [56, 189, 248]));
            }
            // szara woda z umywalki za drzwiami 2 do przedniego masztu odpływowego
            let mast = -19.5 - a350::PF;
            out.push((3, vec![v(D[1] + 1.35, -0.4, 1.2), v(D[1] + 1.0, -1.4, 0.8), v(mast + 0.3, -1.4, 0.6), v(mast, -3.6, 0.6), v(mast, -4.3, 0.6)], [245, 158, 11]));
            out.push((4, vec![v(D[2] - 1.5, -0.2, 1.1), v(D[2] - 1.5, -1.5, 0.6), v(WASTE_X - 2.0, -1.5, 0.4), v(WASTE_X - 0.5, -1.85, 0.4)], [161, 98, 7]));
            let lav = crate::cy::belly_port(WASTE_X + 0.7);
            out.push((5, vec![v(WASTE_X, -2.2, 0.0), v(lav.x, lav.y + 0.2, -0.3), v(lav.x, lav.y - 0.5, -0.6)], [120, 113, 108]));
            // odpowietrzenie zbiorników ścieków za burtę – to przez nie w locie działa podciśnienie
            let vent = crate::cy::belly_port(WASTE_X + 2.6);
            out.push((5, vec![v(WASTE_X + 0.4, -1.3, 0.6), v(WASTE_X + 1.6, -1.6, 0.9), v(vent.x, vent.y + 0.3, 0.6), v(vent.x, vent.y - 0.3, 0.6)], [203, 213, 225]));
        }
        FusMode::Fire => {
            let [z1, z2] = FIRE_BOTTLES_Z;
            out.push((3, vec![v(FIRE_BOTTLES_X, -2.15, z1), v(FIRE_BOTTLES_X - 0.4, -1.35, z1), v(-26.0, -1.35, -1.6)], [226, 232, 240]));
            out.push((4, vec![v(FIRE_BOTTLES_X, -2.15, z2), v(FIRE_BOTTLES_X - 0.4, -1.4, z2), v(-26.0, -1.4, -1.2)], [165, 180, 252]));
        }
        FusMode::Decomp | FusMode::Cargo => {}
    }
    out
}

fn smooth(x: f32) -> f32 {
    let u = x.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Dekompresja w chwili `t`: wysokość lotu i kabiny (ft), ΔP (psi), mgła 0–1, maski 0–1, V/S kabiny.
#[derive(Clone, Copy, Debug, Default)]
pub struct Decomp {
    pub alt: f32,
    pub cab: f32,
    pub dp: f32,
    pub fog: f32,
    pub masks: f32,
    pub cab_vs: f32,
}

fn p_isa(h: f32) -> f32 {
    14.696 * (1.0 - 6.8756e-6 * h).max(0.0).powf(5.2559)
}

pub fn decomp(t: f32) -> Decomp {
    let (crz, cab_max, rup, tau, low) = (41000.0f32, 6000.0f32, 5.0f32, 0.8f32, 10000.0f32);
    let des0 = rup + 6.0;
    let des1 = des0 + 32.0;
    let alt = if t < des0 { crz } else { low + (crz - low) * (1.0 - smooth((t - des0) / (des1 - des0))) };
    let u = t - rup;
    let cab = if u < 0.0 { cab_max } else { cab_max + (alt - cab_max) * (1.0 - (-u / tau).exp()) };
    let dp = (p_isa(cab) - p_isa(alt)).clamp(0.0, 8.6);
    let fog = if u < 0.0 { 0.0 } else { smooth(u / 0.3) * (1.0 - smooth((u - 1.5) / 5.0)) };
    let d_mask = rup + tau * (1.0 / (1.0 - (14000.0 - cab_max) / (crz - cab_max))).ln() + 0.3;
    let masks = if t < d_mask { 0.0 } else { ((t - d_mask) / 0.7).clamp(0.0, 1.0) };
    let vs = if u < 0.0 { 0.0 } else if u < 4.0 * tau { (alt - cab_max) / tau * (-u / tau).exp() * 60.0 } else if t > des0 && t < des1 { -6000.0 } else { 0.0 };
    Decomp { alt, cab, dp, fog, masks, cab_vs: vs.clamp(-9999.0, 9999.0) }
}

/// Ciśnienie w kabinie w locie pokazowym: wysokość lotu i kabiny (ft), ΔP (psi), V/S kabiny (ft/min),
/// otwarcie zaworu wylotowego 0–1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Press {
    pub alt: f32,
    pub cab: f32,
    pub dp: f32,
    pub cab_vs: f32,
    pub valve: f32,
}

/// Wysokość przelotu i kabiny w przelocie (ft).
const CRZ: f32 = 41000.0;
const CAB_MAX: f32 = 6000.0;

/// Różnica ciśnień kabina – zewnątrz (psi) na wysokości lotu `h` (ft), przy zwykłym programie kabiny.
pub fn cabin_dp(h: f32) -> f32 {
    let cab = (h / CRZ).clamp(0.0, 1.0) * CAB_MAX;
    (p_isa(cab) - p_isa(h)).clamp(0.0, 8.6)
}

/// Długość lotu pokazowego zakładki o ciśnieniu (s) – tyle, ile trwają jej etapy.
pub fn press_total() -> f32 {
    stages(FusMode::Press).iter().map(|s| s.dur).sum()
}

/// Lot pokazowy: wznoszenie przez pierwsze 3/8, przelot, zniżanie przez ostatnie 3/8 (`t` < 0 – przelot).
pub fn press(t: f32) -> Press {
    let total = press_total();
    let (c0, c1) = (total * 0.375, total * 0.625);
    let t = if t < 0.0 { total * 0.5 } else { t.min(total) };
    let (alt, climb) = if t < c0 {
        (CRZ * smooth(t / c0), 1.0)
    } else if t < c1 {
        (CRZ, 0.0)
    } else {
        (CRZ * (1.0 - smooth((t - c1) / (total - c1))), -1.0)
    };
    let k = alt / CRZ;
    let cab = k * CAB_MAX;
    // kabina wznosi się spokojnie (ok. 500 ft/min), zniża jeszcze łagodniej – uszy nie bolą
    let cab_vs = if climb > 0.0 && t < c0 * 0.97 { 500.0 } else if climb < 0.0 && t < total * 0.98 { -350.0 } else { 0.0 };
    // na ziemi zawór otwarty na oścież, w przelocie przymknięty – sterownik ciągle nim lekko porusza
    let valve = 1.0 + (0.16 + 0.05 * (t * 0.9).sin() - 1.0) * smooth(k * 3.0);
    Press { alt, cab, dp: cabin_dp(alt), cab_vs, valve }
}

/// Stężenie gazu gaśniczego w ładowni (%) w chwili `t` zakładki o pożarze: wyrzut z pierwszej butli
/// na początku etapu 4, potem gaz ucieka, a druga butla trzyma stężenie powyżej 3%.
pub fn agent(t: f32) -> f32 {
    let s = stages(FusMode::Fire);
    let dis: f32 = s.iter().take(3).map(|s| s.dur).sum::<f32>() + 0.3;
    let meter: f32 = s.iter().take(4).map(|s| s.dur).sum();
    if t < dis {
        return 0.0;
    }
    let u = t - dis;
    if u < 1.2 {
        return 5.8 * smooth(u / 1.2);
    }
    let fall = 5.8 - (u - 1.2) * 0.32;
    if t < meter {
        fall.max(2.6)
    } else {
        // dozowanie: stężenie łagodnie wraca nad 3,5% i tak zostaje
        let m = smooth((t - meter) / 3.0);
        fall.max(2.6) * (1.0 - m) + (3.6 + 0.15 * ((t - meter) * 0.8).sin()) * m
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

/// Załadunek: chwila `t` zakładki (−1 – przed startem) → czas załadunku w scenie obsługi naziemnej
/// (`cy::cargo_door`, `cy::can_pose`). Otwarcie drzwi i pierwszy kontener w prawdziwym tempie, właściwy
/// załadunek obu ładowni naraz przyspieszony, na końcu zamknięcie drzwi i odjazd ciągników.
pub fn cargo_t(t: f32) -> f32 {
    if t < 0.0 {
        return 0.0;
    }
    let d: Vec<f32> = stages(FusMode::Cargo).iter().map(|s| s.dur).collect();
    let (s1, s2) = (d[0], d[0] + d[1]);
    let s4 = s2 + d[2] + d[3];
    let (c1, c2, c4) = (crate::cy::CARGO_T0, crate::cy::CARGO_T0 + d[1], crate::cy::cargo_end());
    if t < s1 {
        c1 * t / s1
    } else if t < s2 {
        c1 + (t - s1)
    } else if t < s4 {
        c2 + (c4 - c2) * (t - s2) / (s4 - s2)
    } else {
        c4 + (t - s4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decompression_drops_masks() {
        let d = decomp(10.0);
        assert!(d.masks > 0.9 && d.cab > 14000.0);
        assert!(decomp(2.0).masks == 0.0);
    }
}
