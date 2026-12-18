//! Samolot pasażerski na przykładzie Airbusa A320ceo: spacer dookoła i moduły podzespołów.
//! Etap 3 przejścia z A350: płatowiec i silnik CFM56-5B z modułem; kolejne moduły dochodzą z podzespołami.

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
        modules: vec![engine()],
        labels: vec![(Part::Engine, Vec3::new(-5.6, -0.4, 7.2))],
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
         znak rozpoznawczy wersji ceo), usterzenie, podwozie i silniki **CFM56-5B** – te mają już cały środek \
         (kliknij silnik). Podwozie w szczegółach, drzwi, światła i kabina dojdą w kolejnych etapach.",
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
