//! Moduł „Silnik”: 15 zakładek – od silnika pod skrzydłem przez paliwo, ciąg, drogę powietrza,
//! stacje, sprężarkę, komorę spalania, wały, obejście, rewers i dopalacz po rozruch, osprzęt i awarie.

use crate::lesson::{view, Ctl, EMode, Field, Module, Tab, EP};
use crate::model::a350::Part;
use crate::ui::theme::icon;

const fn e(k: EP) -> Field {
    Field::E(k)
}

const VIEW: &[(&str, f32)] = &[("przepływ powietrza", 0.0), ("siły na częściach silnika", 1.0), ("objętość kontrolna (bilans pędu)", 2.0)];
const STREAM: &[(&str, f32)] = &[("oba", 0.0), ("gorący (rdzeń)", 1.0), ("zimny (obejście)", 2.0)];
const QTY: &[(&str, f32)] = &[("ciśnienie", 0.0), ("temperatura", 1.0), ("prędkość", 2.0), ("wszystkie trzy naraz", 3.0), ("obieg Braytona (p–v)", 4.0), ("obieg Braytona (T–s)", 5.0)];
const REGIME: &[(&str, f32)] = &[("start (pełny ciąg)", 0.0), ("przelot (11 km)", 1.0), ("bieg jałowy", 2.0)];
const AIR: &[(&str, f32)] = &[("wszystkie drogi (kolor = temperatura)", 0.0), ("przez zawirowywacze", 1.0), ("otwory pierwotne", 2.0), ("otwory rozcieńczające", 3.0), ("chłodzenie ścianek", 4.0)];
const CFG: &[(&str, f32)] = &[("turboodrzutowy jednowałowy", 0.0), ("turbowentylator dwuwałowy", 1.0), ("turbowentylator trójwałowy", 2.0), ("turbowentylator z przekładnią (GTF)", 3.0)];
const RTYPE: &[(&str, f32)] = &[("kaskadowy (przesuwna osłona)", 0.0), ("drzwiowy (obrotowe drzwi)", 1.0), ("klapowy / czaszowy", 2.0)];
const SCEN: &[(&str, f32)] = &[("prawidłowy rozruch", 0.0), ("gorący start", 1.0), ("zawis (hung start)", 2.0), ("mokry start (brak zapłonu)", 3.0)];
const FAIL: &[(&str, f32)] = &[("pompaż sprężarki", 0.0), ("zderzenie z ptakiem", 1.0), ("urwanie łopaty wentylatora", 2.0), ("zgaśnięcie płomienia w ulewie", 3.0), ("pożar silnika", 4.0), ("utrata oleju (łożysko)", 5.0), ("pył wulkaniczny", 6.0), ("urwanie łopatki turbiny", 7.0)];

/// Numer zakładki przy części silnika: x – jednostki tablicowe wzdłuż osi, y i z – promień w setkach
/// jednostek tablicowych (jak w dawnej wersji); wynik w układzie samolotu (lewy silnik).
fn espot(x: f32, y: f32, z: f32) -> [f32; 3] {
    let k = crate::model::engine::EngineCfg::default().k();
    crate::model::a350::engine_mount(true).transform_point3(glam::Vec3::new((x - crate::model::engine::X_MID) * k, y * 100.0 * k, z * 100.0 * k)).to_array()
}

fn slider(k: EP, label: &'static str, min: f32, max: f32, unit: &'static str, scale: f32) -> Ctl {
    Ctl::Slider { field: e(k), label, min, max, unit, scale }
}
fn toggle(k: EP, label: &'static str) -> Ctl {
    Ctl::Toggle { field: e(k), label }
}
fn choice(k: EP, label: &'static str, options: &'static [(&'static str, f32)]) -> Ctl {
    Ctl::Choice { field: e(k), label, options }
}
fn run(label: &'static str) -> Ctl {
    Ctl::Run { field: e(EP::Run), label, label_on: "Zatrzymaj i wróć do początku" }
}

pub fn engine() -> Module {
    Module {
        id: "silnik",
        title: "Silnik",
        summary: "Silnik od środka: skąd bierze się ciąg, sprężarka, spalanie, turbina, odwracacz ciągu, tankowanie i awarie",
        icon: icon::FAN,
        part: Some(Part::Engine),
        // elementy silnika podpisuje scena silnika (zespoły i osprzęt)
        elements: Vec::new(),
        tabs: vec![
            Tab::new(
                "Turbowentylator na skrzydle",
                view([1.1, 3.9, 14.0], [0.2, 0.3, 0.0]),
                "Silnik „ożył”: jego osłona jest przecięta, a w środku kręcą się wirniki. To **Rolls-Royce Trent XWB-97** – silnik Airbusa A350-1000. Jest turbowentylatorowy, jak niemal każdy współczesny silnik pasażerski: wentylator ma **3,0 m** średnicy i **22 łopaty**, silnik waży ok. **7,5 t** i daje przy starcie ok. **431 kN** ciągu (97 000 funtów – stąd „97” w nazwie). Obróć model, zajrzyj do środka przez wycięcie i **kliknij dowolną część** albo jej podpis, żeby przeczytać, do czego służy.

Z przodu wielki **wentylator** zasysa ogromną ilość powietrza. Większość tego powietrza omija środek silnika i od razu wylatuje z tyłu – to ono daje większą część siły ciągu. Tylko niewielka część wpada do **rdzenia**: tam jest ściskana w **sprężarce**, ogrzewana spalaniem paliwa w **komorze spalania**, a potem obraca **turbinę**, która napędza wentylator i sprężarkę.

Silnik wisi na **pylonie**, który przenosi jego ciężar i siłę ciągu na skrzydło. Naciśnij **„Rozłóż silnik”**: osłona uniesie się, a części silnika rozsuną się wzdłuż osi jak na rysunku technicznym.

Wirniki Trenta XWB są osadzone na **trzech wałach**, które kręcą się z różną prędkością. W kokpicie ich obroty nazywa się N1 (wentylator), N2 (sprężarka pośrednia) i N3 (sprężarka wysokiego ciśnienia). **Jasna łopatka** na każdym wirniku pozwala zobaczyć, że wewnętrzny wał kręci się szybciej niż wentylator.",
            )
            .engine(EMode::View3d)
            .e(EP::Throttle, 0.4)
            .e(EP::Flow, 0.0)
            .ctl(Ctl::Run { field: e(EP::Explode), label: "Rozłóż silnik", label_on: "Złóż silnik" })
            .spot(espot(420.0, 2.25, 0.3)),
            Tab::new(
                "Paliwo: od cysterny do silnika",
                view([-40.0, 8.0, -44.0], [-6.0, -3.5, -12.0]),
                "Silnik pracuje, dopóki dostaje paliwo. A350-1000 zabiera go do **125 ton**, czyli ok. 159 000 litrów – tyle, ile zmieściłoby się w kilku cysternach drogowych. Samoloty odrzutowe spalają **naftę lotniczą** (oznaczenie Jet A-1). Z rafinerii trafia ona do magazynu paliw na lotnisku, a stamtąd do samolotu – cysterną albo rurociągiem ukrytym pod płytą postojową.

Scenariusz rusza sam. Pod prawe skrzydło podjeżdża **cysterna**. Mechanik najpierw łączy ją z samolotem przewodem uziemiającym (żeby iskra elektryczności statycznej nie zapaliła oparów), potem podnosi platformę i przykręca wąż do złącza tankowania pod skrzydłem.

Paliwo płynie pod ciśnieniem rurą wzdłuż skrzydła i wypełnia zbiorniki – najpierw te **w skrzydłach**, potem **środkowy** pod kadłubem. Ramka pokazuje, jak strona **FUEL** na ekranie w kokpicie, ile paliwa jest w każdym z nich.

Potem zobaczysz drogę paliwa do silnika. **Pompy** na dnie zbiornika tłoczą je rurą w skrzydle do pylonu i dalej do silnika. Tam paliwo chłodzi olej silnika, przechodzi przez filtr i pompę wysokiego ciśnienia, a na koniec trafia do **regulatora**. Regulator, sterowany przez komputer silnika, odmierza dokładnie tyle paliwa, ile potrzeba, i kieruje je do wtryskiwaczy w komorze spalania.",
            )
            .focus(Part::Engine)
            .refuel()
            .ctl(run("Rozpocznij"))
            .spot([-6.0, -1.0, 12.0]),
            Tab::new(
                "Turbowentylator w 3D",
                view([0.8, 3.0, 11.5], [0.0, 0.2, 0.0]),
                "Obracaj model myszą, zajrzyj do środka przez wycięcie i kliknij dowolną część, żeby przeczytać, do czego służy.

Przesuń suwak **„Rozłożenie silnika”**. Osłona się uniesie, a główne zespoły rozsuną się wzdłuż osi, jak na rysunku technicznym. Każdy zespół też można kliknąć.

Wirniki Trenta XWB siedzą na trzech niezależnych **wałach**, które kręcą się z różną prędkością. Wał N1 obraca wielki wentylator z przodu (napędza go sześciostopniowa turbina NP), N2 – ośmiostopniową sprężarkę pośrednią, a N3 – sześciostopniową sprężarkę wysokiego ciśnienia. Jasna łopatka na każdym wirniku pozwala zobaczyć, że wały w środku kręcą się dużo szybciej.

Zmień **średnicę wentylatora** – od 1,5 m (silnik Boeinga 737) przez 3,0 m (Trent XWB) do 3,4 m (największy dziś silnik, z Boeinga 777X). W ramce zobaczysz, jak zmieniają się masa, siła ciągu i liczba łopat: małe wentylatory mają wiele wąskich łopat z tytanu, duże – kilkanaście szerokich z kompozytu. Duży wentylator musi kręcić się wolniej, bo końce jego łopat nie mogą pędzić dużo szybciej niż dźwięk.

**Rentgen** pokazuje wnętrze bez wycinania, a **obracanie** pozwala obejrzeć silnik ze wszystkich stron.",
            )
            .engine(EMode::View3d)
            .ctl(slider(EP::Throttle, "Dźwignia ciągu", 0.0, 1.0, "%", 100.0))
            .ctl(slider(EP::Diam, "Średnica wentylatora", 1.5, 3.4, "m", 1.0))
            .ctl(slider(EP::Explode, "Rozłożenie silnika", 0.0, 1.0, "%", 100.0))
            .ctl(toggle(EP::Cut, "Przekrój (wycięcie)"))
            .ctl(toggle(EP::Flow, "Pokaż przepływ"))
            .ctl(toggle(EP::Labels, "Podpisy"))
            .ctl(toggle(EP::Xray, "Rentgen (przezroczyste obudowy)"))
            .ctl(toggle(EP::Rotate, "Obracaj model"))
            .spot(espot(240.0, 1.95, 0.4)),
            Tab::new(
                "Skąd się bierze ciąg",
                view([-2.0, 2.5, 14.7], [-0.6, 0.0, 0.0]),
                "Silnik odrzutowy zasysa powietrze, rozpędza je i wyrzuca do tyłu. Skoro pcha powietrze do tyłu, to powietrze pcha silnik – a z nim cały samolot – do przodu. Tę siłę nazywa się **ciągiem** (zielona strzałka). Działa to tak samo jak odrzut przy wypuszczeniu nadmuchanego balonika.

Ciąg zależy od dwóch rzeczy: **ile powietrza** przechodzi przez silnik w każdej sekundzie i **o ile szybciej** wylatuje, niż wpadło. Inżynier zapisze to wzorem **F = ṁ · (vⱼ − v₀)** (ṁ – ilość powietrza na sekundę, vⱼ – prędkość wylotu, v₀ – prędkość lotu).

Pilot nie ustawia tych wielkości osobno, tylko przesuwa **dźwignię ciągu**: wentylator kręci się szybciej, zasysa więcej powietrza i mocniej je rozpędza. Zwiększ **prędkość lotu**: powietrze wpada do silnika już rozpędzone, więc silnik mniej je przyspiesza i ciąg spada. Podnieś **wysokość**: powietrze jest rzadsze, więc przez silnik przechodzi go mniej. Na wysokości 11 km ten sam silnik daje tylko ok. **20–25%** ciągu ze startu – i tyle w przelocie wystarcza.

Ten sam ciąg można dostać na dwa sposoby: rozpędzić **dużo powietrza trochę** albo **mało powietrza bardzo**. Silniki samolotów pasażerskich wybierają pierwszy sposób – większość ciągu daje u nich chłodne powietrze z wielkiego wentylatora.

Przełącz **widok**. „Siły na częściach” pokazuje, że ciąg to suma nacisków na wiele powierzchni w silniku: jedne części powietrze pcha do przodu, inne do tyłu. „Objętość kontrolna” to sposób inżynierów: zamiast liczyć każdą część, wystarczy porównać powietrze wchodzące do wyobrażonego pudełka wokół silnika z tym, które z niego wychodzi.",
            )
            .engine(EMode::Thrust)
            .e(EP::Throttle, 1.0)
            .ctl(slider(EP::Throttle, "Dźwignia ciągu", 0.0, 1.0, "%", 100.0))
            .ctl(slider(EP::V0, "Prędkość lotu v₀", 0.0, 260.0, "m/s", 1.0))
            .ctl(slider(EP::Alt, "Wysokość lotu", 0.0, 12000.0, "m", 1.0))
            .ctl(choice(EP::View, "Widok", VIEW))
            .spot(espot(900.0, 0.75, 0.7)),
            Tab::new(
                "Droga powietrza",
                view([-0.1, 2.4, 10.5], [0.2, 0.2, 0.0]),
                "Silnik odrzutowy działa podobnie jak silnik samochodu: **ssanie → sprężanie → spalanie → rozprężanie**. Różnica jest taka, że w samochodzie te cztery etapy dzieją się po kolei w jednym cylindrze, a tu – wszystkie naraz, każdy w innym miejscu silnika, bez przerwy.

Jasny znacznik to **jedna porcja powietrza**. Leci przez silnik, a model podświetla część, w której akurat jest. W ramce widać, na jakim etapie jest porcja oraz jakie ma ciśnienie i temperaturę.

Przełącz strumień na **zimny**: to powietrze omija środek silnika – nie trafia do spalania ani do turbin – a mimo to daje większość ciągu.

Zwróć uwagę: w komorze spalania kropki **zwalniają**, bo powietrze musi tam płynąć wolno, żeby płomień nie zgasł. W dyszy na końcu wyraźnie **przyspieszają**. Pasek w ramce dzieli drogę porcji na te cztery etapy, a rysunek pod nim pokazuje te same etapy w cylindrze silnika samochodu.

Naprawdę cała podróż przez środek silnika trwa ułamek sekundy. Suwakiem możesz ją zwolnić albo przyspieszyć.",
            )
            .engine(EMode::AirPath)
            .e(EP::Throttle, 0.7)
            .ctl(choice(EP::Stream, "Strumień", STREAM))
            .ctl(toggle(EP::Follow, "Śledź porcję powietrza"))
            .ctl(toggle(EP::Trail, "Ślad za porcją"))
            .ctl(slider(EP::Pace, "Tempo porcji", 0.25, 2.0, "×", 1.0))
            .ctl(slider(EP::Throttle, "Dźwignia ciągu", 0.0, 1.0, "%", 100.0))
            .spot(espot(120.0, 1.15, 0.85)),
            Tab::new(
                "Ciśnienie, temperatura, prędkość",
                view([0.4, 2.8, 10.8], [0.4, 0.0, 0.0]),
                "Przesuwaj **różową płaszczyznę** wzdłuż silnika. Kropki są pokolorowane według wybranej wielkości, a wykres w ramce pokazuje, jak zmienia się ona w kolejnych miejscach.

W sprężarkach Trenta XWB ciśnienie rośnie ok. **50 razy**, a temperatura – do ok. 600 °C. Samo ściskanie mocno grzeje powietrze, tak jak pompka rowerowa robi się ciepła przy pompowaniu. W komorze spalania ciśnienie prawie się nie zmienia, za to temperatura skacze do ok. **1600 °C** – więcej, niż wytrzymuje wiele metali. Turbiny odbierają gorącym gazom energię, więc za nimi ciśnienie i temperatura spadają. Dysza na końcu zamienia resztę ciśnienia na prędkość wylotu.

Wybierz **obieg Braytona** – to uproszczony, podręcznikowy model pracy silnika. Cztery etapy tworzą na wykresie zamkniętą pętlę: im większe jej pole, tym więcej pracy silnik wykonuje z każdego kilograma powietrza. Wersja T–s (temperatura–entropia) pokazuje też straty: w prawdziwym silniku nic nie działa idealnie.

Inżynierowie numerują ważne miejsca w silniku – to tzw. **stacje**: 2 – przed wentylatorem, 3 – za sprężarką, 4 – za komorą spalania, 5 – za turbiną, 9 – wylot dyszy. Tabela w ramce podaje wartości w każdej z nich.

Zmień **stan pracy**: w przelocie na 11 km ciśnienia są ok. trzy razy niższe, bo powietrze jest rzadkie, a na biegu jałowym sprężarka prawie nie ściska powietrza i komora jest dużo chłodniejsza.",
            )
            .engine(EMode::Stations)
            .ctl(choice(EP::Q, "Wielkość", QTY))
            .ctl(choice(EP::Regime, "Stan pracy", REGIME))
            .ctl(slider(EP::X, "Położenie w silniku", 0.0, 900.0, "", 1.0))
            .ctl(toggle(EP::Stations, "Numery stacji"))
            .spot(espot(450.0, 0.85, 0.85)),
            Tab::new(
                "Sprężarka osiowa",
                view([-0.1, 2.0, 5.3], [-0.9, 0.1, 0.0]),
                "Sprężarka ściska powietrze, zanim trafi ono do spalania. Składa się z wielu **stopni**. Każdy stopień to dwa rzędy łopatek: **wirnik** (łopatki, które się obracają) i **kierownica** (łopatki nieruchome). Im dalej w głąb silnika, tym łopatki są mniejsze i jest ich więcej, bo ściśnięte powietrze zajmuje coraz mniej miejsca. Ostatnie wirniki są ze stali, bo powietrze jest tam już gorące.

Zmieniaj **liczbę stopni** – model przebudowuje się na bieżąco. Wirnik popycha powietrze i nadaje mu energię. Kanały między łopatkami się rozszerzają, więc powietrze zwalnia, a jego ciśnienie rośnie. Kierownica prostuje strumień i jeszcze trochę podnosi ciśnienie.

Jeden stopień podnosi ciśnienie tylko 1,2–1,4 razy, ale efekty kolejnych stopni się **mnożą**: sześć stopni sprężarki WP Trenta XWB po ok. 1,32 daje razem ok. 5 razy, a przed nią jeszcze osiem stopni sprężarki pośredniej i wentylator. Jeśli stopień próbuje ścisnąć powietrze za mocno, przepływ się zrywa i może dojść do **pompażu** – powietrze gwałtownie cofa się do przodu z hukiem, jak przy kichnięciu silnika.

Zmniejsz **obroty N2**. Część kierownic jest przestawna – przy małych obrotach przymykają się, a zawory upustowe wypuszczają nadmiar powietrza. Wyłącz te mechanizmy: przy niskich obrotach łopatki ustawiają się do powietrza pod złym kątem i punkt pracy na wykresie wchodzi w obszar pompażu.

Na obudowie widać też miedziane **kolektory**, którymi silnik oddaje część sprężonego powietrza samolotowi – np. do klimatyzacji.",
            )
            .engine(EMode::Compressor)
            .e(EP::Labels, 0.0)
            .ctl(slider(EP::Stages, "Liczba stopni sprężarki WP", 1.0, 14.0, "", 1.0))
            .ctl(slider(EP::Pis, "Spręż stopnia (wzrost ciśnienia)", 1.1, 1.5, "×", 1.0))
            .ctl(slider(EP::N2, "Obroty N2", 0.5, 1.04, "%", 100.0))
            .ctl(toggle(EP::Vsv, "Geometria zmienna (VSV i VBV)"))
            .ctl(toggle(EP::CExplode, "Rozłóż sprężarkę na stopnie"))
            .spot(espot(390.0, 0.5, 0.95)),
            Tab::new(
                "Komora spalania",
                view([1.0, 1.8, 4.7], [0.1, 0.2, 0.0]),
                "Za sprężarką powietrze pędzi tak szybko, że płomień by się w nim nie utrzymał – jak zapałka na wietrze. Dlatego najpierw zwalnia w rozszerzającym się kanale (**dyfuzorze**). Przy każdym z wtryskiwaczy paliwa, rozstawionych dookoła komory, są **zawirowywacze**: łopatki, które zakręcają powietrze w wir. Gorące spaliny krążą w tym wirze i przez cały czas zapalają świeżą mieszankę.

Spalanie odbywa się w pierścieniowej rurze – **płomieniówce**. Tylko ok. ¼ powietrza wchodzi do niej od przodu, przez zawirowywacze, do **strefy pierwotnej**, gdzie płonie paliwo. Reszta opływa płomieniówkę z zewnątrz i wpada do niej przez otwory w ściankach. Mniejsze **otwory pierwotne** domykają wir od tyłu, większe **otwory rozcieńczające** studzą spaliny przed turbiną, a drobne szczeliny tworzą przy ściankach **chłodną warstwę**, która je chroni. Wybierz jedną drogę w polu „Powietrze”, żeby zobaczyć jej udział.

Zwiększ **przepływ paliwa**: płomienie rosną, rośnie temperatura gazów przed turbiną, a z nią moc silnika. To ta temperatura ogranicza moc silnika – łopatki turbiny wytrzymują ją tylko dzięki chłodzeniu powietrzem od środka i ceramicznym powłokom.

**Świece zapłonowe** pracują przy uruchamianiu silnika i wtedy, gdy płomień mógłby zgasnąć, np. w ulewie.",
            )
            .engine(EMode::Combustor)
            .e(EP::Labels, 0.0)
            .ctl(slider(EP::Fuel, "Przepływ paliwa", 0.0, 1.0, "%", 100.0))
            .ctl(choice(EP::Air, "Powietrze", AIR))
            .ctl(toggle(EP::CExplode, "Rozłóż komorę"))
            .spot(espot(515.0, 0.55, 0.95)),
            Tab::new(
                "Turbina i wały (N1, N2)",
                view([0.5, 2.3, 9.6], [0.2, 0.0, 0.0]),
                "Turbina działa odwrotnie niż sprężarka: gorące gazy rozprężają się na jej łopatkach i kręcą nią jak wiatr wiatrakiem. Turbina nie daje ciągu – całą swoją moc przekazuje **wałem** do przodu, do sprężarki i wentylatora.

Wentylator jest wielki, więc musi kręcić się wolno – końce jego łopat nie mogą pędzić dużo szybciej niż dźwięk. Mała sprężarka w środku działa dobrze dopiero przy dużych obrotach. Dlatego części silnika połączono w osobne **wały**, które kręcą się z różną prędkością. Na modelu wirniki mają **kolor swojego wału**.

Porównaj różne układy: z jednym, dwoma albo trzema wałami (trzy ma właśnie Trent XWB z A350 – to układ domyślny) oraz silnik **z przekładnią**, w którym wentylator kręci się ok. trzy razy wolniej niż napędzająca go turbina – jak przy redukcji biegów.

Wały obracają się w **łożyskach**. Łożyska kulkowe przejmują siłę wzdłuż osi – to przez nie ciąg wentylatora trafia na obudowę silnika. Łożyska wałeczkowe trzymają wał tylko na boki i pozwalają mu się wydłużać, gdy się nagrzeje. Za turbiną widać **tylną ramę**, która podpiera wały.",
            )
            .engine(EMode::Shafts)
            .e(EP::Throttle, 0.8)
            .e(EP::Labels, 0.0)
            .ctl(choice(EP::Cfg, "Układ", CFG))
            .ctl(slider(EP::Throttle, "Dźwignia ciągu", 0.0, 1.0, "%", 100.0))
            .ctl(toggle(EP::Bearings, "Podpisy łożysk"))
            .spot(espot(610.0, 0.45, 0.95)),
            Tab::new(
                "Bypass – po co wielki wentylator",
                view([0.6, 4.0, 14.9], [0.0, 0.0, 0.0]),
                "Większość powietrza zassanego przez wentylator omija środek silnika – po angielsku **bypass**. **Stosunek obejścia** mówi, ile kilogramów powietrza omija środek na każdy kilogram, który przez niego przechodzi. Przesuwaj suwak – wentylator i osłona rosną, a środek silnika zostaje ten sam.

Przy tej samej mocy środka silnika większy wentylator rozpędza **więcej powietrza, ale wolniej**. To się opłaca: powietrze wyrzucone za samolot zbyt szybko unosi ze sobą zmarnowaną energię. Im mniejsza różnica między prędkością wylotu a prędkością lotu, tym mniej paliwa się marnuje. Do tego wolniejszy strumień jest dużo **cichszy** – hałas rośnie bardzo szybko wraz z prędkością spalin.

Dlaczego więc myśliwce mają małe obejście? Latają bardzo szybko i potrzebują szybkiego strumienia oraz smukłego kadłuba. A w samolotach pasażerskich wentylatora nie da się powiększać bez końca: rośnie masa, opór osłony i brakuje miejsca pod skrzydłem.

Zobacz, jak zmienia się budowa. Bez wentylatora to silnik **turboodrzutowy**, jak w pierwszych odrzutowcach. Przy małym obejściu osłona ciągnie się do końca, a oba strumienie mieszają się przed **wspólną dyszą**. Przy dużym osłona jest krótka, a chłodne powietrze ma własny wylot. Gdy obejście przekracza ok. 12, wentylator musiałby kręcić się zbyt wolno dla napędzającej go turbiny – dlatego pojawia się **przekładnia**. Wykres pokazuje, że zysk rośnie coraz wolniej, a coraz cięższa i większa osłona w końcu go zjada.",
            )
            .engine(EMode::Bypass)
            .e(EP::V0, 230.0)
            .e(EP::Labels, 0.0)
            .ctl(slider(EP::Bpr, "Stosunek obejścia BPR", 0.0, 13.0, "", 1.0))
            .ctl(slider(EP::V0, "Prędkość lotu", 80.0, 300.0, "m/s", 1.0))
            .spot(espot(320.0, 1.35, 0.6)),
            Tab::new(
                "Odwracacz ciągu (rewers)",
                view([-2.2, 3.8, 11.8], [0.6, 0.4, 0.0]),
                "Po przyziemieniu **odwracacz ciągu** (potocznie „rewers”) kieruje część strumienia z silnika skośnie do przodu – silnik zaczyna hamować samolot. Odciąża to hamulce kół, co szczególnie pomaga na mokrym albo oblodzonym pasie.

Przesuń suwak „Wysunięcie”. W silniku z dużym wentylatorem zawraca się głównie **chłodne powietrze z wentylatora**: tylna część osłony odsuwa się, odsłania kratki z zakrzywionymi łopatkami, a klapki w środku zamykają drogę powietrza do tyłu. Środek silnika dalej pcha do przodu, więc siła hamowania to tylko część pełnego ciągu. Typ odwracacza możesz zmienić w polu „Typ” – drzwiowy ma obrotowe drzwi w osłonie, a klapowy dwie czasze, które zamykają się za wylotem.

Odwracacz da się włączyć tylko na ziemi (czujniki w podwoziu muszą wyczuć ciężar samolotu) i tylko przy dźwigni ciągu ustawionej na minimum. Przy ok. 60–70 węzłach (110–130 km/h) pilot zmniejsza go do minimum, żeby silnik nie zassał z powrotem własnych spalin i brudu z pasa.",
            )
            .engine(EMode::Reverser)
            .e(EP::Labels, 0.0)
            .ctl(choice(EP::RType, "Typ", RTYPE))
            .ctl(slider(EP::Deploy, "Wysunięcie", 0.0, 1.0, "%", 100.0))
            .spot(espot(660.0, 1.55, 0.45)),
            Tab::new(
                "Dopalacz",
                view([3.2, 3.7, 14.7], [1.6, 0.0, 0.0]),
                "Ta zakładka wychodzi poza samoloty pasażerskie. Za turbiną w spalinach zostaje jeszcze sporo tlenu – w komorze spala się tylko część powietrza. **Dopalacz** wtryskuje tam dodatkowe paliwo i spala je jeszcze raz. Mają go samoloty wojskowe (miał też naddźwiękowy Concorde).

To zupełnie inny silnik niż pasażerski: smukły, bez wielkiej osłony, z małym wentylatorem i wąskim kanałem obejściowym. **Mieszalnik** łączy oba strumienie przed dopalaczem, a **stabilizatory płomienia** utrzymują ogień w szybkim strumieniu. Kliknij części, żeby poznać ich rolę.

Dysza najpierw się zwęża, potem rozszerza. W najwęższym miejscu (**gardzieli**) strumień osiąga prędkość dźwięku, a za nią – przekracza ją. Gorętsze gazy zajmują więcej miejsca, więc po włączeniu dopalacza gardziel musi się **otworzyć**. Włącz dopalacz przy wąskiej dyszy i zobacz ostrzeżenie, a potem otwórz dyszę do ok. 0,75.

Zysk: ok. 50% więcej ciągu. Koszt: kilka razy większe zużycie paliwa – dlatego dopalacza używa się tylko przez krótką chwilę, np. przy starcie myśliwca. Jasne **„diamenty”** w płomieniu to fale uderzeniowe w strumieniu szybszym niż dźwięk.",
            )
            .engine(EMode::Afterburner)
            .ctl(toggle(EP::Ab, "Dopalacz"))
            .ctl(slider(EP::Nozzle, "Otwarcie dyszy", 0.0, 1.0, "%", 100.0))
            .spot(espot(800.0, 0.35, 0.85)),
            Tab::new(
                "Rozruch silnika",
                view([1.1, 1.9, 12.1], [-0.4, -0.6, 0.0]),
                "Silnika odrzutowego nie da się po prostu „odpalić”. Najpierw trzeba rozkręcić jego środek, żeby sprężarka tłoczyła dość powietrza do spalania. Robi to **rozrusznik** – mała turbinka napędzana sprężonym powietrzem z APU (pomocniczego silnika w ogonie) albo z drugiego, już pracującego silnika.

Rozruch rusza sam – patrz na model oraz na ekran silników w ramce. Najpierw rusza środek silnika (wał **N2**), potem wentylator. Przy ok. 20–25% obrotów iskrzą świece, w komorze pojawia się płomień i gwałtownie rośnie **temperatura spalin (EGT)**. Przy ok. 50% silnik przyspiesza już sam, a rozrusznik się wyłącza.

W wyciętej ćwiartce widać drogę powietrza rozruchowego (niebieskie kropki) z pylonu do rozrusznika pod obudową wentylatora; rozrusznik przez skrzynkę napędów i wałek kręci środkiem silnika. **Paliwo** (pomarańczowe kropki) płynie z pylonu przez regulator do wtryskiwaczy – ale dopiero wtedy, gdy regulator je wpuści. Tempo kropek odpowiada przepływowi paliwa (FF) na ekranie.

Wypróbuj też nieudane rozruchy – po wyborze scenariusza rozruch zaczyna się od nowa. **Gorący start**: temperatura spalin przekracza dozwoloną granicę. **Zawis**: silnik się zapala, ale obroty utykają na ok. 40%. **Mokry start**: paliwo płynie, ale się nie zapala. W każdym przypadku komputer silnika odcina paliwo, a rozrusznik dalej kręci silnikiem „na sucho”, żeby go schłodzić i wydmuchać resztki paliwa. Wartości na wskaźnikach są przykładowe.",
            )
            .engine(EMode::Start)
            .e(EP::Labels, 0.0)
            .ctl(run("Rozpocznij"))
            .ctl(choice(EP::Scenario, "Scenariusz", SCEN))
            .ctl(slider(EP::Speed, "Tempo", 0.5, 4.0, "×", 1.0))
            .spot(espot(300.0, -1.35, 0.8)),
            Tab::new(
                "Osprzęt silnika",
                view([-0.5, -2.2, 6.5], [-1.7, -1.2, 0.0]),
                "Pod osłoną, na dole obudowy wentylatora, jest **osprzęt** (dolna połowa osłony jest tu wycięta) – urządzenia, których silnik potrzebuje do pracy, i te, którymi zasila samolot. Napędza je sam silnik: koło zębate na wale w środku silnika kręci **wałek**, a ten – **skrzynkę napędów** z rzędem kół zębatych.

Na skrzynce wiszą: **rozrusznik**, **generator** prądu dla samolotu, **pompa hydrauliczna** (dla sterów, podwozia i hamulców), mała prądnica zasilająca komputer silnika, pompa oleju i **pompa paliwa z regulatorem**. Obok są części bez własnego napędu: zbiornik i filtr oleju, filtr paliwa i **wymiennik ciepła**, w którym zimne paliwo chłodzi gorący olej. Na obudowie wentylatora siedzi **komputer silnika** (FADEC).

Gdy silnik pracuje, widać dwa obiegi. **Olej** (żółte kropki) płynie ze zbiornika przez pompę i filtr do łożysk, a wraca przez wymiennik, w którym oddaje ciepło. **Paliwo** (pomarańczowe) przychodzi ze zbiornika w skrzydle przez pylon, ogrzewa się w wymienniku, przechodzi przez filtr i regulator do wtryskiwaczy.

Wyłącz silnik – oba obiegi stają, bo pompy napędza ten sam wał.",
            )
            .engine(EMode::Accessories)
            .ctl(toggle(EP::EngRun, "Silnik pracuje (bieg jałowy)"))
            .spot(espot(440.0, -1.3, 0.95)),
            Tab::new(
                "Awarie w locie",
                view([1.2, 3.2, 12.4], [0.0, -0.2, 0.0]),
                "Dzisiejsze silniki są bardzo niezawodne – wyłączenie w locie zdarza się raz na setki tysięcy godzin pracy. Mimo to każdy samolot dwusilnikowy musi bezpiecznie dolecieć na jednym silniku, a piloci regularnie ćwiczą awarie w symulatorach.

Wybierz awarię – jej przebieg rusza sam, a **„Jeszcze raz”** w górnym pasku go powtarza. Załoga reaguje według listy czynności wyświetlonej na ekranie **ECAM** – w ramce widać komunikat i kolejne kroki. Obserwuj model, wskaźniki (także **ciśnienie i temperaturę oleju** oraz **drgania**) i komunikaty, które widzą piloci.

Każda awaria daje inne objawy: pompaż – huki i skoki temperatury, wyciek oleju – spadające ciśnienie oleju, uszkodzony wirnik – drgania, pożar – dzwonek i czerwony komunikat, pył wulkaniczny – rosnąca temperatura spalin i iskry przed wlotem.

Zwróć uwagę na **wiatrakowanie**: wyłączony silnik dalej się obraca, kręcony pędem powietrza jak wiatrak. Dzięki temu w locie da się go ponownie uruchomić, a napędzane przez niego pompy jeszcze przez chwilę pracują. Przebiegi są przykładowe, wzorowane na typowych zdarzeniach.",
            )
            .engine(EMode::Failures)
            .e(EP::Labels, 0.0)
            .ctl(run("Rozpocznij"))
            .ctl(choice(EP::Failure, "Awaria", FAIL))
            .ctl(slider(EP::Speed, "Tempo", 0.5, 3.0, "×", 1.0))
            .spot(espot(200.0, -0.95, 1.15)),
        ],
    }
}
