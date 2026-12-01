//! Elementy modułów samolotu: podpisy wszystkich części modułu na jego stronie głównej (zakładka „0”).
//! Każdy element ma nazwę, krótki opis (panel po kliknięciu) i miejsce na wspólnym modelu samolotu.

use glam::Vec3;

use crate::lesson::Element;
use crate::model::a350::{self as m, fus_pt, fus_sec, GROUND, PAX_DOORS, TAIL_X, W_TIP};

fn el(name: &'static str, desc: &'static str, at: Vec3) -> Element {
    Element { name, desc, at }
}

pub fn fuselage() -> Vec<Element> {
    vec![
        el("kokpit", "Stanowisko dwóch pilotów: sześć dużych ekranów i boczne drążki zamiast wolantów.", fus_pt(-33.2, 0.55, 0.05)),
        el("owiewka radaru", "Dziób z tworzywa przepuszczającego fale radiowe – w środku antena radaru pogodowego.", fus_pt(-36.2, 1.3, 0.05)),
        el("kabina pasażerska", "Dwa przejścia i 9–10 foteli w rzędzie. Ciśnienie w kabinie jak na wysokości ok. 1800 m.", fus_pt(-8.0, 0.75, 0.05)),
        el("okna", "Duże okna – kompozytowy kadłub dobrze znosi większe otwory.", fus_pt(-14.0, 1.5, 0.05)),
        el("ładownia przednia", "Pod podłogą kabiny: kontenery z bagażem i towarami.", fus_pt(-18.0, 2.3, 0.05)),
        el("ładownia tylna", "Druga ładownia za skrzydłem, z osobnym lukiem.", fus_pt(13.0, 2.3, 0.05)),
        el("owiewka centropłata", "Opływowa osłona pod środkiem kadłuba – kryje skrzynię skrzydła i wnęki podwozia.", fus_pt(-1.0, 2.75, 0.4)),
        el("poszycie z kompozytu", "Ponad połowa konstrukcji to kompozyt węglowy – lżejszy od aluminium i odporny na korozję.", fus_pt(20.0, 0.35, 0.05)),
        el("stożek ogonowy", "Zwężający się koniec kadłuba – w środku APU.", fus_pt(34.6, 0.9, 0.05)),
    ]
}

pub fn wing() -> Vec<Element> {
    vec![
        el("sloty", "Ruchome krawędzie natarcia. Wysunięte pozwalają lecieć wolno bez utraty siły nośnej.", m::wing_pt(18.0, 0.02, true)),
        el("klapy", "Wysuwają się do tyłu i w dół przy starcie i lądowaniu – skrzydło robi się większe i bardziej wygięte.", m::wing_pt(8.0, 0.93, true)),
        el("spojlery", "Płyty na górze skrzydła. Uniesione hamują i zmniejszają siłę nośną, pomagają też w przechylaniu.", m::wing_pt(14.0, 0.75, true)),
        el("lotki", "Przechylają samolot: na jednym skrzydle w górę, na drugim w dół.", m::wing_pt(26.0, 0.9, true)),
        el("winglet", "Zagięta do góry końcówka – osłabia wir na końcu skrzydła i oszczędza paliwo.", m::wing_pt(W_TIP + 3.0, 0.5, true)),
        el("zbiornik paliwa", "Wnętrze skrzydła to zbiornik – mieści większość ze 125 t paliwa.", m::wing_pt(12.0, 0.4, true)),
        el("krawędź spływu", "Tylna krawędź skrzydła – tu powietrze z góry i z dołu znów się spotyka.", m::wing_pt(20.0, 1.0, true)),
    ]
}

pub fn tail() -> Vec<Element> {
    vec![
        el("statecznik pionowy", "Stała płetwa – trzyma samolot nosem do kierunku lotu, jak lotka strzały.", m::vtp_pt(5.0, 0.3)),
        el("ster kierunku", "Ruchoma tylna część statecznika pionowego – obraca nos w lewo i w prawo.", m::vtp_pt(6.5, 0.88)),
        el("statecznik poziomy", "Małe skrzydło na ogonie – utrzymuje samolot w równowadze; zmienia kąt, żeby wyważyć samolot.", m::htp_pt(4.5, 0.3)),
        el("ster wysokości", "Ruchoma tylna część statecznika poziomego – podnosi albo opuszcza nos.", m::htp_pt(5.0, 0.88)),
    ]
}

pub fn gear() -> Vec<Element> {
    vec![
        el("goleń podwozia głównego", "Pionowa noga z amortyzatorem olejowo-gazowym – łagodzi przyziemienie.", Vec3::new(1.3, -3.6, 5.0)),
        el("wózek z sześcioma kołami", "Każda noga podwozia głównego ma sześć kół z hamulcami węglowymi.", Vec3::new(1.3, GROUND + 0.75, 6.2)),
        el("podwozie przednie", "Dwa koła pod nosem – skręcają przy kołowaniu.", Vec3::new(-31.6, -4.8, 0.6)),
        el("wnęka podwozia", "Po starcie koła chowają się do kadłuba i wnękę zamykają klapy.", Vec3::new(1.5, -2.9, 2.2)),
    ]
}

pub fn doors() -> Vec<Element> {
    let mut v: Vec<Element> = ["drzwi 1L", "drzwi 2L", "drzwi 3L", "drzwi 4L"]
        .iter()
        .zip(PAX_DOORS)
        .map(|(n, x)| el(n, "Drzwi pasażerskie z własną zjeżdżalnią ewakuacyjną.", fus_pt(x, 1.42, 0.05)))
        .collect();
    v.push(el("luk ładunkowy", "Duże drzwi dolnego pokładu – przez nie ładuje się kontenery.", fus_pt(-18.0, 2.15, 0.05)));
    v
}

pub fn lights() -> Vec<Element> {
    let tip = m::wing_pt(W_TIP + 0.1, 0.03, true);
    let tail = Vec3::new(TAIL_X - 0.1, fus_sec(TAIL_X).0 + 0.55, 0.0);
    vec![
        el("światło pozycyjne lewe", "Czerwone na lewym skrzydle – inni widzą, w którą stronę lecimy.", tip),
        el("światło pozycyjne prawe", "Zielone na prawym skrzydle.", tip * Vec3::new(1.0, 1.0, -1.0)),
        el("światło pozycyjne tylne", "Białe na końcu kadłuba.", tail),
        el("stroboskopy", "Białe błyski na końcach skrzydeł i ogonie – samolot widać z daleka.", tip + Vec3::new(0.6, 0.3, 0.0)),
        el("beacon", "Czerwone migające światło na grzbiecie i pod brzuchem – włączone, gdy pracują silniki.", Vec3::new(-2.0, fus_sec(-2.0).0 + 3.1, 0.0)),
        el("reflektory lądowania", "Silne reflektory u nasady skrzydeł – oświetlają pas przy lądowaniu.", m::wing_pt(4.2, 0.02, false)),
        el("światło kołowania", "Na goleni przedniej – oświetla drogę przy kołowaniu.", Vec3::new(-31.35, GROUND + 1.7, 0.0)),
    ]
}

pub fn apu() -> Vec<Element> {
    let (yc, _, _) = fus_sec(TAIL_X);
    vec![
        el("APU", "Mała turbina gazowa w ogonie – daje prąd i sprężone powietrze, gdy silniki stoją.", fus_pt(35.5, 0.9, 0.05)),
        el("wlot powietrza APU", "Klapka na boku stożka ogonowego – otwiera się, gdy APU pracuje.", fus_pt(33.8, 0.5, 0.05)),
        el("wylot spalin APU", "Otwór na samym końcu kadłuba – tędy uchodzą spaliny APU.", Vec3::new(TAIL_X, yc, 0.0)),
    ]
}
