//! Drzwi pasażerskie (jak w dawnej wersji): przebiegi etapami – otwieranie drzwi korkowych, uzbrajanie
//! zjeżdżalni, otwarcie awaryjne z napełnieniem zjeżdżalni, ewakuacja w 90 sekund i drzwi w locie (ciśnienie).
//! Stan każdych drzwi w chwili t: otwarcie, dźwignie, drążek zjeżdżalni, kontrolka, napełnienie zjeżdżalni.

use glam::Vec3;

use crate::model::a350::{GROUND, PAX_DOORS};
use crate::story::{in_stage, st, start, Stage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoorMode {
    Open,
    Arm,
    Slide,
    Evac,
    Press,
}

/// Stan drzwi: otwarcie (0–1), dźwignia otwierania, dźwignia uzbrajania, drążek w uchwytach podłogi,
/// kontrolka SLIDE ARMED, ostrzeżenie o ciśnieniu, napełnienie zjeżdżalni (0–1), siłownik awaryjny.
#[derive(Clone, Copy, Debug, Default)]
pub struct DS {
    pub u: f32,
    pub handle: f32,
    pub lever: f32,
    pub girt: f32,
    pub ind: bool,
    pub press: bool,
    pub k: f32,
    pub actuator: bool,
}

const OPEN: &[Stage] = &[
    st("Zamknięte i zablokowane", [148, 163, 184], 4.0, "Drzwi działają jak korek: są większe od otworu i od środka dociśnięte do metalowych ograniczników w ramie. To ograniczniki – kilkanaście par na krawędziach drzwi i ramy – trzymają drzwi, gdy w kabinie jest ciśnienie."),
    st("Dźwignia w górę", [245, 158, 11], 3.5, "Członek załogi podnosi dźwignię otwierania. Zwalnia ona zamki, a mechanizm przygotowuje drzwi do uniesienia. Gdy w kabinie jest jeszcze nadciśnienie, zabezpieczenie na to nie pozwala – na ziemi ciśnienie w kabinie jest już takie jak na zewnątrz."),
    st("Uniesienie z ograniczników", [250, 204, 21], 3.0, "Drzwi podnoszą się o kilka centymetrów, tak że ich ograniczniki przechodzą ponad ogranicznikami w ramie. Dopiero teraz drzwi mogą wyjść na zewnątrz – są szersze od otworu tylko w miejscach ograniczników."),
    st("Wysunięcie na zewnątrz", [56, 189, 248], 3.0, "Drzwi wychodzą z otworu na zewnątrz kadłuba, a uszczelka odkleja się od ramy."),
    st("Obrót do przodu", [34, 197, 94], 5.0, "Drzwi obracają się do przodu na ramieniu. Mechanizm w ramieniu trzyma je przez cały czas równolegle do boku kadłuba – nie wystają daleko w bok i nie zawadzają o rękaw ani schody."),
    st("Blokada w pozycji otwartej", [167, 139, 250], 4.0, "Otwarte drzwi trzyma blokada, więc wiatr ich nie zamknie. Żeby je zamknąć, trzeba zwolnić blokadę przyciskiem na ramieniu i pociągnąć drzwi za uchwyt."),
];
const ARM: &[Stage] = &[
    st("Tryb rozbrojony", [34, 197, 94], 4.0, "Na ziemi drzwi są rozbrojone (DISARMED): metalowy drążek zjeżdżalni leży w jej pojemniku na dole drzwi. Otwarcie drzwi nie wyrzuci zjeżdżalni – tak otwiera się drzwi przy rękawie i schodach."),
    st("Dźwignia na ARMED", [239, 68, 68], 4.0, "Przed wypchnięciem samolotu pada polecenie: „Cabin crew, arm doors and cross-check” – „uzbroić drzwi i sprawdzić nawzajem”. Członek załogi przestawia dźwignię na ARMED (uzbrojone, czerwone pole na tabliczce)."),
    st("Drążek w uchwytach podłogi", [245, 158, 11], 4.0, "Dźwignia przekłada drążek zjeżdżalni z pojemnika do uchwytów w podłodze przy progu. Zjeżdżalnia jest teraz „przypięta” do kadłuba – gdy drzwi się otworzą, wyciągną ją z pojemnika na zewnątrz."),
    st("Kontrolka SLIDE ARMED", [239, 68, 68], 4.0, "W okienku drzwi świeci czerwona kontrolka SLIDE ARMED („zjeżdżalnia uzbrojona”), a w kokpicie strona drzwi pokazuje uzbrojone drzwi. Drugi członek załogi sprawdza drzwi po przeciwnej stronie."),
    st("Rozbrojenie po przylocie", [34, 197, 94], 4.0, "Po przylocie, zanim drzwi zostaną otwarte, pada polecenie „disarm doors” – „rozbroić drzwi”. Dźwignia wraca na DISARMED, a drążek do pojemnika. Gdyby ktoś o tym zapomniał, zjeżdżalnia wystrzeliłaby prosto na rękaw albo na ludzi na płycie."),
];
const SLIDE: &[Stage] = &[
    st("Drzwi uzbrojone", [239, 68, 68], 3.0, "Ewakuacja na ziemi. Drzwi są uzbrojone: drążek zjeżdżalni tkwi w uchwytach w podłodze, kontrolka SLIDE ARMED świeci."),
    st("Ocena i otwarcie", [245, 158, 11], 3.5, "Członek załogi patrzy przez okienko, czy na zewnątrz nie ma ognia ani wody, i sprawdza lampkę, która ostrzega przed ciśnieniem w kabinie. Potem jednym ruchem podnosi dźwignię."),
    st("Siłownik awaryjny", [250, 204, 21], 2.5, "W uzbrojonych drzwiach otwieranie wspomaga siłownik napędzany gazem z butli. Drzwi otwierają się same w ok. 2 sekundy – nawet gdy samolot stoi przechylony albo wieje silny wiatr."),
    st("Pakiet wypada", [251, 146, 60], 2.5, "Drążek trzyma się podłogi, więc otwierające się drzwi wyciągają pakiet zjeżdżalni z pojemnika. Pakiet spada wzdłuż kadłuba, a linka uruchamia napełnianie."),
    st("Napełnianie", [56, 189, 248], 6.0, "Butla ze sprężonym gazem napełnia zjeżdżalnię, a specjalne dysze zasysają przy tym mnóstwo powietrza z otoczenia. Zjeżdżalnia jest gotowa w ok. 6 sekund. Zapalają się światła wzdłuż jej brzegów."),
    st("Gotowa do ewakuacji", [34, 197, 94], 6.0, "Pasażerowie wskakują na zjeżdżalnię bez zatrzymywania się, z rękami skrzyżowanymi na piersi, bez bagażu i bez butów na obcasie, które mogłyby ją przebić. Zjeżdżalnia ma dwa tory. Na wodzie można ją odczepić i użyć jako tratwy."),
];
const EVAC: &[Stage] = &[
    st("Polecenie ewakuacji", [239, 68, 68], 3.0, "Kapitan ogłasza ewakuację i włącza alarm. Załoga ocenia każde wyjście – drzwi po stronie ognia zostają zamknięte."),
    st("Otwarcie wyjść", [245, 158, 11], 3.0, "Uzbrojone drzwi otwierają się z pomocą siłowników, każde w ok. 2 sekundy."),
    st("Zjeżdżalnie", [56, 189, 248], 6.0, "Osiem zjeżdżalni napełnia się jednocześnie, w ok. 6 sekund."),
    st("Ewakuacja", [34, 197, 94], 16.0, "Przez każde drzwi może wyjść ok. 110 osób. Personel pokładowy ponagla: „Zostawić bagaż! Skakać!”."),
    st("90 sekund", [167, 139, 250], 6.0, "Zanim samolot dostanie dopuszczenie do lotów, producent musi pokazać w próbie, że komplet pasażerów (w A350-1000 do ok. 440 osób) opuści samolot w 90 sekund. Wolno użyć tylko połowy wyjść, w ciemności, z bagażami porozrzucanymi w przejściach."),
];
const PRESS: &[Stage] = &[
    st("Ciśnienie w kabinie", [239, 68, 68], 5.0, "Na wysokości przelotu powietrze w kabinie ma o ok. 0,6 bara większe ciśnienie niż na zewnątrz. Na drzwi o powierzchni ok. 2 m² daje to siłę ok. 12 ton – tyle ważą trzy duże samochody – która dociska je od środka do ramy."),
    st("Ograniczniki przenoszą siłę", [245, 158, 11], 5.0, "Drzwi są większe od otworu w miejscach ograniczników. Siła z drzwi przechodzi przez ich ograniczniki na ograniczniki ramy i dalej na szkielet kadłuba. Im większe ciśnienie, tym mocniej drzwi siedzą w otworze."),
    st("Dlaczego nie da się ich otworzyć", [34, 197, 94], 6.0, "Żeby otworzyć drzwi, trzeba je najpierw unieść i lekko wepchnąć do środka – wbrew sile kilkunastu ton. Żaden człowiek tego nie zrobi. Dodatkowo w locie mechanizm blokuje specjalny zamek, który zwalnia się dopiero na ziemi."),
];

pub fn stages(m: DoorMode) -> &'static [Stage] {
    match m {
        DoorMode::Open => OPEN,
        DoorMode::Arm => ARM,
        DoorMode::Slide => SLIDE,
        DoorMode::Evac => EVAC,
        DoorMode::Press => PRESS,
    }
}

fn sm(x: f32) -> f32 {
    crate::story::sm(x)
}

/// Drzwi 2L – bohater zakładek (x środka, z burty na wysokości klamki, poziom podłogi kabiny).
pub const FLOOR: f32 = -1.08;
pub fn xl2() -> f32 {
    PAX_DOORS[1]
}
pub fn zl2() -> f32 {
    crate::model::a350::fus_sec(xl2()).2
}

/// Stan drzwi `i` (0–3) na burcie `side` (1 – lewa, −1 – prawa) w chwili `t` (−1 – przed startem).
pub fn state(m: DoorMode, t: f32, i: usize, side: f32) -> DS {
    let l2 = i == 1 && side > 0.0;
    let s = stages(m);
    let closed = DS::default();
    let armed = DS { lever: 1.0, girt: 1.0, ind: true, ..closed };
    match m {
        DoorMode::Press => closed,
        DoorMode::Open => {
            if !l2 || t < 0.0 {
                return closed;
            }
            let handle = sm(in_stage(s, t, 1));
            let u = 0.12 * sm(in_stage(s, t, 2)) + 0.12 * sm(in_stage(s, t, 3)) + 0.76 * sm(in_stage(s, t, 4));
            DS { u, handle, ..closed }
        }
        DoorMode::Arm => {
            if !l2 || t < 0.0 {
                return closed;
            }
            let lever = sm(in_stage(s, t, 1)) * (1.0 - sm(in_stage(s, t, 4)));
            let girt = sm(in_stage(s, t, 2)) * (1.0 - sm(in_stage(s, t, 4)));
            DS { lever, girt, ind: girt > 0.95, ..closed }
        }
        DoorMode::Slide => {
            if !l2 {
                return closed;
            }
            if t < 0.0 {
                return armed;
            }
            let (s1, s2, s3, s4) = (start(s, 1), start(s, 2), start(s, 3), start(s, 4));
            let handle = sm((t - s1 - 1.5) / 1.2);
            let u = sm((t - s2) / 1.8);
            let k = if t < s3 { 0.0 } else if t < s4 { 0.12 * sm((t - s3) / 2.5) } else { 0.12 + 0.88 * sm((t - s4) / 6.0) };
            DS { handle, u, k, press: t > s1 && t < s1 + 1.4, actuator: t > s2 && t < s2 + 2.5, ind: t < s2 + 0.5, ..armed }
        }
        DoorMode::Evac => {
            if t < 0.0 {
                return armed;
            }
            let s1 = start(s, 1) + i as f32 * 0.35 + if side < 0.0 { 0.2 } else { 0.0 };
            let s2 = start(s, 2) + i as f32 * 0.25;
            let u = sm((t - s1) / 1.8);
            let k = if t < s1 + 1.0 { 0.0 } else if t < s2 { 0.12 * sm((t - s1 - 1.0) / 1.5) } else { 0.12 + 0.88 * sm((t - s2) / 5.0) };
            DS { handle: sm((t - s1 + 0.6) / 0.6), u, k, ind: u < 0.2, actuator: u > 0.0 && u < 1.0, ..armed }
        }
    }
}

/// Ujęcia etapów (oko, cel).
pub fn views(m: DoorMode) -> Vec<(Vec3, Vec3)> {
    let (x, z, f, g) = (xl2(), zl2(), FLOOR, GROUND);
    let v = |e: [f32; 3], t: [f32; 3]| (Vec3::from_array(e), Vec3::from_array(t));
    match m {
        DoorMode::Open => vec![
            v([x + 4.2, f + 1.6, z + 5.2], [x - 0.4, f + 0.9, z]),
            v([x + 0.25, f + 1.4, z - 1.3], [x + 0.1, f + 0.9, z]),
            v([x + 3.6, f + 1.2, z + 4.2], [x, f + 0.9, z]),
            v([x + 3.2, f + 3.4, z + 4.4], [x - 0.3, f + 0.9, z + 0.3]),
            v([x + 3.0, f + 4.5, z + 5.6], [x - 0.8, f + 0.9, z + 0.4]),
            v([x - 4.6, f + 1.6, z + 4.6], [x - 0.8, f + 1.0, z + 0.3]),
        ],
        DoorMode::Arm => (0..5).map(|j| v([x + 0.25, f + 1.4, z - 1.3], [x - 0.15, f + if j == 3 { 1.1 } else { 0.55 }, z])).collect(),
        DoorMode::Slide => vec![
            v([x + 0.25, f + 1.4, z - 1.3], [x - 0.1, f + 0.6, z]),
            v([x + 0.25, f + 1.45, z - 1.3], [x, f + 1.0, z]),
            v([x + 7.0, f + 1.2, z + 9.0], [x, f + 0.2, z + 1.0]),
            v([x + 8.0, f - 0.5, z + 11.0], [x, f - 1.5, z + 2.0]),
            v([x + 11.0, f + 0.5, z + 13.0], [x, g + 2.0, z + 4.0]),
            v([x + 12.0, g + 3.0, z + 15.0], [x, g + 1.5, z + 4.0]),
        ],
        DoorMode::Evac => vec![
            v([-6.0, 30.0, 40.0], [-4.0, g, 6.0]),
            v([-6.0, 30.0, 40.0], [-4.0, g, 6.0]),
            v([-6.0, 24.0, 36.0], [-4.0, g, 6.0]),
            v([-30.0, 14.0, 34.0], [-6.0, g, 8.0]),
            v([-6.0, 34.0, 46.0], [-4.0, g, 4.0]),
        ],
        DoorMode::Press => vec![
            v([x + 0.25, f + 1.35, z - 1.3], [x, f + 0.9, z]),
            v([x - 0.3, f + 1.3, z - 1.2], [x + 0.5, f + 0.9, z]),
            v([x + 3.5, f + 1.6, z + 4.5], [x, f + 0.9, z]),
        ],
    }
}

/// Czy samolot w danym przebiegu jest w powietrzu.
pub fn flight(m: DoorMode) -> bool {
    m == DoorMode::Press
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slide_inflates_after_opening() {
        let tot: f32 = SLIDE.iter().map(|s| s.dur).sum();
        let end = state(DoorMode::Slide, tot, 1, 1.0);
        assert!(end.u > 0.99 && end.k > 0.99);
        assert_eq!(state(DoorMode::Slide, 1.0, 1, 1.0).u, 0.0);
    }

    #[test]
    fn evac_opens_all_doors() {
        let tot: f32 = EVAC.iter().map(|s| s.dur).sum();
        for i in 0..4 {
            for side in [1.0, -1.0] {
                assert!(state(DoorMode::Evac, tot, i, side).k > 0.99);
            }
        }
    }
}
