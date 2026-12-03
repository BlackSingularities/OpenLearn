//! Moduł „Od lądowania do lądowania”: postój z całą obsługą naziemną (podpisy pojazdów) i jeden ciągły cykl
//! pracy samolotu od zjazdu z pasa do następnego lądowania.

use glam::Vec3;

use crate::cy::{self, CARGO_X, NOSE};
use crate::lesson::{view, Ctl, CyMode, Element, Field, Module, Tab, EP};
use crate::model::a350::{engine_origin, GROUND as G};
use crate::ui::theme::icon;

fn elements() -> Vec<Element> {
    let el = |name, desc, at| Element { name, desc, at };
    let e = engine_origin();
    vec![
        el("rękaw", "Ruchomy korytarz między terminalem a drzwiami. Wydłuża się, skręca i podnosi do wysokości progu. Miech na końcu przylega do kadłuba i chroni przed deszczem.", Vec3::new(-37.5, 2.6, 8.4)),
        el("holownik", "Ciężki ciągnik, który wypycha samolot tyłem od terminalu. Samolot nie ma biegu wstecznego, a ciąg wsteczny silników przy budynku byłby niebezpieczny.", Vec3::new(NOSE - 9.0, G + 2.2, 0.0)),
        el("dyszel", "Stalowy pręt między holownikiem a kołem przednim. Ma celowo osłabiony bolec, który pęka, zanim zbyt duża siła uszkodzi podwozie.", Vec3::new(NOSE - 3.0, G + 0.6, 0.0)),
        el("agregat GPU", "Agregat prądotwórczy. Zasila samolot przez gniazdo pod nosem, więc na postoju nie trzeba włączać APU.", Vec3::new(-33.5, G + 1.7, -4.6)),
        el("wóz z wodą", "Napełnia zbiorniki wody pitnej (ok. 1100 litrów) przez złącze w spodzie kadłuba.", cy::WATER + Vec3::Y * 2.2),
        el("wóz do toalet", "Opróżnia zbiorniki ścieków przez złącze z tyłu kadłuba i dolewa płyn do płukania.", cy::LAV + Vec3::Y * 2.2),
        el("catering", "Skrzynia samochodu podnosi się na nożycach do progu drzwi. Wózki z jedzeniem wymienia się w całości na pełne.", cy::sill(3, -1.0) + Vec3::new(0.0, 3.0, -5.0)),
        el("podnośnik", "Podnosi kontenery z wózków do progu ładowni: tylna platforma jeździ w górę i w dół, a przedni most stoi przy drzwiach.", Vec3::new(CARGO_X[0], G + 3.6, -6.8)),
        el("kontenery na wózkach", "Bagaż i ładunek w kontenerach LD3. Ciągnik ciągnie po cztery wózki naraz.", Vec3::new(CARGO_X[1] - 5.0, G + 2.0, -12.0)),
        el("cysterna z paliwem", "Tankuje przez złącze pod prawym skrzydłem, ok. 2,5 tony na minutę.", Vec3::new(-1.0, G + 3.6, -17.0)),
        el("kliny", "Blokują koła na postoju. Dopiero gdy są podłożone, można zwolnić hamulec postojowy.", Vec3::new(1.3, G + 0.3, -7.0)),
        el("pachołki", "Wyznaczają strefę wokół silników, końcówek skrzydeł i ogona, w którą pojazdy nie mogą wjechać.", Vec3::new(e.x - 3.6, G + 0.8, -e.z)),
    ]
}

pub fn cycle() -> Module {
    Module {
        id: "cykl",
        title: "Od lądowania do lądowania",
        summary: "Pełny cykl pracy samolotu: obsługa naziemna, wypychanie, kołowanie, start, lot i lądowanie",
        icon: icon::AIRPLANE,
        part: None,
        elements: elements(),
        tabs: vec![
            Tab::new(
                "Samolot przy terminalu",
                view([52.0, 31.0, -66.0], [-5.0, -4.0, -5.0]),
                "Samolot zarabia, tylko gdy lata. Dlatego czas na ziemi między dwoma lotami, czyli **obsługa naziemna** (ang. turnaround), jest zaplanowany co do minuty. Dla A350 na dalekiej trasie to zwykle ok. **1,5–2 godziny**.

Wiele rzeczy dzieje się naraz. Pasażerowie wysiadają rękawami po lewej stronie samolotu, a po prawej pracują pojazdy: podnośniki wyładowują bagaż, catering wymienia jedzenie, a cysterna tankuje paliwo. Dzięki temu podziałowi ludzie i pojazdy nie wchodzą sobie w drogę.

Tutaj wszystko stoi przy samolocie jednocześnie. **Kliknij podpis**, żeby dowiedzieć się, do czego służy dany pojazd.",
            )
            .spot([-37.5, 5.4, 12.0])
            .cy(CyMode::Home),
            Tab::new(
                "Pełny cykl",
                view([-70.0, 12.0, 40.0], [-20.0, -2.0, 0.0]),
                "Jedna ciągła animacja: od chwili, gdy samolot zjechał z pasa po lądowaniu, przez obsługę przy terminalu, wypychanie, kołowanie, start i lot, aż do zjazdu z pasa po kolejnym lądowaniu. Potem zaczyna się od nowa.

**Dymki** pojawiają się przy tym, co się właśnie dzieje: przy kołach, drzwiach, rękawie, cysternie albo silnikach. Kamera sama podjeżdża w to miejsce. Widok możesz obracać i przybliżać myszą, a przy następnym zdarzeniu kamera wróci na swoją trasę.

Nazwa etapu i godzina są w lewym dolnym rogu. Gdy załoga coś przełącza (światła, APU, silniki, podwozie), kamera zagląda do kokpitu. Czas animacji jest skrócony. Z listy możesz **przeskoczyć do dowolnego etapu**.",
            )
            .spot([2.0, 6.0, 0.0])
            .cy(CyMode::Cycle)
            .ctl(Ctl::Choice { field: Field::E(EP::CyStage), label: "Etap", options: cy::SEG_OPTS }),
        ],
    }
}
