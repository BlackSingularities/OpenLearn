//! Samolot pasażerski na przykładzie Airbusa A320ceo: spacer dookoła i moduły podzespołów.
//! Etap 4 przejścia z A350: płatowiec, silnik, podwozie, drzwi, światła i APU z modułami.

use crate::lesson::{view, Anim, Ctl, Element, Field, Module, Tab, Topic};
use crate::model::a320::Part;
use crate::ui::theme::icon;
use glam::Vec3;

pub fn topic() -> Topic {
    Topic {
        id: "a320",
        title: "Samolot pasażerski",
        summary: "Airbus A320 w 3D – najpopularniejszy samolot rodziny wąskokadłubowej Airbusa. Model powstaje od nowa, podzespół po podzespole.",
        accent: [14, 165, 233],
        tour: tour(),
        modules: vec![cockpit(), engine(), gear(), doors(), lights(), apu(), cabin()],
        labels: vec![
            (Part::Engine, Vec3::new(-5.6, -0.4, 7.2)),
            (Part::Gear, Vec3::new(-0.2, -3.0, 4.6)),
            (Part::Doors, Vec3::new(-12.85, 0.6, 2.1)),
            (Part::Lights, Vec3::new(2.8, 0.4, 17.1)),
            (Part::Apu, Vec3::new(18.0, 1.4, 0.0)),
            (Part::Cabin, Vec3::new(-6.0, 2.3, 0.0)),
            (Part::Cockpit, Vec3::new(-16.0, 1.2, 0.9)),
        ],
    }
}

fn tour() -> Vec<Tab> {
    vec![Tab::new(
        "Airbus A320",
        view([-34.0, 12.0, 40.0], [0.8, -0.5, 0.0]),
        "**Airbus A320** to dwusilnikowy samolot pasażerski z jednym przejściem między fotelami. Zabiera zwykle \
         od 150 do 180 pasażerów i lata na trasach do około 6000 km. To pierwszy samolot pasażerski, w którym \
         pilot nie porusza sterami przez linki, tylko przez komputery (tzw. fly-by-wire), a zamiast wolantu \
         ma z boku mały drążek – **sidestick**.\n\n\
         Rodzina A320 ma kilka odmian różniących się długością kadłuba (A318, A319, A320 i A321) oraz \
         silnikami: starsza wersja **ceo** lata na silnikach CFM56 albo V2500, nowsza **neo** – na LEAP-1A \
         albo PW1100G. Tutaj oglądamy podstawowy **A320ceo z silnikami CFM56-5B**; o pozostałych \
         odmianach opowie osobny moduł.\n\n\
         Model jest budowany od nowa, podzespół po podzespole. Jest już płatowiec: kadłub (37,6 m długości, \
         przekrój około 4 m), skrzydło o rozpiętości 34,1 m z małymi płetwami na końcach (tzw. wingtip fence, \
         znak rozpoznawczy wersji ceo), usterzenie, chowane podwozie, drzwi i okna, światła, APU w ogonie, kabina z fotelami, \
         ładownie i silniki **CFM56-5B** z całym środkiem. Kliknij podpis części, żeby otworzyć jej moduł. Kabina pasażerska \
         i ładownie są w środku – zobaczysz je w przekroju. Kokpit ma panele, dźwignie i działające ekrany.",
    )]
}

/* ------------------------------------------------------------------ silnik */

/// Ujęcia lewego silnika (wlot w x ≈ −6,6 m, oś na wysokości −2,0 m, 5,8 m od osi samolotu).
const ENG_TARGET: [f32; 3] = [-4.6, -2.0, 5.8];

fn thrust_slider() -> Ctl {
    Ctl::Slider { field: Field::Thrust, label: "Ciąg (dźwignia)", min: 0.0, max: 1.0, unit: "%", scale: 100.0 }
}

fn engine() -> Module {
    Module {
        id: "silnik",
        title: "Silnik",
        summary: "CFM56-5B od środka: wentylator i obejście, sprężarka, komora spalania, turbina, dwa wały, rozruch i odwracacz ciągu",
        icon: icon::FAN,
        part: Some(Part::Engine),
        elements: engine_elements(),
        tabs: vec![
            Tab::new(
                "Silnik pod skrzydłem",
                view([-16.0, -0.8, 14.0], ENG_TARGET),
                "Nasz A320 ma dwa silniki **CFM56-5B**. Robi je spółka CFM International, wspólne dziecko \
                 amerykańskiego GE i francuskiego Safrana. To najpopularniejszy silnik samolotów pasażerskich \
                 w historii – zbudowano ich ponad 30 tysięcy, także dla Boeinga 737.\n\n\
                 Każdy silnik waży ok. **2,4 tony**, ma wentylator o średnicy **1,73 m** i pcha samolot siłą \
                 do ok. **120 kN** – tyle, ile ciężar 12 ton. Wisi pod skrzydłem na **pylonie**: tak łatwiej go \
                 obsługiwać, a jego ciężar odciąża skrzydło w locie.\n\n\
                 Z zewnątrz widać tylko **gondolę** – opływową osłonę. Kliknij podpis, żeby dowiedzieć się, \
                 co jest czym; kolejne zakładki zaglądają do środka.",
            )
            .focus(Part::Engine)
            .plane(|p| p.run = 1.0),
            Tab::new(
                "Skąd bierze się ciąg",
                view([-9.5, 1.6, 13.5], ENG_TARGET),
                "Silnik odrzutowy robi z powietrzem cztery rzeczy: **zasysa** je, **spręża**, **podgrzewa** \
                 spalając w nim paliwo i **wyrzuca** do tyłu dużo szybciej, niż wleciało. Skoro silnik pcha \
                 powietrze do tyłu, powietrze pcha silnik – a z nim samolot – do przodu.\n\n\
                 W CFM56 większość ciągu, ok. **80%**, daje sam **wentylator** – wielkie śmigło w osłonie. \
                 Gorący **rdzeń** w środku jest po to, żeby ten wentylator kręcić. Przesuń dźwignię ciągu \
                 i patrz, jak przyspieszają wirniki i jaśnieje płomień w komorze spalania.",
            )
            .focus(Part::Engine)
            .cutaway()
            .plane(|p| {
                p.run = 1.0;
                p.thrust = 0.4;
            })
            .ctl(thrust_slider()),
            Tab::new(
                "Wentylator i obejście",
                view([-12.5, -1.2, 9.5], [-5.6, -2.0, 5.8]),
                "**Wentylator** ma **36 łopat** z tytanu. W połowie długości każda ma półkę – łopaty opierają \
                 się o siebie nawzajem i nie drgają. Ich końce przy pełnym ciągu pędzą szybciej niż dźwięk.\n\n\
                 Za wentylatorem strumień się rozdziela: ok. **6 części** powietrza leci zimnym **kanałem \
                 obejścia** dookoła rdzenia, a tylko **1 część** wpada do rdzenia. To tzw. stosunek obejścia \
                 6:1. Duża masa powietrza wyrzucana niezbyt szybko daje ciąg taniej i ciszej niż mały, \
                 bardzo szybki strumień – dlatego nowoczesne silniki mają coraz większe wentylatory.",
            )
            .focus(Part::Engine)
            .cutaway()
            .plane(|p| {
                p.run = 1.0;
                p.thrust = 0.2;
            }),
            Tab::new(
                "Sprężarka, komora spalania, turbina",
                view([-6.0, 0.6, 10.5], [-4.2, -2.0, 5.8]),
                "W **rdzeniu** powietrze najpierw przechodzi przez **sprężarkę**: 4 stopnie sprężarki niskiego \
                 ciśnienia i 9 stopni wysokiego. Każdy stopień to wieniec obracających się łopatek i wieniec \
                 nieruchomych **kierownic**. Na wyjściu powietrze ma ciśnienie ok. **30 razy** większe niż na \
                 wlocie i ponad 500 °C – samo od ściskania.\n\n\
                 W pierścieniowej **komorze spalania** 20 wtryskiwaczy rozpyla paliwo (naftę lotniczą). Gaz \
                 ma tu ponad **1300 °C** – więcej, niż wytrzymałby metal łopatek, dlatego są chłodzone \
                 powietrzem płynącym w ich wnętrzu.\n\n\
                 Gorący gaz rozpręża się w **turbinie**: 1 stopień wysokiego ciśnienia i 4 niskiego. Turbina \
                 to wiatrak, który zabiera gazowi energię i kręci sprężarkę i wentylator.",
            )
            .focus(Part::Engine)
            .cutaway()
            .plane(|p| {
                p.run = 1.0;
                p.thrust = 0.5;
            }),
            Tab::new(
                "Dwa wały",
                view([-7.0, 1.0, 11.5], [-4.3, -2.0, 5.8]),
                "Wirniki silnika siedzą na dwóch wałach, jeden w drugim, i kręcą się niezależnie:\n\n\
                 **Wał N1** (niebieski, cienki, przez cały silnik) łączy **wentylator** i sprężarkę niskiego \
                 ciśnienia z **turbiną niskiego ciśnienia** na końcu. Maksymalnie ok. **5000 obrotów \
                 na minutę**.\n\n\
                 **Wał N2** (miedziany, gruby i krótki) łączy **sprężarkę wysokiego ciśnienia** z **turbiną \
                 wysokiego ciśnienia**. Jest mniejszy i lżejszy, więc kręci się prawie 3 razy szybciej – \
                 do ok. **14 500 obrotów na minutę**.\n\n\
                 Piloci widzą obroty obu wałów w procentach (N1 i N2) na ekranie silników. Przesuń dźwignię \
                 ciągu: oba wały przyspieszają, ale każdy po swojemu.",
            )
            .focus(Part::Engine)
            .cutaway()
            .plane(|p| {
                p.run = 1.0;
                p.thrust = 0.3;
            })
            .ctl(thrust_slider()),
            Tab::new(
                "Rozruch",
                view([-9.5, 1.6, 13.5], ENG_TARGET),
                "Silnik nie ruszy sam – sprężarka musi się najpierw kręcić, żeby było czym oddychać. \
                 Robi to **rozrusznik pneumatyczny**: mała turbina napędzana sprężonym powietrzem z **APU** \
                 (pomocniczego silniczka w ogonie) albo z drugiego, pracującego silnika.\n\n\
                 Pilot wybiera tylko tryb rozruchu i otwiera zawór paliwa. Resztę robi komputer silnika \
                 **FADEC**: pilnuje obrotów, w odpowiedniej chwili podaje paliwo, włącza iskrowniki \
                 i odłącza rozrusznik. Cały rozruch trwa ok. minuty – tutaj jest przyspieszony.",
            )
            .focus(Part::Engine)
            .cutaway()
            .ctl(Ctl::Play { label: "Rozruch", anim: Anim::EngineStart }),
            Tab::new(
                "Odwracacz ciągu",
                view([-1.5, -3.0, 10.5], [-4.0, -2.0, 5.8]),
                "Po przyziemieniu samolot trzeba szybko wyhamować. Pomagają w tym **odwracacze ciągu**. \
                 W CFM56-5B na A320 to **cztery obrotowe drzwi** w tylnej części gondoli.\n\n\
                 Gdy pilot przestawi dźwignie ciągu w pozycję **REV**, drzwi obracają się: tył każdych \
                 wchodzi w kanał obejścia i zamyka go, a przód wychyla się na zewnątrz. Zimny strumień \
                 z wentylatora odbija się od drzwi i leci ukośnie do przodu – silnik zaczyna hamować.\n\n\
                 Odwracacze skracają hamowanie i oszczędzają hamulce kół, zwłaszcza na mokrym pasie. \
                 Przy niskiej prędkości wracają na bieg jałowy, żeby strumień nie zasysał z pasa kamieni.",
            )
            .focus(Part::Engine)
            .plane(|p| p.run = 1.0)
            .ctl(Ctl::Play { label: "Lądowanie z odwracaczem", anim: Anim::Reverse }),
        ],
    }
}

fn engine_elements() -> Vec<Element> {
    let el = |name, desc, at: [f32; 3]| Element { name, desc, at: Vec3::from_array(at) };
    vec![
        el("Wlot powietrza", "Przednia część gondoli. Gładka, zaokrąglona krawędź prowadzi powietrze do wentylatora bez zawirowań. W środku jest wyłożona materiałem tłumiącym hałas. Krawędź jest podgrzewana gorącym powietrzem z silnika, żeby nie osiadał na niej lód.", [-6.5, -0.9, 6.2]),
        el("Wentylator", "36 łopat o średnicy 1,73 m na wale N1. Daje ok. 80% ciągu. Przed nim kręci się kołpak (spinner), który zrzuca lód i kieruje powietrze do łopat.", [-5.65, -2.0, 5.77]),
        el("Gondola", "Opływowa osłona silnika. Dolne osłony wentylatora otwierają się na boki jak skrzydła drzwi, żeby mechanik miał dostęp do osprzętu: pomp, prądnicy i skrzynki napędów.", [-5.2, -0.85, 6.9]),
        el("Odwracacz ciągu", "Cztery obrotowe drzwi w tylnej części gondoli. Po przyziemieniu zamykają kanał obejścia i kierują zimny strumień do przodu, pomagając hamować.", [-4.3, -1.15, 6.7]),
        el("Dysza obejścia", "Wylot zimnego strumienia z wentylatora – to on daje większość ciągu.", [-3.5, -2.0, 6.75]),
        el("Dysza rdzenia i stożek", "Wylot gorących spalin z rdzenia. Stożek w środku wygładza strumień na końcu silnika.", [-2.6, -2.0, 6.05]),
        el("Pylon", "Wysięgnik, na którym silnik wisi pod skrzydłem. Prowadzi przewody paliwa, powietrza, prądu i sterowania. Jest tak zbudowany, żeby w razie wielkiego przeciążenia silnik oderwał się bez rozrywania zbiornika paliwa w skrzydle.", [-4.2, -0.65, 5.8]),
    ]
}

/* ------------------------------------------------------------------ podwozie */

fn play(label: &'static str, anim: Anim) -> Ctl {
    Ctl::Play { label, anim }
}

fn el(name: &'static str, desc: &'static str, at: [f32; 3]) -> Element {
    Element { name, desc, at: Vec3::from_array(at) }
}

fn gear() -> Module {
    Module {
        id: "podwozie",
        title: "Podwozie",
        summary: "Goleń z amortyzatorem, koła i hamulce, chowanie w locie i skręcanie kół przednich",
        icon: icon::CIRCLES_THREE,
        part: Some(Part::Gear),
        elements: vec![
            el("Podwozie przednie", "Dwa mniejsze koła pod kokpitem. Można je skręcać – tak samolot kołuje po lotnisku. W locie goleń chowa się do przodu, do wnęki w nosie.", [-12.8, -2.4, 0.9]),
            el("Podwozie główne", "Dwie golenie pod skrzydłami, każda z dwoma dużymi kołami. Niosą prawie cały ciężar samolotu – nawet 78 ton.", [-0.2, -1.9, 4.5]),
            el("Amortyzator", "Chromowany tłok w goleni, wypełniony olejem i azotem. Przy przyziemieniu ugina się i łagodzi uderzenie o pas.", [-0.15, -2.7, 4.1]),
            el("Hamulce", "Tarcze z włókna węglowego wewnątrz kół głównych. Po mocnym hamowaniu nagrzewają się do kilkuset stopni.", [-0.2, -3.2, 3.2]),
            el("Wnęka podwozia", "Miejsce na schowane koła w owiewce pod kadłubem. W A320 koła główne nie mają drzwi – w locie widać je od spodu.", [-0.5, -2.35, 1.3]),
            el("Drzwi wnęki przedniej", "Otwierają się tylko na czas chowania i wypuszczania golenia, potem zamykają – kadłub jest gładszy.", [-13.8, -2.15, 0.6]),
        ],
        tabs: vec![
            Tab::new(
                "Podwozie z bliska",
                view([-22.0, -2.5, 16.0], [-6.0, -2.8, 2.0]),
                "Na ziemi A320 stoi na **trzech goleniach**: przedniej pod kokpitem i dwóch głównych pod \
                 skrzydłami, 7,6 m od siebie. Koła przednie i główne dzieli 12,6 m.\n\n\
                 Każda goleń to wielki **amortyzator**: rura z tłokiem, w środku olej i sprężony azot. Azot \
                 działa jak sprężyna, a olej przeciskany przez wąskie otwory hamuje odbicie – jak \
                 w zawieszeniu samochodu, tylko dużo mocniej.",
            )
            .focus(Part::Gear),
            Tab::new(
                "Chowanie podwozia",
                view([-12.0, -8.5, 17.0], [-4.0, -2.4, 1.0]),
                "Zaraz po starcie pilot przestawia dźwignię podwozia na **UP**. Schowane koła nie stawiają \
                 oporu powietrza – samolot leci szybciej i spala mniej paliwa.\n\n\
                 Goleń przednia obraca się **do przodu**, do wnęki w nosie, a jej drzwi zamykają się za nią. \
                 Golenie główne składają się **do środka**, do wnęki w owiewce pod kadłubem. Wszystko \
                 porusza hydraulika – płyn pod ciśnieniem ok. 200 atmosfer. Gdyby zawiodła, podwozie \
                 wypadnie samo pod własnym ciężarem.",
            )
            .focus(Part::Gear)
            .plane(|p| {
                p.air = 1.0;
                p.run = 1.0;
            })
            .ctl(play("Chowanie i wypuszczanie", Anim::GearCycle)),
            Tab::new(
                "Koła i hamulce",
                view([5.5, -2.7, 10.0], [-0.2, -2.6, 3.6]),
                "Koła główne mają opony o średnicy prawie **1,2 m**, napompowane azotem do ok. **14 atmosfer** \
                 – pięć razy mocniej niż opony samochodu. Azot nie pali się i nie zawiera wilgoci.\n\n\
                 W środku każdego koła głównego jest pakiet **tarcz hamulcowych z węgla**. Komputer pilnuje, \
                 żeby koło się nie zablokowało (jak ABS w aucie), a po wylądowaniu może hamować sam, \
                 z siłą wybraną przez pilota (autobrake).",
            )
            .focus(Part::Gear),
            Tab::new(
                "Skręcanie kół",
                view([-20.0, -1.5, 6.5], [-12.8, -3.2, 0.0]),
                "Skręcają się tylko **koła przednie**. Pilot kręci nimi małym kółkiem przy fotelu – tillerem – \
                 aż o 75° w każdą stronę, więc A320 zawraca na zwykłej drodze kołowania. Przy dużej \
                 prędkości na pasie wystarczają pedały orczyka (do 6°).\n\n\
                 Koła główne się nie skręcają: samolot obraca się wokół nich jak wózek sklepowy.",
            )
            .focus(Part::Gear)
            .ctl(play("Skręt kół", Anim::Steering)),
        ],
    }
}

/* ------------------------------------------------------------------ drzwi */

fn doors() -> Module {
    Module {
        id: "drzwi",
        title: "Drzwi i wyjścia",
        summary: "Drzwi pasażerskie, wyjścia nad skrzydłem, luki ładowni i ewakuacja",
        icon: icon::DOOR_OPEN,
        part: Some(Part::Doors),
        elements: vec![
            el("Drzwi przednie", "Lewe przednie drzwi – tędy wchodzą pasażerowie. Po prawej stronie są takie same drzwi dla obsługi (catering).", [-12.85, 1.3, 2.0]),
            el("Drzwi tylne", "Drugie drzwi pasażerskie, przy tylnej kuchni. Też po obu stronach.", [11.75, 1.3, 1.9]),
            el("Wyjścia nad skrzydłem", "Dwie pary małych wyjść awaryjnych. Klapę wyjmuje się do środka albo odchyla na zewnątrz, a pasażerowie wychodzą na skrzydło.", [-3.5, 1.1, 2.0]),
            el("Okna", "43 okna po każdej stronie, co 53,5 cm. Mają trzy szyby z akrylu; w środkowej jest mały otworek wyrównujący ciśnienie.", [2.0, 0.85, 1.98]),
            el("Okna kokpitu", "Szyba przednia i dwa okna boczne z każdej strony. Pierwsze okno boczne można odsunąć – to też wyjście awaryjne pilotów.", [-15.9, 1.0, 0.9]),
        ],
        tabs: vec![
            Tab::new(
                "Drzwi i okna",
                view([-26.0, 1.5, 14.0], [-8.0, -0.5, 0.0]),
                "A320 ma **cztery drzwi pasażerskie** – dwie pary, z przodu i z tyłu, po obu stronach – oraz \
                 **cztery wyjścia awaryjne** nad skrzydłem. Wszystkie wyjścia tak rozmieszczono, żeby 180 \
                 osób opuściło samolot w **90 sekund**, nawet gdy połowa wyjść jest zablokowana.\n\n\
                 Na prawej burcie, nisko, są **luki ładowni** na bagaż.",
            )
            .focus(Part::Doors),
            Tab::new(
                "Jak otwierają się drzwi",
                view([-19.5, 0.8, 7.5], [-12.85, 0.2, 1.9]),
                "W locie powietrze w kabinie ma większe ciśnienie niż na zewnątrz i z siłą kilku ton dociska \
                 drzwi do framugi – w locie nie da się ich otworzyć.\n\n\
                 Żeby otworzyć drzwi na ziemi, trzeba je najpierw **unieść i wysunąć** na zewnątrz z otworu. \
                 Potem obracają się na ramieniu **do przodu** i stają równolegle do kadłuba. W dolnej części \
                 drzwi jest złożona **zjeżdżalnia** – gdy drzwi są uzbrojone, otwarcie ich sama napompuje \
                 ją w kilka sekund.",
            )
            .focus(Part::Doors)
            .ctl(play("Otwieranie drzwi", Anim::DoorOpen)),
            Tab::new(
                "Wyjścia nad skrzydłem",
                view([-6.0, 2.4, 9.5], [-3.5, 0.3, 1.9]),
                "Nad skrzydłem są **dwie pary** mniejszych wyjść awaryjnych (typu III). Otwiera je pasażer \
                 siedzący obok – dlatego przed startem załoga pyta, czy zgadza się pomóc.\n\n\
                 Pasażerowie wychodzą na **skrzydło**, a z jego tylnej krawędzi zsuwają się na ziemię po \
                 krótkiej zjeżdżalni wysuwanej z owiewki pod kadłubem.",
            )
            .focus(Part::Doors),
            Tab::new(
                "Luki ładowni",
                view([-17.0, -1.6, -11.0], [-5.0, -1.3, -1.8]),
                "Pod podłogą kabiny są dwie **ładownie** na bagaż i towar: przednia i tylna, a za tylną mała \
                 ładownia na bagaż luzem. Ich luki są na **prawej** burcie, nisko – na wysokości wózków.\n\n\
                 Luk unosi się na zawiasie górnej krawędzi. Bagaż ładuje się luzem albo w kontenerach – \
                 A320 jako jeden z nielicznych samolotów tej wielkości może je zabierać.",
            )
            .focus(Part::Doors)
            .ctl(play("Otwieranie luków", Anim::CargoOpen)),
        ],
    }
}

/* ------------------------------------------------------------------ światła */

fn lights() -> Module {
    Module {
        id: "swiatla",
        title: "Światła",
        summary: "Pozycyjne, beacon, stroboskopy, lądowania i kołowania – co świeci i kiedy",
        icon: icon::LIGHTBULB,
        part: Some(Part::Lights),
        elements: vec![
            el("Pozycyjne", "Czerwone na lewym końcu skrzydła, zielone na prawym, białe z tyłu. Po ich kolorach widać z daleka, w którą stronę leci samolot.", [2.8, 0.6, 17.1]),
            el("Beacon", "Czerwone, migające światło na grzbiecie i pod brzuchem. Świeci, gdy pracują silniki – ostrzega obsługę naziemną.", [-3.0, 2.5, 0.0]),
            el("Stroboskopy", "Białe, bardzo jasne błyski na końcach skrzydeł i ogonie. Włączane przy wejściu na pas.", [4.3, 0.2, 17.1]),
            el("Światła lądowania", "Dwa silne reflektory pod skrzydłami, przy kadłubie. Wysuwają się w dół i oświetlają pas.", [-4.4, -1.3, 3.3]),
            el("Światła na goleni", "Na przedniej goleni: światło kołowania (do przodu) i dwa światła zjazdu z pasa (na boki).", [-12.9, -2.2, 0.4]),
            el("Logo", "Lampy w stateczniku poziomym oświetlają znak linii na usterzeniu pionowym.", [17.5, 1.3, 2.4]),
        ],
        tabs: vec![
            Tab::new(
                "Światła nocą",
                view([-38.0, 10.0, 34.0], [0.0, -1.0, 0.0]),
                "Światła samolotu są po to, żeby **widzieć** (pas, drogę kołowania, skrzydło) i żeby **być \
                 widzianym** przez inne samoloty i ludzi na lotnisku. Każde ma swoją rolę i swój moment \
                 włączenia.",
            )
            .focus(Part::Lights)
            .night()
            .plane(|p| {
                p.run = 1.0;
                p.beacon = true;
                p.strobe = true;
                p.logo = true;
                p.landing = true;
                p.taxi = true;
            }),
            Tab::new(
                "Od postoju do startu",
                view([-34.0, 6.0, 28.0], [-2.0, -1.5, 2.0]),
                "Załoga włącza światła po kolei, a każde mówi coś innym. **Pozycyjne** – tu stoi samolot. \
                 **Beacon** – zaraz ruszą silniki, nie podchodź. **Kołowanie i zjazd z pasa** – samolot jedzie. \
                 **Stroboskopy i lądowania** – wchodzi na pas i startuje.",
            )
            .focus(Part::Lights)
            .night()
            .ctl(play("Światła po kolei", Anim::LightsSequence)),
            Tab::new(
                "Światła lądowania i kołowania",
                view([-26.0, -2.6, 9.0], [-8.0, -2.4, 2.0]),
                "**Światła lądowania** to dwa reflektory pod skrzydłami. Przy prędkości ok. 250 km/h muszą \
                 oświetlić pas kilkaset metrów przed samolotem, więc mają wąską, bardzo jasną wiązkę. Gdy \
                 nie są potrzebne, chowają się w skrzydło.\n\n\
                 **Światło kołowania** na goleni przedniej świeci szerzej i bliżej, a dwa **światła zjazdu \
                 z pasa** – na boki, żeby w nocy trafić w zakręt drogi kołowania.",
            )
            .focus(Part::Lights)
            .night()
            .plane(|p| {
                p.run = 1.0;
                p.landing = true;
                p.taxi = true;
                p.turnoff = true;
            }),
        ],
    }
}

/* ------------------------------------------------------------------ APU */

fn apu() -> Module {
    Module {
        id: "apu",
        title: "APU",
        summary: "Mały silnik w ogonie: prąd i sprężone powietrze na ziemi",
        icon: icon::LIGHTNING,
        part: Some(Part::Apu),
        elements: vec![
            el("APU", "Mała turbina gazowa w stożku ogonowym, za tylną przegrodą ciśnieniową.", [17.2, 1.4, 0.0]),
            el("Wlot powietrza", "Otwór z klapą na prawej burcie stożka. Klapa otwiera się przy rozruchu APU.", [15.9, 0.15, -0.95]),
            el("Wylot spalin", "Otwór na samym końcu stożka ogonowego.", [19.4, 1.1, 0.0]),
        ],
        tabs: vec![
            Tab::new(
                "Silnik w ogonie",
                view([26.0, 3.0, 11.0], [16.0, 0.6, 0.0]),
                "**APU** (Auxiliary Power Unit) to mały silnik turbinowy w stożku ogonowym. Nie pcha \
                 samolotu – daje **prąd** i **sprężone powietrze**, gdy duże silniki stoją.\n\n\
                 Dzięki niemu na postoju działa klimatyzacja i oświetlenie, a sprężone powietrze z APU \
                 kręci rozruszniki silników przed odlotem. W razie awarii może też zasilać samolot w locie.",
            )
            .focus(Part::Apu),
            Tab::new(
                "APU od środka",
                view([17.5, 1.8, 6.0], [17.0, 0.8, 0.0]),
                "W przekroju widać, jak mało miejsca zajmuje APU: to turbina wielkości dużej walizki, \
                 o mocy ok. **450 kW**, ważąca ok. 160 kg. Z przodu ma przekładnię z **prądnicą**, \
                 za nią sprężarkę, która daje powietrze do samolotu, a z tyłu turbinę.\n\n\
                 Spaliny wylatują przez otwór na końcu stożka, a cała komora APU jest oddzielona od kabiny \
                 ognioodporną przegrodą i ma własną instalację gaśniczą.",
            )
            .focus(Part::Apu)
            .half_left(),
            Tab::new(
                "Rozruch APU",
                view([12.5, -0.6, -6.5], [16.2, 0.3, -0.6]),
                "APU uruchamia się z akumulatorów samolotu – to pierwsze, co robi załoga po wejściu na pokład, \
                 jeśli na lotnisku nie ma zasilania naziemnego. Najpierw otwiera się **klapa wlotu \
                 powietrza**, potem elektryczny rozrusznik kręci turbinę, a po ok. minucie APU pracuje \
                 samo.",
            )
            .focus(Part::Apu)
            .ctl(play("Rozruch APU", Anim::ApuStart)),
        ],
    }
}

/* ------------------------------------------------------------------ kabina i ładownie */

fn cabin() -> Module {
    Module {
        id: "kabina",
        title: "Kabina i ładownie",
        summary: "180 foteli, schowki, kuchnie i toalety, a pod podłogą ładownie z kontenerami",
        icon: icon::SEAT,
        part: Some(Part::Cabin),
        elements: vec![
            el("Fotele", "30 rzędów po 6 foteli (3 + 3), razem 180 miejsc. Rzędy co ok. 74 cm, trochę szerzej przy wyjściach nad skrzydłem.", [-3.0, 0.3, -1.0]),
            el("Schowki nad głową", "Półki na bagaż podręczny z klapami otwieranymi w górę. Pod nimi lampki do czytania, nawiew i przycisk wezwania załogi.", [-1.2, 1.5, -1.2]),
            el("Okna", "Od środka okno ma plastikową ramkę z roletą – sama szyba jest kilkanaście centymetrów dalej, w poszyciu.", [3.0, 0.65, -1.75]),
            el("Kuchnia przednia", "Wózki z jedzeniem i napojami, piekarniki, ekspres do kawy. Wszystko zablokowane na czas startu i lądowania.", [-13.8, 0.4, -1.1]),
            el("Toalety", "Jedna z przodu, dwie z tyłu. Spłukiwanie zasysa podciśnienie – stąd głośny dźwięk.", [10.7, 0.5, -0.9]),
            el("Kuchnia tylna", "Największa kuchnia, na samym końcu kabiny, za tylnymi drzwiami.", [12.75, 0.6, -0.6]),
            el("Podłoga kabiny", "Panele na poprzecznych belkach. Pod nimi biegną kable, przewody klimatyzacji i ładownie.", [-7.0, -0.43, -0.3]),
            el("Ładownia przednia", "Mieści 3 kontenery LD3-45. Ładowana przez luk na prawej burcie.", [-9.1, -1.2, -1.0]),
            el("Ładownia tylna", "4 kontenery i za nimi mała ładownia na bagaż luzem.", [4.9, -1.15, -1.0]),
        ],
        tabs: vec![
            Tab::new(
                "Kabina w przekroju",
                view([-3.0, 2.0, 24.0], [-3.0, -0.6, 0.0]),
                "Kadłub A320 to rura o średnicy ok. **4 m**, podzielona podłogą na dwa piętra. Na górze jest \
                 **kabina pasażerska** – w podstawowym układzie 180 foteli. Na dole, pod podłogą, są \
                 **ładownie** na bagaż i towar.\n\n\
                 Cała kabina i ładownie są **hermetyczne**: w locie powietrze w środku ma ciśnienie jak na \
                 wysokości ok. 2400 m, choć samolot leci trzy razy wyżej.",
            )
            .focus(Part::Cabin)
            .half_left(),
            Tab::new(
                "Fotele i przejście",
                view([-12.0, 1.25, 0.0], [4.0, 0.55, 0.0]),
                "A320 ma **jedno przejście** między fotelami – to samolot wąskokadłubowy. Po każdej stronie są \
                 trzy fotele: przy oknie, środkowy i przy przejściu.\n\n\
                 Kabina A320 jest o kilka centymetrów szersza niż u głównego konkurenta – fotele mają po ok. \
                 **46 cm** szerokości. Odstęp rzędów linia lotnicza wybiera sama: od ok. 71 cm w tanich liniach \
                 do ponad 80 cm.",
            )
            .focus(Part::Cabin)
            .inside(),
            Tab::new(
                "Nad głową",
                view([-4.0, 1.3, 0.3], [-1.0, 1.05, -1.3]),
                "Nad fotelami wiszą **schowki** na bagaż podręczny. Klapa otwiera się w górę, a jej wypukły \
                 kształt zostawia więcej miejsca nad głową.\n\n\
                 Pod schowkami jest panel nad każdym rzędem (PSU): **lampki do czytania**, nawiew, przycisk \
                 wezwania załogi i schowane **maski tlenowe**, które wypadają same, gdy w kabinie spadnie \
                 ciśnienie.",
            )
            .focus(Part::Cabin)
            .inside(),
            Tab::new(
                "Kuchnie i toalety",
                view([-10.2, 1.1, 5.5], [-13.6, 0.3, -0.9]),
                "Przy przednich drzwiach są **kuchnia** (po prawej) i **toaleta** (po lewej), przy tylnych – \
                 dwie toalety i największa kuchnia.\n\n\
                 Kuchnia to szafki ze stali i aluminium: wózki z jedzeniem, piekarniki, czajniki. Wszystko ma \
                 zamki, bo przy turbulencjach nawet kubek staje się pociskiem.",
            )
            .focus(Part::Cabin)
            .half_left(),
            Tab::new(
                "Ładownie",
                view([-1.5, -0.2, 22.0], [-1.5, -1.3, 0.0]),
                "Pod podłogą kabiny są **ładownie**. A320 jako jeden z nielicznych samolotów tej wielkości \
                 przewozi bagaż w **kontenerach LD3-45** – zapakowane wcześniej kontenery wjeżdżają do \
                 ładowni na rolkach w podłodze, co skraca postój.\n\n\
                 Kontener ma ścięte górne narożniki – tak, żeby zmieścił się w okrągłym kadłubie.",
            )
            .focus(Part::Hold)
            .half_left()
            .ctl(play("Załadunek", Anim::Loading)),
        ],
    }
}

/* ------------------------------------------------------------------ kokpit */

fn cockpit() -> Module {
    Module {
        id: "kokpit",
        title: "Kokpit",
        summary: "Sześć ekranów, sidesticki, pedestał z dźwigniami i panel górny – miejsce pracy dwóch pilotów",
        icon: icon::STEERING_WHEEL,
        part: Some(Part::Cockpit),
        elements: vec![
            el("Panel główny", "Sześć jednakowych ekranów: przed każdym pilotem PFD i ND, pośrodku dwa ekrany ECAM o silnikach i systemach.", [-15.95, 0.38, 0.5]),
            el("Osłona z FCU", "Daszek nad ekranami chroni je przed słońcem. Na nim panel autopilota (FCU): pokrętła prędkości, kursu, wysokości i wznoszenia.", [-15.86, 0.47, 0.0]),
            el("Pedestał", "Konsola między fotelami: komputery nawigacyjne (MCDU), dźwignie, radia.", [-15.15, 0.14, 0.0]),
            el("Dźwignie ciągu", "Dwie dźwignie z zatrzaskami CL, FLX/MCT i TOGA. Do tyłu – odwracacz ciągu.", [-15.5, 0.32, -0.05]),
            el("Panel górny", "Przełączniki systemów: paliwo, prąd, hydraulika, klimatyzacja, światła. Zgaszony przycisk znaczy: wszystko w porządku.", [-15.4, 1.2, 0.0]),
            el("Sidestick", "Mały drążek z boku fotela zamiast wolantu. Ruch sidesticka trafia do komputerów sterowania lotem.", [-15.34, 0.36, 1.2]),
            el("Fotel kapitana", "Kapitan siedzi po lewej, pierwszy oficer po prawej. Fotele przesuwają się elektrycznie.", [-14.95, 0.55, 0.57]),
        ],
        tabs: vec![
            Tab::new(
                "Kokpit A320",
                view([-14.45, 1.0, 0.0], [-15.95, 0.2, 0.0]),
                "Kokpit A320 jest dla **dwóch pilotów**. Kapitan siedzi po lewej, pierwszy oficer po prawej, \
                 a wszystko, czego potrzebują, jest w zasięgu ręki: ekrany przed nimi, dźwignie między nimi, \
                 przełączniki nad głową.\n\n\
                 To był pierwszy samolot pasażerski z **sidestickami** i komputerami między pilotem a sterami \
                 (fly-by-wire). Ten sam układ kokpitu mają A318, A319, A321 – pilot przesiada się między nimi \
                 po krótkim szkoleniu.",
            )
            .focus(Part::Cockpit)
            .inside(),
            Tab::new(
                "Sześć ekranów",
                view([-14.75, 0.9, 0.0], [-15.94, 0.21, 0.0]),
                "Przed każdym pilotem są dwa ekrany: **PFD** (najważniejsze przyrządy lotu) i **ND** (mapa \
                 z trasą). Pośrodku dwa ekrany **ECAM**: górny (E/WD) pokazuje silniki, klapy i ostrzeżenia, \
                 dolny (SD) – wybrany system, tu podwozie i hamulce.\n\n\
                 Ekrany są jednakowe – gdy jeden się zepsuje, jego obraz przechodzi na sąsiedni.",
            )
            .focus(Part::Cockpit)
            .inside(),
            Tab::new(
                "PFD – przyrządy lotu",
                view([-15.42, 0.3, 0.8], [-15.93, 0.205, 0.8]),
                "Na środku **sztuczny horyzont**: niebieskie niebo, brązowa ziemia, żółty symbol samolotu. \
                 Gdy samolot się przechyla, horyzont obraca się na ekranie.\n\n\
                 Po lewej taśma **prędkości** (w węzłach), po prawej **wysokości** (w stopach) i prędkości \
                 pionowej, na dole **kurs**. U góry tryby pracy autopilota i automatu ciągu.",
            )
            .focus(Part::Cockpit)
            .inside()
            .plane(|p| {
                p.air = 1.0;
                p.run = 1.0;
                p.thrust = 0.55;
                p.gear_up = 1.0;
            })
            .ctl(play("Ruchy sidesticka", Anim::Sidestick)),
            Tab::new(
                "Sidestick i pedały",
                view([-14.85, 0.68, 0.72], [-15.36, 0.2, 1.16]),
                "Pilot steruje **sidestickiem** – małym drążkiem z boku fotela. W lewo i w prawo przechyla \
                 samolot, do siebie i od siebie podnosi i opuszcza nos. Pedały pod nogami poruszają sterem \
                 kierunku.\n\n\
                 Sidestick nie jest połączony linkami ze sterami: jego ruch odczytują **komputery** i same \
                 wychylają powierzchnie sterowe, pilnując, żeby samolot nie wyszedł poza bezpieczne granice. \
                 Sidesticki kapitana i pierwszego oficera nie ruszają się razem.",
            )
            .focus(Part::Cockpit)
            .inside()
            .plane(|p| {
                p.air = 1.0;
                p.run = 1.0;
                p.thrust = 0.55;
                p.gear_up = 1.0;
            })
            .ctl(play("Ruchy sidesticka", Anim::Sidestick)),
            Tab::new(
                "Pedestał i dźwignie ciągu",
                view([-15.08, 0.72, 0.22], [-15.55, 0.18, 0.0]),
                "Między fotelami jest **pedestał**. Z przodu dwa komputery **MCDU** – przez nie pilot wpisuje \
                 trasę. Pośrodku **dźwignie ciągu** z zatrzaskami: IDLE, CL (wznoszenie), FLX/MCT i TOGA (pełny \
                 ciąg do startu). Po bokach kółka trymera, z lewej dźwignia hamulców aerodynamicznych, \
                 z prawej – klap.\n\n\
                 W A320 dźwignie nie ruszają się same, gdy ciągiem steruje autopilot: stoją w zatrzasku CL, \
                 a komputer zmienia ciąg w granicach ustawionych dźwignią.",
            )
            .focus(Part::Cockpit)
            .inside()
            .ctl(play("Dźwignie ciągu", Anim::ThrustLevers)),
            Tab::new(
                "Panel górny",
                view([-14.8, 0.55, 0.0], [-15.42, 1.15, 0.0]),
                "Nad głowami pilotów jest **panel górny** z przełącznikami systemów: paliwo, prąd, hydraulika, \
                 klimatyzacja, przeciwoblodzenie, światła zewnętrzne, APU.\n\n\
                 Airbus przyjął zasadę **ciemnego kokpitu**: gdy wszystko działa, przyciski są zgaszone. \
                 Świeci tylko to, co wymaga uwagi – na niebiesko stan chwilowy, na bursztynowo usterka.",
            )
            .focus(Part::Cockpit)
            .inside(),
        ],
    }
}
