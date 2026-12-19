//! Drzwi i wyjścia awaryjne A320 (jak w dawnej wersji): przebiegi etapami – otwieranie drzwi, uzbrajanie
//! zjeżdżalni, otwarcie awaryjne z napełnieniem zjeżdżalni, wyjścia nad skrzydłem, ewakuacja w 90 sekund i drzwi
//! w locie (ciśnienie). Stan wszystkich drzwi w chwili `t` i ujęcia kamery etapów.
//!
//! Drzwi: 0 – 1L (przednie lewe, „bohater” zakładek), 1 – 2L, 2 – 1R, 3 – 2R. Wyjścia nad skrzydłem: 0, 1 – lewe
//! (przednie, tylne), 2, 3 – prawe. Zjeżdżalnie: 0–3 przy drzwiach, 4 i 5 – za lewym i prawym skrzydłem.

use glam::Vec3;

use crate::model::a320::GROUND;
use crate::model::a320_doors::{self as dd, Doors};
use crate::story::{in_stage, sm, st, stage_at, start, total, Stage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoorMode {
    Open,
    Arm,
    Slide,
    Wing,
    Evac,
    Press,
}

const OPEN: &[Stage] = &[
    st("Zamknięte i zablokowane", [148, 163, 184], 4.0, "Drzwi A320 działają jak korek: są trochę większe od otworu i od środka opierają się o metalowe ograniczniki w ramie. W locie ciśnienie w kabinie dociska je do tych ograniczników – im wyżej, tym mocniej."),
    st("Dźwignia w górę", [245, 158, 11], 3.5, "Członek załogi podnosi dużą dźwignię otwierania. Zwalnia ona zamki i przygotowuje drzwi do uniesienia. Na ziemi ciśnienie w kabinie jest już takie jak na zewnątrz – gdyby nie było, w okienku migałaby czerwona lampka CABIN PRESSURE."),
    st("Uniesienie z ograniczników", [250, 204, 21], 3.0, "Drzwi podnoszą się o kilka centymetrów, tak że ich ograniczniki przechodzą nad ogranicznikami ramy. Dopiero teraz da się je wypchnąć – są szersze od otworu tylko w miejscach ograniczników."),
    st("Wysunięcie na zewnątrz", [56, 189, 248], 3.0, "Członek załogi pcha drzwi za uchwyt. Wychodzą z otworu na zewnątrz kadłuba, a uszczelka odkleja się od ramy."),
    st("Obrót do przodu", [34, 197, 94], 5.0, "Drzwi obracają się do przodu na ramieniu. Ramię trzyma je cały czas równolegle do boku samolotu – nie odstają daleko i nie zawadzają o rękaw ani schody."),
    st("Blokada otwartych drzwi", [167, 139, 250], 4.0, "Otwarte drzwi trzyma blokada na ramieniu, więc wiatr ich nie zatrzaśnie. Żeby je zamknąć, trzeba nacisnąć przycisk blokady i pociągnąć drzwi za uchwyt."),
];
const ARM: &[Stage] = &[
    st("Drzwi rozbrojone", [34, 197, 94], 4.0, "Na postoju drzwi są rozbrojone (DISARMED): metalowy drążek zjeżdżalni jest przypięty do drzwi, przy pojemniku ze złożoną zjeżdżalnią. Otwarcie drzwi nie wyrzuci zjeżdżalni – tak otwiera się drzwi przy rękawie i schodach."),
    st("Dźwignia na ARMED", [239, 68, 68], 4.0, "Przed odepchnięciem samolotu od rękawa pada komunikat: „Cabin crew, arm doors and cross-check” – „załoga, uzbroić drzwi i sprawdzić nawzajem”. Członek załogi wyjmuje zawleczkę i przestawia dźwignię uzbrajania na ARMED (czerwone pole)."),
    st("Drążek w uchwytach podłogi", [245, 158, 11], 4.0, "Dźwignia przekłada drążek zjeżdżalni z drzwi do uchwytów w podłodze przy progu. Zjeżdżalnia jest teraz „przypięta” do podłogi – gdy drzwi się otworzą, wyciągną ją na zewnątrz."),
    st("Sprawdzenie nawzajem", [239, 68, 68], 4.0, "Drugi członek załogi sprawdza drzwi po przeciwnej stronie: czy dźwignia stoi na czerwonym polu ARMED. Piloci widzą na ekranie drzwi w kokpicie, że zjeżdżalnie są uzbrojone."),
    st("Rozbrojenie po przylocie", [34, 197, 94], 4.0, "Po przylocie, zanim ktokolwiek otworzy drzwi, pada komunikat „disarm doors” – „rozbroić drzwi”. Dźwignia wraca na DISARMED, a drążek na drzwi. Gdyby ktoś zapomniał, zjeżdżalnia wystrzeliłaby prosto na rękaw albo na ludzi na płycie."),
];
const SLIDE: &[Stage] = &[
    st("Drzwi uzbrojone", [239, 68, 68], 3.0, "Ewakuacja na ziemi. Drzwi są uzbrojone: drążek zjeżdżalni tkwi w uchwytach w podłodze, dźwignia stoi na ARMED."),
    st("Ocena i otwarcie", [245, 158, 11], 3.5, "Członek załogi patrzy przez okienko, czy na zewnątrz nie ma ognia ani wody. Potem podnosi dźwignię otwierania – w okienku zapala się biała lampka SLIDE ARMED: zjeżdżalnia zaraz wystrzeli."),
    st("Siłownik awaryjny", [250, 204, 21], 2.5, "W uzbrojonych drzwiach otwieranie wspomaga siłownik z butlą sprężonego gazu. Drzwi otwierają się same w kilka sekund – także gdy samolot stoi przechylony albo wieje silny wiatr."),
    st("Pakiet wypada", [251, 146, 60], 2.5, "Drążek trzyma się podłogi, więc otwierające się drzwi wyciągają pakiet zjeżdżalni z pojemnika. Pakiet spada wzdłuż kadłuba, a linka sama uruchamia napełnianie."),
    st("Napełnianie", [56, 189, 248], 6.0, "Butla ze sprężonym gazem napełnia zjeżdżalnię, a dysze zasysają przy tym dużo powietrza z otoczenia. Zjeżdżalnia jest gotowa w ok. 6 sekund. Zapalają się światła na jej brzegach."),
    st("Gotowa do ewakuacji", [34, 197, 94], 6.0, "Pasażerowie wskakują na zjeżdżalnię bez zatrzymywania się, z rękami skrzyżowanymi na piersi, bez bagażu i bez butów na obcasie, które mogłyby ją przebić. W samolotach latających daleko nad wodą zjeżdżalnię odczepia się od drzwi i służy jako tratwa."),
];
const WING: &[Stage] = &[
    st("Wyjścia nad skrzydłem", [148, 163, 184], 3.5, "Nad skrzydłem są po dwa wyjścia awaryjne z każdej strony. Są mniejsze od drzwi – przechodzi się przez nie schylonym. Siedzi przy nich pasażer, którego załoga przed startem pyta, czy w razie potrzeby pomoże je otworzyć."),
    st("Pociągnięcie uchwytu", [245, 158, 11], 3.0, "Pasażer zdejmuje osłonę i ciągnie uchwyt u góry klapy. Zwalnia to zamki, a w okienku gaśnie zielony znaczek zamknięcia."),
    st("Klapa odskakuje do góry", [250, 204, 21], 3.0, "Sprężyny podnoszą klapę do góry, na zewnątrz kadłuba, gdzie zostaje zatrzaśnięta. W starszych samolotach klapę trzeba było wyjąć do środka i wyrzucić przez otwór."),
    st("Zjeżdżalnia za skrzydłem", [56, 189, 248], 6.0, "Otwarcie wyjścia uruchamia zjeżdżalnię schowaną w owiewce kadłuba. W kilka sekund rozkłada się z tyłu skrzydła, przy klapach."),
    st("Po skrzydle na ziemię", [34, 197, 94], 7.0, "Pasażerowie wychodzą na skrzydło i idą do tyłu po oznaczonej, szorstkiej ścieżce, a potem zjeżdżają na ziemię. Zejście ze skrzydła od przodu byłoby niebezpieczne – tam jest silnik."),
];
const EVAC: &[Stage] = &[
    st("Polecenie ewakuacji", [239, 68, 68], 3.0, "Samolot stoi, silniki są wyłączone. Kapitan ogłasza ewakuację i włącza alarm. Załoga ocenia każde wyjście – drzwi po stronie ognia albo dymu zostają zamknięte."),
    st("Otwarcie wyjść", [245, 158, 11], 3.0, "Uzbrojone drzwi otwierają się z pomocą siłowników, klapy nad skrzydłem odskakują do góry."),
    st("Zjeżdżalnie", [56, 189, 248], 6.0, "Cztery zjeżdżalnie przy drzwiach i dwie za skrzydłami napełniają się jednocześnie, w ok. 6 sekund."),
    st("Ewakuacja", [34, 197, 94], 16.0, "Załoga woła: „Zostawić bagaż! Skakać!”. Przez każde drzwi wychodzi mniej więcej jedna osoba na sekundę, nad skrzydłem – trochę wolniej."),
    st("90 sekund", [167, 139, 250], 6.0, "Zanim samolot dostanie dopuszczenie do lotów, producent musi pokazać w próbie, że komplet pasażerów – w A320 do 180 osób – opuści samolot w 90 sekund. Wolno użyć tylko połowy wyjść (z jednej strony), w ciemności, z bagażami porozrzucanymi w przejściach."),
];
const PRESS: &[Stage] = &[
    st("Ciśnienie w kabinie", [239, 68, 68], 5.0, "Na wysokości przelotu powietrze w kabinie ma o ok. 0,55 bara większe ciśnienie niż na zewnątrz. Na drzwi o powierzchni ok. 1,5 m² daje to siłę ponad 8 ton – tyle ważą dwa duże samochody terenowe – która dociska je od środka do ramy."),
    st("Ograniczniki przenoszą siłę", [245, 158, 11], 5.0, "Drzwi są większe od otworu w miejscach ograniczników. Siła z drzwi przechodzi przez ich ograniczniki na ograniczniki ramy i dalej na szkielet kadłuba. Im większe ciśnienie, tym mocniej drzwi siedzą w otworze."),
    st("Dlaczego nie da się ich otworzyć", [34, 197, 94], 6.0, "Żeby otworzyć drzwi, trzeba je najpierw unieść, a ciśnienie dociska je do ograniczników z siłą kilku ton. Żaden człowiek tego nie zrobi. Gdy po wylądowaniu w kabinie zostanie trochę nadciśnienia, w okienku drzwi miga czerwona lampka CABIN PRESSURE – drzwi mogłyby wtedy gwałtownie odskoczyć."),
];

pub fn stages(m: DoorMode) -> &'static [Stage] {
    match m {
        DoorMode::Open => OPEN,
        DoorMode::Arm => ARM,
        DoorMode::Slide => SLIDE,
        DoorMode::Wing => WING,
        DoorMode::Evac => EVAC,
        DoorMode::Press => PRESS,
    }
}

/// Postój po końcu przebiegu, zanim zacznie się od nowa.
pub const HOLD: f32 = 4.0;
/// Chwila na dolot kamery przed pierwszym etapem.
pub const LEAD: f32 = 0.6;

/// Czas przebiegu w pętli dla czasu laboratorium `t` (od wejścia w zakładkę).
pub fn clock(m: DoorMode, t: f32) -> f32 {
    let s = stages(m);
    (t - LEAD).max(0.0) % (total(s) + HOLD)
}

/// Bieżący etap (po końcu – ostatni, z postojem).
pub fn stage_now(m: DoorMode, t: f32) -> i32 {
    let s = stages(m);
    stage_at(s, clock(m, t)).clamp(0, s.len() as i32 - 1)
}

/// Stan drzwi w chwili `t` i lampki: SLIDE ARMED (białe, przy uniesionej dźwigni w uzbrojonych drzwiach),
/// CABIN PRESSURE (czerwona, miga), siłownik awaryjny w pracy.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scene {
    pub d: Doors,
    pub slide_armed: [bool; 4],
    pub press: bool,
    pub actuator: [bool; 4],
}

/// Napełnienie zjeżdżalni od chwili otwarcia `t0`: pakiet wypada (0–0,12), potem napełnianie w `dur` s.
fn inflate(t: f32, t0: f32, dur: f32) -> f32 {
    if t < t0 {
        0.0
    } else if t < t0 + 1.2 {
        0.12 * sm((t - t0) / 1.2)
    } else {
        0.12 + 0.88 * sm((t - t0 - 1.2) / dur)
    }
}

/// Uzbrojone drzwi `k` otwierane awaryjnie od chwili `t0` (dźwignia, siłownik, zjeżdżalnia).
fn emergency(s: &mut Scene, k: usize, t: f32, t0: f32, slide_dur: f32) {
    let d = &mut s.d;
    d.lever[k] = 1.0;
    d.girt[k] = 1.0;
    d.handle[k] = sm((t - t0 + 0.8) / 0.8);
    d.u[k] = sm((t - t0) / 2.0);
    d.slide[k] = inflate(t, t0 + 0.9, slide_dur);
    s.slide_armed[k] = t > t0 - 0.3 && d.u[k] < 0.15;
    s.actuator[k] = t > t0 && t < t0 + 2.0;
}

/// Wyjście nad skrzydłem `k` otwierane od chwili `t0` (uchwyt, klapa).
fn hatch(d: &mut Doors, k: usize, t: f32, t0: f32) {
    d.latch[k] = sm((t - t0 + 0.8) / 0.6);
    d.hatch[k] = sm((t - t0) / 1.4);
}

pub fn state(m: DoorMode, t: f32) -> Scene {
    let s = stages(m);
    let mut sc = Scene::default();
    match m {
        DoorMode::Press => {}
        DoorMode::Open => {
            let d = &mut sc.d;
            d.handle[0] = sm(in_stage(s, t, 1));
            d.u[0] = 0.1 * sm(in_stage(s, t, 2)) + 0.1 * sm(in_stage(s, t, 3)) + 0.8 * sm(in_stage(s, t, 4));
        }
        DoorMode::Arm => {
            let d = &mut sc.d;
            let back = 1.0 - sm(in_stage(s, t, 4));
            d.lever[0] = sm(in_stage(s, t, 1)) * back;
            d.girt[0] = sm(in_stage(s, t, 2)) * back;
        }
        DoorMode::Slide => {
            let t0 = start(s, 2);
            for k in [0] {
                sc.d.lever[k] = 1.0;
                sc.d.girt[k] = 1.0;
            }
            if t > start(s, 1) + 1.5 {
                emergency(&mut sc, 0, t, t0, 6.0);
            }
            // dźwignia rusza jeszcze w etapie oceny (lampka SLIDE ARMED zapala się przy uniesionej dźwigni)
            sc.d.handle[0] = sm((t - start(s, 1) - 1.6) / 1.2);
            sc.slide_armed[0] = sc.d.handle[0] > 0.3 && sc.d.u[0] < 0.15;
        }
        DoorMode::Wing => {
            let t0 = start(s, 2);
            hatch(&mut sc.d, 0, t, t0);
            sc.d.slide[4] = inflate(t, start(s, 3), 4.5);
        }
        DoorMode::Evac => {
            let t1 = start(s, 1);
            for k in 0..4 {
                emergency(&mut sc, k, t, t1 + 0.3 * k as f32, 5.0);
                hatch(&mut sc.d, k, t, t1 + 0.5 + 0.25 * k as f32);
            }
            sc.d.slide[4] = inflate(t, t1 + 1.5, 4.5);
            sc.d.slide[5] = inflate(t, t1 + 1.8, 4.5);
        }
    }
    sc
}

/// Czy samolot w danym przebiegu jest w powietrzu.
pub fn flight(m: DoorMode) -> bool {
    m == DoorMode::Press
}

/// Ujęcie etapu `i`: oko, cel, ujęcie z wnętrza kabiny.
pub fn view(m: DoorMode, i: usize) -> (Vec3, Vec3, bool) {
    let c = dd::door_center(0);
    let (x, f, z, g) = (c.x, dd::sill_y(), c.z, GROUND);
    let v = |e: [f32; 3], t: [f32; 3], inside: bool| (Vec3::from_array(e), Vec3::from_array(t), inside);
    // z przejścia przy drzwiach, po drugiej stronie kabiny (ścianka przed pierwszym rzędem zasłania widok od tyłu)
    let inner = |ty: f32| v([x - 0.05, f + 1.5, z - 2.5], [x + 0.05, f + ty, z - 0.15], true);
    match m {
        DoorMode::Open => match i {
            0 => v([x + 4.2, f + 1.6, z + 5.2], [x - 0.4, f + 0.9, z], false),
            1 => inner(1.05),
            2 => v([x + 3.6, f + 1.2, z + 4.2], [x, f + 0.9, z], false),
            3 => v([x + 3.2, f + 2.4, z + 4.4], [x - 0.3, f + 0.9, z + 0.3], false),
            4 => v([x + 3.0, f + 3.5, z + 5.6], [x - 0.8, f + 0.9, z + 0.4], false),
            _ => v([x - 4.6, f + 1.6, z + 4.6], [x - 0.8, f + 1.0, z + 0.3], false),
        },
        DoorMode::Arm => inner(if i == 1 || i == 3 { 1.2 } else { 0.55 }),
        DoorMode::Slide => match i {
            0 => inner(0.5),
            1 => inner(1.1),
            2 => v([x + 7.0, f + 1.2, z + 9.0], [x, f + 0.2, z + 1.0], false),
            3 => v([x + 8.0, f - 0.5, z + 11.0], [x, f - 1.5, z + 2.0], false),
            4 => v([x + 11.0, f + 0.5, z + 13.0], [x, g + 1.5, z + 3.5], false),
            _ => v([x + 12.0, g + 3.0, z + 15.0], [x, g + 1.2, z + 4.0], false),
        },
        DoorMode::Wing => {
            let e = dd::exit_center(0);
            let w = dd::wing_slide_top();
            match i {
                0 => v([e.x - 6.0, e.y + 3.0, e.z + 7.0], [e.x, e.y - 0.2, e.z], false),
                1 | 2 => v([e.x - 3.0, e.y + 1.0, e.z + 4.2], [e.x + 0.3, e.y, e.z], false),
                // zza skrzydła, nisko: zjeżdżalnia schodzi z tylnej krawędzi skrzydła
                3 => v([w.x + 9.0, g + 2.6, w.z + 8.0], [w.x + 0.6, g + 1.0, w.z + 0.6], false),
                _ => v([w.x + 8.0, e.y + 3.0, w.z + 9.5], [w.x - 1.2, g + 1.2, w.z + 0.2], false),
            }
        }
        DoorMode::Evac => match i {
            0 | 1 => v([-34.0, 14.0, 30.0], [-4.0, g + 1.0, 3.0], false),
            2 => v([-30.0, 11.0, 26.0], [-4.0, g + 1.0, 4.0], false),
            3 => v([-6.0, 30.0, 34.0], [-2.0, g, 3.0], false),
            _ => v([-4.0, 42.0, 0.5], [-2.0, g, 0.0], false),
        },
        DoorMode::Press => match i {
            0 => inner(0.95),
            1 => v([x - 0.7, f + 1.35, z - 1.5], [x + 0.45, f + 0.95, z - 0.1], true),
            _ => v([x + 3.5, f + 1.6, z + 4.5], [x, f + 0.9, z], false),
        },
    }
}

/// Różnica ciśnień na wysokości przelotu (Pa) i powierzchnia drzwi (m²): siła dociskająca drzwi do ramy (N).
pub const DP: f32 = 55_000.0;
pub const DOOR_AREA: f32 = 1.5;
pub fn press_force() -> f32 {
    DP * DOOR_AREA
}

/// Ewakuacja: liczba osób na zewnątrz po `te` s etapu ewakuacji (180 osób w 16 s animacji).
pub const PAX: usize = 180;
pub fn out_after(te: f32) -> usize {
    ((te / 16.0).clamp(0.0, 1.0) * PAX as f32).round() as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slide_inflates_after_opening() {
        let end = state(DoorMode::Slide, total(SLIDE));
        assert!(end.d.u[0] > 0.99 && end.d.slide[0] > 0.99);
        assert_eq!(state(DoorMode::Slide, 1.0).d.u[0], 0.0);
        assert!(state(DoorMode::Slide, 1.0).d.girt[0] > 0.99);
    }

    #[test]
    fn evac_opens_every_exit() {
        let end = state(DoorMode::Evac, total(EVAC));
        for k in 0..4 {
            assert!(end.d.u[k] > 0.99 && end.d.slide[k] > 0.99 && end.d.hatch[k] > 0.99);
        }
        assert!(end.d.slide[4] > 0.99 && end.d.slide[5] > 0.99);
    }

    #[test]
    fn arming_returns_to_disarmed() {
        let a = state(DoorMode::Arm, start(ARM, 3) + 1.0);
        assert!(a.d.lever[0] > 0.99 && a.d.girt[0] > 0.99);
        let b = state(DoorMode::Arm, total(ARM));
        assert!(b.d.lever[0] < 0.01 && b.d.girt[0] < 0.01);
    }
}
