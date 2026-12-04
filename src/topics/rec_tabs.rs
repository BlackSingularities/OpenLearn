//! Moduł „Czarne skrzynki”: rejestratory lotu w ogonie – co zapisują, z czego są zbudowane, jak przetrwają
//! katastrofę i jak się je odnajduje.

use glam::Vec3;

use crate::lesson::{view, Ctl, Element, Field, Module, Tab, EP};
use crate::rec::{self, RecMode};
use crate::ui::theme::icon;

fn run() -> Ctl {
    Ctl::Run { field: Field::E(EP::Run), label: "Rozpocznij", label_on: "Zatrzymaj" }
}

fn flight(t: Tab) -> Tab {
    t.plane(|p| {
        p.air = 1.0;
        p.gear_up = 1.0;
        p.thrust = 0.6;
    })
}

fn elements() -> Vec<Element> {
    let el = |name, desc, at| Element { name, desc, at };
    let (f, c) = (rec::FDR_P, rec::CVR_P);
    vec![
        el("rejestrator danych lotu (FDR)", "Zapisuje kilka tysięcy parametrów lotu: wysokość, prędkość, kurs, położenie sterów, pracę silników, ustawienia autopilota i wiele innych – co najmniej 25 ostatnich godzin. Stoi w tylnej części kadłuba, bo przy wypadku ta część zwykle najmniej się niszczy.", f + Vec3::new(-0.45, 0.5, 0.7)),
        el("rejestrator rozmów w kokpicie (CVR)", "Nagrywa dźwięk z kokpitu: rozmowy pilotów, łączność radiową, alarmy i odgłosy. Nowe samoloty nagrywają co najmniej 25 ostatnich godzin. Stoi obok rejestratora danych.", c + Vec3::new(0.55, -0.38, 0.8)),
        el("nadajniki podwodne", "Małe walce przykręcone z przodu obu rejestratorów. W wodzie same się włączają i przez co najmniej 90 dni co sekundę wysyłają pisk, który słychać w promieniu 2–3 km.", f + Vec3::new(-1.0, -0.2, 0.8)),
        el("nadajnik awaryjny ELT", "Nadajnik w grzbiecie kadłuba z anteną na zewnątrz. Włącza się sam przy silnym uderzeniu (albo przyciskiem w kokpicie) i wysyła przez satelity sygnał z położeniem samolotu do służb ratunkowych.", rec::elt_ant() + Vec3::new(-0.4, 0.55, 0.3)),
        el("jednostka zbierająca dane", "Komputer w przedziale awioniki pod kokpitem. Zbiera dane z komputerów samolotu, wybiera te, które trzeba zapisać, i wysyła je do rejestratora danych. Ich kopię można też zgrać na ziemi do codziennych analiz bezpieczeństwa.", rec::DAU_P + Vec3::new(0.0, -0.6, 1.2)),
        el("mikrofon kokpitu", "Mikrofon na panelu nad głowami pilotów. Zbiera wszystkie dźwięki w kokpicie: rozmowy, alarmy, kliknięcia przełączników. Pozostałe trzy ścieżki rejestratora rozmów to mikrofony w słuchawkach załogi.", rec::MIC_P + Vec3::new(0.2, 0.75, 0.5)),
        el("czujniki prędkości i wysokości", "Rurki Pitota, otworki ciśnienia statycznego i czujniki kąta natarcia na nosie samolotu. To z nich pochodzą zapisane prędkość i wysokość. Dane dają też czujniki w silnikach, przy sterach i w podwoziu.", crate::model::a350::fus_pt(-33.0, 1.45, 0.3)),
        el("przewody do rejestratorów", "Dane i dźwięk biegną przewodami spod kokpitu, pod podłogą kabiny, aż do ogona. Rejestratory mają też własne zasilanie awaryjne, żeby nagrywały jeszcze przez kilka minut po utracie prądu w samolocie.", Vec3::new(17.0, -1.0, 1.7)),
    ]
}

pub fn recorders() -> Module {
    let b = rec::bench();
    let tp = rec::test_p();
    let top = rec::top();
    Module {
        id: "czarne-skrzynki",
        title: "Czarne skrzynki",
        summary: "Rejestratory lotu w ogonie: co zapisują, z czego są zbudowane, jak przetrwają katastrofę i jak się je odnajduje",
        icon: icon::RECORD,
        part: None,
        elements: elements(),
        tabs: vec![
            Tab::new(
                "Rejestratory lotu",
                view([26.6, 2.9, 6.0], [22.4, 1.1, 0.2]),
                "„Czarne skrzynki” to dwa **rejestratory lotu**. Wcale nie są czarne – maluje się je na jaskrawy pomarańczowy kolor, żeby łatwo je znaleźć. **Rejestrator danych** zapisuje, co robi samolot: prędkość, wysokość, położenie sterów, pracę silników i tysiące innych wartości. **Rejestrator rozmów** nagrywa dźwięk w kokpicie.

W A350 oba stoją w tylnej części kadłuba, nad sufitem kabiny, tuż przed tylną grodzią. Ta część samolotu przy wypadku zwykle najmniej ucierpi. Dane płyną do nich przewodami z przedziału awioniki pod kokpitem, a dźwięk – z mikrofonów w kokpicie. Rejestratory są pokazane prześwietlone przez poszycie.

Kliknij podpisy części. Numery na modelu prowadzą do zakładek: co zapisuje rejestrator danych, co nagrywa rejestrator rozmów, co jest w środku, jakie próby przechodzi i jak się go odnajduje po wypadku.",
            )
            .rec(RecMode::Home)
            .spot([22.2, 2.1, 1.0]),
            flight(Tab::new(
                "Rejestrator danych lotu",
                view([-30.0, 12.0, 44.0], [-4.0, -1.0, 5.0]),
                "Skąd rejestrator wie, co robi samolot? Przebieg rusza sam. Zobaczysz, jak wyniki pomiarów z czujników na nosie, silnikach, skrzydłach i ogonie płyną do jednostki zbierającej dane pod kokpitem, a stamtąd jednym przewodem do ogona. Ekran w rogu pokazuje kilka zapisywanych wartości.",
            ))
            .rec(RecMode::Data)
            .ctl(run())
            .spot([-28.3, -1.2, 1.4]),
            flight(Tab::new(
                "Rejestrator rozmów",
                view([-21.5, 4.6, 12.5], [-31.4, 0.2, 0.0]),
                "Drugi rejestrator nagrywa dźwięk w kokpicie. Zobaczysz, skąd biorą się cztery ścieżki nagrania, ile godzin się mieści i kiedy można je skasować. Ekran w rogu pokazuje ścieżki tak, jak nagrywa je rejestrator.",
            ))
            .rec(RecMode::Voice)
            .ctl(run())
            .spot([-33.0 + crate::model::a350::FWD, 1.6, 0.8]),
            Tab::new(
                "Co jest w środku",
                view([b.x + 3.4, top + 1.5, b.z + 5.0], [b.x - 0.6, top + 1.3, b.z - 2.2]),
                "Mechanik wyjmuje rejestrator danych z samolotu i kładzie go na stole obok ogona. Zdejmiemy pokrywę, rozłożymy moduł pamięci warstwa po warstwie i pokażemy nadajnik, który pomaga znaleźć rejestrator pod wodą.",
            )
            .rec(RecMode::Build)
            .ctl(run())
            .spot((b + Vec3::new(0.0, 0.45, 0.0)).to_array()),
            Tab::new(
                "Próby wytrzymałości",
                view([tp.x - 0.42, top + 0.53, tp.z + 1.28], [tp.x, top + 0.1, tp.z]),
                "Zanim nowy typ rejestratora trafi do samolotów, jego moduł pamięci musi przejść ciężkie próby: uderzenie, przebicie, zgniatanie, pożar i ciśnienie głębin oceanu. Zobacz je po kolei. Po każdej z nich zapis musi dać się odczytać.",
            )
            .rec(RecMode::Tests)
            .ctl(run())
            .spot((tp + Vec3::new(0.3, 0.4, 0.0)).to_array()),
            flight(Tab::new(
                "Odnajdywanie po wypadku",
                view([4.0, 16.0, 42.0], [8.0, 0.0, 0.0]),
                "Rejestrator na nic się nie przyda, jeśli nikt go nie znajdzie. Zobaczysz, jak samolot sam informuje o swoim położeniu, jak nadajniki pomagają odnaleźć szczątki na lądzie i pod wodą i co dzieje się z rejestratorem w laboratorium.",
            ))
            .rec(RecMode::Search)
            .ctl(run())
            .spot((rec::elt_ant() + Vec3::new(0.0, 0.6, 0.0)).to_array()),
        ],
    }
}
