//! Elementy modułów samolotu: podpisy wszystkich części modułu na jego stronie głównej (zakładka „0”).
//! Każdy element ma nazwę, krótki opis (panel po kliknięciu) i miejsce na wspólnym modelu samolotu.

use glam::Vec3;

use crate::lesson::Element;
use crate::model::a350::{self as m, fus_pt, fus_sec, GROUND, PAX_DOORS, TAIL_X, W_TIP};

fn el(name: &'static str, desc: &'static str, at: Vec3) -> Element {
    Element { name, desc, at }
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
    use crate::model::gear::{MX, MZ, NX, TAXI_LAMP};
    let wy = GROUND + 0.7;
    vec![
        el("goleń z amortyzatorem", "Główna kolumna podwozia, przymocowana przegubem do konstrukcji skrzydła. W środku jest amortyzator: cylinder z olejem i sprężonym azotem. Goleń dźwiga cały ciężar samolotu na postoju i przyjmuje uderzenie przy lądowaniu.", Vec3::new(MX, -3.0, MZ + 0.22)),
        el("tłoczysko", "Błyszcząca, gładka rura, która wsuwa się w cylinder amortyzatora. Gładka powierzchnia pozwala uszczelkom szczelnie trzymać gaz i olej. W powietrzu tłoczysko jest wysunięte, a na postoju w dużej części schowane – po tym, ile go widać, mechanik ocenia, czy amortyzator jest dobrze napełniony.", Vec3::new(MX + 0.15, -4.7, MZ + 0.1)),
        el("nożyce", "Dwa ramiona połączone przegubem z przodu goleni. Łączą cylinder z tłoczyskiem tak, żeby tłoczysko mogło się wsuwać i wysuwać, ale nie obracać – inaczej koła mogłyby się skręcić względem goleni.", Vec3::new(MX - 0.75, -4.45, MZ)),
        el("zastrzał boczny z zamkiem", "Składane ramię, które podpiera goleń z boku. Po wypuszczeniu podwozia prostuje się i blokuje zamkiem, więc goleń nie może się złożyć pod ciężarem samolotu. Przy chowaniu siłownik odblokowuje zamek, a ramię składa się „w kolanie”.", Vec3::new(MX + 0.2, -3.0, 3.75)),
        el("wózek", "Belka z trzema osiami i sześcioma kołami – w A350-1000, cięższym od A350-900, który ma po cztery koła na goleni. Więcej kół rozkłada ciężar na większą powierzchnię, więc samolot nie niszczy nawierzchni. Wózek może się kołysać na końcu tłoczyska, żeby wszystkie koła stały na nierównym podłożu.", Vec3::new(MX - 0.75, wy + 0.25, MZ)),
        el("siłownik chowania", "Duży siłownik hydrauliczny między konstrukcją skrzydła a górą goleni. Przy chowaniu obraca goleń do środka kadłuba, przy wypuszczaniu ją hamuje – goleń opada głównie pod własnym ciężarem. Na postoju i w locie nie przenosi obciążeń: trzymają je zamki.", Vec3::new(MX - 0.3, -2.45, MZ + 0.2)),
        el("siłownik ustawiający wózek", "Siłownik hydrauliczny między goleń a wózkiem. W powietrzu trzyma wózek pochylony, żeby przy lądowaniu koła dotykały pasa po kolei, a przed schowaniem ustawia go tak, by sześć kół zmieściło się we wnęce.", Vec3::new(MX + 0.8, -4.6, MZ)),
        el("tylna oś skrętna", "Tylna oś każdego wózka może się lekko skręcać – w przeciwną stronę niż koło przednie, podobnie jak w niektórych autobusach przegubowych. W ciasnych zakrętach opony mniej się ścierają, a koła nie szorują bokiem po płycie. Steruje nią automatycznie ten sam układ, co kołem przednim.", Vec3::new(MX + 1.5, wy + 0.3, MZ + 0.95)),
        el("przewody hydrauliczne", "Sztywne rurki i elastyczne węże biegnące wzdłuż goleni i belki wózka. Doprowadzają płyn pod ciśnieniem do hamulców każdego koła i do siłowników. Na złączach ruchomych są węże, które wyginają się przy pracy amortyzatora i przy chowaniu.", Vec3::new(MX + 0.42, -4.6, MZ + 0.3)),
        el("drzwi wnęk podwozia", "Wnęki podwozia głównego są w owiewce pod kadłubem. Duże drzwi otwierają się tylko na czas chowania i wypuszczania, a potem zamykają – wnęka zostaje zakryta i nie zwiększa oporu. Osłona przymocowana do goleni zamyka szczelinę w spodzie skrzydła.", Vec3::new(MX, crate::model::a350::belly_y(MX, 1.4) - 0.05, 1.4)),
        el("hamulce węglowe", "W każdym z dwunastu kół głównych jest pakiet tarcz z kompozytu węglowego: na przemian tarcze obracające się z kołem i nieruchome. Hydrauliczne tłoczki ściskają je przy hamowaniu. Węgiel jest lekki i znosi bardzo wysoką temperaturę – po hamowaniu tarcze nagrzewają się do kilkuset stopni.", Vec3::new(MX - 1.5, wy, MZ + 0.36)),
        el("opony", "Opony pompowane azotem, a nie powietrzem – azot nie podtrzymuje ognia i nie zawiera wilgoci. Ciśnienie to ok. 14–15 barów, kilka razy więcej niż w samochodzie. Bieżnik ma tylko rowki wzdłuż obwodu, które odprowadzają wodę spod opony. W feldze są bezpieczniki: gdy hamulce za mocno ją nagrzeją, wypuszczają gaz, zanim opona mogłaby pęknąć.", Vec3::new(MX - 1.5, wy + 0.55, MZ + 0.9)),
        el("podwozie przednie", "Przednia goleń z dwoma kołami, pod kokpitem. Ma własny amortyzator, a składane ramię przed nią blokuje ją po wypuszczeniu. Chowa się do przodu – gdyby zawiodła hydraulika, pęd powietrza pomaga ją wypuścić. Koła przednie nie mają hamulców.", Vec3::new(NX, -5.0, 0.55)),
        el("sterowanie kołem przednim", "Siłowniki hydrauliczne obracają dolną część przedniej goleni razem z kołami. Na ziemi pilot skręca małą kierownicą przy bocznym oknie – nawet o ok. 70° – a pedałami w czasie rozbiegu, o kilka stopni. Gdy samolot jest holowany, sterowanie się odłącza, żeby ciągnik mógł swobodnie obracać kołem.", Vec3::new(NX + 0.25, -4.1, 0.25)),
        el("reflektory kołowania i startu", "Na goleni przedniej są reflektory, które świecą do przodu podczas kołowania i startu, oraz reflektory oświetlające zjazd z drogi startowej na boki. Są przymocowane do goleni, więc chowają się razem z nią.", TAXI_LAMP),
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
        el("światło kołowania", "Na goleni przedniej – oświetla drogę przy kołowaniu.", crate::model::gear::TAXI_LAMP),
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
