//! Moduł „Radar pogodowy”: radar w nosie samolotu, wiązka i przemiatanie, kolory na ekranie, pochylenie
//! anteny i profil pionowy, turbulencje, uskok wiatru przy podejściu i omijanie burzy.

use glam::Vec3;

use crate::lesson::{view, Ctl, Element, Field, Module, Tab, EP};
use crate::model::a350::{self as m, Part};
use crate::radar::RMode;
use crate::ui::theme::icon;

const fn e(k: EP) -> Field {
    Field::E(k)
}

const RANGE: &[(&str, f32)] = &[("40 NM", 40.0), ("80 NM", 80.0), ("160 NM", 160.0)];
const STORM: &[(&str, f32)] = &[("burza (cumulonimbus z gradem)", 0.0), ("linia szkwału", 1.0), ("rozległy deszcz", 2.0)];
const SIDE: &[(&str, f32)] = &[("pod wiatr (w lewo) – zalecana", 0.0), ("z wiatrem (w prawo)", 1.0)];

fn tilt(min: f32) -> Ctl {
    Ctl::Slider { field: e(EP::Tilt), label: "Pochylenie anteny (tilt)", min, max: 10.0, unit: "°", scale: 1.0 }
}

/// Lot na wysokości przelotowej: podwozie schowane, silniki pracują.
fn flight(t: Tab) -> Tab {
    t.plane(|p| {
        p.air = 1.0;
        p.gear_up = 1.0;
        p.thrust = 0.6;
    })
}

/// Punkt owiewki po podniesieniu (podpis owiewki na stronie głównej).
fn radome_open(p: Vec3) -> Vec3 {
    let h = m::radome_hinge();
    let r = glam::Mat3::from_rotation_z(-95f32.to_radians());
    h + r * (p - h)
}

fn elements() -> Vec<Element> {
    let pv = m::radar_pivot();
    let (yc, _, _) = m::fus_sec(-35.5 + m::FWD);
    let el = |name, desc, at| Element { name, desc, at };
    vec![
        el("owiewka (radom)", "Osłona nosa z tworzywa przepuszczającego fale radiowe. Na ziemi podnosi się ją jak maskę samochodu.", radome_open(Vec3::new(-36.4 + m::FWD, yc + 0.3, 0.75))),
        el("antena", "Płaska antena szczelinowa (ok. 76 cm). Wysyła wąską wiązkę fal (ok. 3,5°) i odbiera echo od kropel deszczu.", pv + Vec3::new(-m::RADAR_ARM - 0.05, 0.25, 0.3)),
        el("napęd anteny", "Silniki obracają antenę na boki (±80°) i pochylają ją w górę i w dół.", pv + Vec3::new(0.08, 0.2, 0.12)),
        el("nadajniki-odbiorniki", "Dwa zestawy (drugi zapasowy): wytwarzają impulsy fal radiowych i liczą z echa obraz pogody.", Vec3::new(-35.8 + m::FWD, yc - 0.72, 0.4)),
        el("gródź ciśnieniowa", "Ściana zamykająca kabinę pod ciśnieniem – przed nią owiewka nie jest szczelna.", Vec3::new(-35.48 + m::FWD, yc + 0.75, 0.75)),
    ]
}

pub fn radar() -> Module {
    let pv = m::radar_pivot();
    let (yc, h, _) = m::fus_sec(-35.5 + m::FWD);
    let sp = |v: Vec3| v.to_array();
    Module {
        id: "radar",
        title: "Radar pogodowy",
        summary: "Radar w nosie samolotu: jak „widzi” deszcz, co znaczą kolory na ekranie, turbulencje, uskok wiatru i omijanie burzy",
        icon: icon::CLOUD_LIGHTNING,
        part: Some(Part::Radar),
        elements: elements(),
        tabs: vec![
            Tab::new(
                "Radar w nosie samolotu",
                view([-42.2, 1.6, 6.2], [-35.8 + m::FWD, 0.2, 0.0]),
                "W samym nosie samolotu, pod opływową osłoną (**radomem**), pracuje **radar pogodowy**. Na ziemi osłonę można podnieść jak maskę samochodu – tak jest tutaj. Do ściany kadłuba przymocowana jest okrągła, płaska **antena**, która obraca się na boki i pochyla w górę i w dół, a pod nią stoją dwa **nadajniki-odbiorniki** (drugi jest zapasowy).

Radar wysyła przed samolot krótkie impulsy fal radiowych i odbiera ich odbicie od kropel deszczu i gradu. Na ekranie nawigacyjnym w kokpicie rysuje opady kolorami – od zielonego (słaby deszcz) po fioletowy (ulewa, grad). Ostrzega też przed silnymi turbulencjami i przed groźną, nagłą zmianą wiatru przy lądowaniu, tzw. **uskokiem wiatru**.

Kliknij podpisy części. Numery na modelu prowadzą do zakładek: jak radar „patrzy”, co znaczą kolory, jak pochyla się antena, turbulencje, uskok wiatru i omijanie burzy. Antena porusza się tu tylko na pokaz – na ziemi radar zwykle nie nadaje.",
            )
            .radar(RMode::Home)
            .focus(Part::Radar)
            .ctl(Ctl::Toggle { field: e(EP::Open), label: "Owiewka podniesiona" })
            .spot(sp(Vec3::new(-35.45 + m::FWD, yc + h - 0.2, 1.0))),
            flight(Tab::new(
                "Wiązka i przemiatanie",
                view([6.0, 26.0, 46.0], [-70.0, -8.0, -4.0]),
                "Lecimy na wysokości ok. 10,5 km, a przed nami jest kilka burz. Antena co ok. 4 sekundy **przemiata** przestrzeń przed samolotem – 80° w lewo i 80° w prawo – a z jej płyty wychodzi wąska **wiązka** fal radiowych, jak snop latarki.

Radar wysyła krótki impuls fal i nasłuchuje, czy wróci echo. Z **czasu powrotu** liczy, jak daleko jest chmura, a z **siły echa** – ile jest w niej wody. Kolorowe punkty w scenie to miejsca, z których wróciło echo.

Na ekranie nawigacyjnym (ND) obraz zmienia się tylko tam, gdzie właśnie przeszła wiązka. Zmień pochylenie albo zasięg i zobacz, jak nowy obraz „domalowuje się” za anteną.",
            ))
            .radar(RMode::Scan)
            .e(EP::Tilt, -1.5)
            .ctl(tilt(-10.0))
            .ctl(Ctl::Choice { field: e(EP::Range), label: "Zasięg ND", options: RANGE })
            .spot(sp(pv + Vec3::new(-m::RADAR_ARM - 0.15, 0.1, 0.55))),
            flight(Tab::new(
                "Kolory na ekranie",
                view([40.0, 52.0, 82.0], [-85.0, -10.0, 0.0]),
                "Im większe krople i im więcej ich w powietrzu, tym mocniejsze echo. Ekran zamienia jego siłę na kolory: **zielony** – umiarkowany deszcz, **żółty** – silny, **czerwony** – bardzo silny, **fioletowy** – ulewa, zwykle z gradem. Przez czerwone i fioletowe obszary się nie przelatuje.

Radar widzi **wodę**, a nie samą chmurę. Krople wody odbijają fale kilka razy mocniej niż lód, więc wysoko, gdzie woda zamarza, ta sama burza wygląda słabiej. Suchy grad i śnieg dają słabe echo, a turbulencji w czystym powietrzu radar nie widzi wcale.

Pod mapą jest **przekrój pionowy**: pogoda wzdłuż trasy, od ziemi do ok. 14 km. Porównaj wysoką burzę z płaskim, rozległym deszczem.",
            ))
            .radar(RMode::Colors)
            .ctl(Ctl::Choice { field: e(EP::Storm), label: "Pogoda przed samolotem", options: STORM })
            .spot([-36.1 + m::FWD, -1.2, 1.1]),
            flight(Tab::new(
                "Pochylenie anteny i profil pionowy",
                view([40.0, 52.0, 82.0], [-85.0, -10.0, 0.0]),
                "Wiązka rozszerza się z odległością jak światło latarki: 75 km przed samolotem ma już ok. 4,5 km grubości. Kiedyś piloci ustawiali jej pochylenie pokrętłem. Za wysoko – wiązka przechodzi nad mokrą częścią burzy, przez lód, i burza wygląda niegroźnie. Za nisko – trafia w ziemię i ekran zalewają **odbicia od terenu**.

Na przekroju pionowym niebieskie linie to wiązka (jej środek i krawędzie). Zmieniaj pochylenie i wysokość lotu i patrz, jak zmienia się obraz. Do tego dochodzi **krzywizna Ziemi**: 150 km dalej ziemia „opada” o ok. 1,2 km.

Radar w A350 robi to sam, w trybie **AUTO**: przemiata przestrzeń pod kilkoma kątami, zapamiętuje pogodę w trzech wymiarach i usuwa odbicia od ziemi. Pełnymi kolorami pokazuje chmury na wysokości samolotu, a te niżej – kreskowaniem.",
            ))
            .radar(RMode::Tilt)
            .e(EP::Tilt, -3.0)
            .ctl(Ctl::Toggle { field: e(EP::Auto), label: "Tryb AUTO (radar z pamięcią 3D)" })
            .ctl(tilt(-10.0))
            .ctl(Ctl::Slider { field: e(EP::Fl), label: "Poziom lotu", min: 100.0, max: 410.0, unit: "FL", scale: 1.0 })
            .ctl(Ctl::Toggle { field: e(EP::Gcs), label: "Tłumienie odbić od ziemi" })
            .spot(sp(pv + Vec3::new(0.0, -0.3, 0.6))),
            flight(Tab::new(
                "Turbulencje (WX+T)",
                view([40.0, 52.0, 82.0], [-85.0, -10.0, 0.0]),
                "Radar mierzy nie tylko siłę echa, ale też to, jak szybko krople lecą w stronę anteny albo od niej (tak jak policyjny radar mierzy prędkość auta). W spokojnym deszczu wszystkie krople dryfują razem. W burzy, gdzie powietrze gwałtownie wznosi się i opada, ich prędkości bardzo się różnią.

Duże różnice prędkości to **turbulencja**. W trybie WX+T ekran maluje ją na **fioletowo**, ale tylko do ok. 75 km – dalej echo jest za słabe do pomiaru. Radar widzi turbulencję tylko tam, gdzie pada. W czystym, bezchmurnym powietrzu nie ma kropel, więc nie ma czego mierzyć.",
            ))
            .radar(RMode::Turb)
            .ctl(Ctl::Toggle { field: e(EP::Wxt), label: "Tryb WX+T (turbulencje)" })
            .spot([-35.9 + m::FWD, -0.6, -0.9]),
            flight(Tab::new(
                "Uskok wiatru przy podejściu",
                view([60.0, 45.0, 115.0], [-100.0, -25.0, -10.0]),
                "Pod burzą może powstać gwałtowny prąd powietrza w dół (**mikroburst**): powietrze uderza w ziemię i rozlewa się na boki. Samolot podchodzący do lądowania najpierw dostaje wiatr w nos i przybywa mu prędkości. Zaraz potem wpada w prąd w dół i wiatr w ogon – i traci prędkość i wysokość tuż nad ziemią. To bardzo groźne.

Poniżej ok. 450 m radar sam zaczyna szukać przed samolotem takiego układu wiatru. Ostrzeżenie **W/S AHEAD** („uskok przed nami”) na ekranie lotu jest pomarańczowe ok. 5 km przed uskokiem, a czerwone – z komunikatem głosowym „GO AROUND, WINDSHEAR AHEAD” – bliżej. Pilot przerywa lądowanie: pełny ciąg, nos w górę i odlot na drugie okrążenie.

Wyłącz ostrzeganie radarowe: samolot wleci w uskok i dopiero tam alarm **WINDSHEAR** z czujników samolotu każe przerwać lądowanie – dużo niżej i w trudniejszej sytuacji.",
            ))
            .radar(RMode::Pws)
            .plane(|p| {
                p.gear_up = 0.0;
                p.flaps = 1.0;
                p.landing = true;
            })
            .ctl(Ctl::Toggle { field: e(EP::PwsOn), label: "PWS – wykrywanie uskoku wiatru" })
            .spot(sp(Vec3::new(-35.65 + m::FWD, yc - h + 0.5, 0.7))),
            flight(Tab::new(
                "Omijanie burzy",
                view([40.0, 70.0, 110.0], [-120.0, -20.0, -10.0]),
                "Na trasie stoi burza. Piloci widzą ją na radarze z daleka i proszą kontrolerów o zgodę na **zboczenie z trasy**: skręcają o 45°, żeby minąć silne echo o ok. **40 km** – tyle zaleca się na dużej wysokości od czerwonych i fioletowych obszarów. Trasa na ekranie zmienia się wtedy w przerywaną linię.

Burzę omija się **od strony, z której wieje wiatr**: wiatr znosi z burzy grad i jej płaski wierzch (tzw. kowadło), a pod nim, nawet daleko od burzy, może sypać grad i mocno trząść. Nigdy nie leci się nad burzą – rośnie szybciej, niż samolot się wznosi – ani pod nią.

Po minięciu burzy samolot wraca na trasę. Wybierz stronę obejścia i porównaj, jak blisko samolot przelatuje obok mniejszych chmur po prawej.",
            ))
            .radar(RMode::Avoid)
            .ctl(Ctl::Choice { field: e(EP::Side), label: "Strona obejścia", options: SIDE })
            .spot([-36.4 + m::FWD, -0.3, 0.2]),
        ],
    }
}
