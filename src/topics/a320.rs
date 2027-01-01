//! Samolot pasażerski na przykładzie Airbusa A320ceo: widok całości, podzespoły z podpisami części
//! i scenariusze. Podział scenariuszy na rozdziały ustala `a320_scen.rs`.

use crate::tl::TlMode;
use crate::ap::ApMode;
use crate::dr::DoorMode;
use crate::fu::FusMode;
use crate::wx::WxMode;
use crate::rc::RecMode;
use crate::el::ElMode;
use crate::ck::CkMode;
use crate::lesson::{view, Anim, Ctl, Element, Field, Module, Tab, Topic, View, EP};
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
        modules: vec![cockpit(), wing(), tail(), systems(), electrics(), engine(), gear(), doors(), lights(), apu(), cabin(), fuselage(), radar(), recorders(), flight(), variants()],
        scenarios: Vec::new(),
        labels: vec![
            (Part::Engine, Vec3::new(-5.6, -0.4, 7.2)),
            (Part::Gear, Vec3::new(-0.2, -3.0, 4.6)),
            (Part::Doors, Vec3::new(-12.85, 0.6, 2.1)),
            (Part::Lights, Vec3::new(2.8, 0.4, 17.1)),
            (Part::Apu, Vec3::new(18.0, 1.4, 0.0)),
            (Part::Cabin, Vec3::new(-6.0, 2.3, 0.0)),
            (Part::Cockpit, Vec3::new(-16.0, 1.2, 0.9)),
            (Part::Wing, Vec3::new(1.2, -0.2, 11.0)),
            (Part::Tail, Vec3::new(15.2, 5.2, 0.0)),
            (Part::Fuselage, Vec3::new(4.0, 2.3, 0.0)),
            (Part::Radar, Vec3::new(-18.4, -0.3, 0.0)),
            (Part::Recorders, Vec3::new(14.4, 0.4, 0.0)),
        ],
    }
    .arrange(super::a320_scen::SHELVES)
}

fn tour() -> Vec<Tab> {
    vec![Tab::new(
        "Airbus A320",
        view([-34.0, 12.0, 40.0], [0.8, -0.5, 0.0]),
        "**Airbus A320** to dwusilnikowy samolot pasażerski z jednym przejściem między fotelami. Zabiera zwykle \
         od 150 do 180 pasażerów i lata na trasach do około 6000 km. To pierwszy samolot pasażerski, w którym \
         pilot nie porusza sterami przez linki, tylko przez komputery (tzw. fly-by-wire), a zamiast wolantu \
         ma z boku mały drążek – **sidestick**.\n\n\
         Oglądamy **A320ceo z silnikami CFM56-5B**: 37,6 m długości, 34,1 m rozpiętości i małe płetwy na końcach \
         skrzydeł (tzw. wingtip fence). Kliknij podpis części, żeby zobaczyć ją z bliska, albo wybierz \
         rozdział: punkt na samolocie lub pozycję z listy poniżej.",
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
                 co jest czym. Do środka zagląda rozdział „Jak działa silnik”.",
            )
            .focus(Part::Engine)
            .plane(|p| p.run = 1.0),
            Tab::new(
                "Pod osłonami silnika",
                view([-8.6, -3.4, 9.5], [-5.2, -1.9, 5.9]),
                "Środkową część gondoli tworzą dwie duże **osłony wentylatora**. Wiszą na zawiasach przy pylonie, \
                 a na dole spinają je zatrzaski. Mechanik odpina zatrzaski, podnosi osłony i podpiera je prętami.\n\n\
                 Pod spodem jest **obudowa wentylatora**, a na niej osprzęt. Z lewej strony silnika wisi wysoki \
                 **zbiornik oleju**, z prawej **komputer silnika**, który pilnuje obrotów i dawki paliwa. Na samym \
                 dole jest **skrzynka napędów**: koła zębate, które od wirującego silnika napędzają prądnicę, \
                 pompy oleju, paliwa i hydrauliki. Do niej przykręcony jest też rozrusznik. Obok jest **wymiennik \
                 ciepła**: gorący olej oddaje w nim ciepło zimnemu paliwu.\n\n\
                 Dookoła biegną cienkie **czujniki pożaru**. Gdy pod osłoną zrobi się za gorąco, w kokpicie włącza \
                 się alarm.\n\n\
                 Niedopięte zatrzaski to poważna sprawa: pęd powietrza potrafi wtedy zerwać osłonę podczas startu. \
                 Dlatego przed lotem ktoś schyla się i sprawdza je na dole gondoli.",
            )
            .focus(Part::Engine)
            .plane(|p| p.cowl = 1.0)
            .ctl(Ctl::Toggle { field: Field::Cowls, label: "Otwarte osłony" }),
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
                "**Wentylator** ma **36 łopat** z tytanu. W ok. dwóch trzecich wysokości każda ma półkę – łopaty opierają \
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
                "Osprzęt rdzenia",
                view([-5.6, -0.6, 9.4], [-3.95, -1.95, 5.85]),
                "Tak wygląda **rdzeń** po zdjęciu gondoli i jego osłony. Każda rurka i każdy pierścień ma tu swoje \
                 zadanie.\n\n\
                 **Sprężarka** pracuje dobrze tylko przy pasującym strumieniu powietrza. Dlatego z przodu są \
                 **zawory upustowe**, które wypuszczają nadmiar, a dalej pierścienie obracające pierwsze rzędy \
                 kierownic. Poruszają nimi siłowniki, a steruje komputer silnika.\n\n\
                 Pierścień dookoła **komory spalania** rozprowadza paliwo do 20 wtryskiwaczy. Podczas rozruchu \
                 zapala je iskra z dwóch **świec**.\n\n\
                 Kadłub **turbiny** oplatają rurki z chłodnym powietrzem. Schłodzony metal się kurczy i szczelina \
                 nad łopatkami maleje, więc mniej gazu ucieka bokiem. **Sondy** mierzą temperaturę spalin: to \
                 wskazanie EGT, które widzą piloci.\n\n\
                 Dwa skośne pręty u góry to **cięgna ciągu**. To one przenoszą siłę silnika na pylon i ciągną samolot.",
            )
            .focus(Part::Engine)
            .cutaway()
            .plane(|p| {
                p.run = 1.0;
                p.dress = 1.0;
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
                 Wały trzyma **pięć łożysk**, stale smarowanych olejem. Cztery chowają się za \
                 tarczami wirników, trzecie widać między sprężarkami. Tuż za nim para kół zębatych \
                 odbiera trochę mocy z wału N2 i pionowym wałkiem przekazuje ją na dół, do skrzynki napędów.\n\n\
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
                view([-8.6, -0.7, 11.6], [-4.2, -1.9, 5.8]),
                "Po przyziemieniu samolot trzeba szybko wyhamować. Pomagają w tym **odwracacze ciągu**, \
                 zwane też rewersami. \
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
            Tab::new(
                "Drzwi odwracacza z bliska",
                view([-5.9, -0.9, 9.0], [-4.15, -1.75, 6.3]),
                "Każde z czworga drzwi obraca się na dwóch zawiasach, przykręconych do belek między nimi. \
                 Porusza nimi własny **siłownik hydrauliczny** – srebrny cylinder z tłoczyskiem, widoczny w oknie.\n\n\
                 Przesuń suwak. Najpierw puszcza **zamek** z przodu drzwi, potem tłoczysko wypycha ich przód na \
                 zewnątrz. Tył w tym czasie wchodzi do kanału i opiera się prawie o rdzeń. Powietrze z wentylatora \
                 nie ma już drogi do tyłu, więc wylatuje oknami.\n\n\
                 Czerwone obrzeża widać tylko przy otwartych drzwiach. Dzięki temu z daleka wiadomo, że odwracacz \
                 nie jest schowany. Gorące spaliny z rdzenia dalej lecą do tyłu – odwracany jest tylko zimny strumień.\n\n\
                 W locie drzwi trzymają zamki, a komputer pozwala je otworzyć dopiero, gdy koła są na ziemi.",
            )
            .focus(Part::Engine)
            .plane(|p| {
                p.run = 1.0;
                p.thrust = 0.2;
                p.reverser = 1.0;
            })
            .ctl(Ctl::Slider { field: Field::Reverser, label: "Otwarcie drzwi", min: 0.0, max: 1.0, unit: "%", scale: 100.0 }),
        ],
    }
}

fn engine_elements() -> Vec<Element> {
    let el = |name, desc, at: [f32; 3]| Element { name, desc, at: Vec3::from_array(at) };
    vec![
        el("Wlot powietrza", "Przednia część gondoli. Gładka, zaokrąglona krawędź prowadzi powietrze do wentylatora bez zawirowań. W środku jest wyłożona materiałem tłumiącym hałas. Krawędź jest podgrzewana gorącym powietrzem z silnika, żeby nie osiadał na niej lód.", [-6.42, -1.1, 6.2]),
        el("Wentylator", "36 łopat o średnicy 1,73 m na wale N1. Daje ok. 80% ciągu. Przed nim kręci się kołpak (spinner), który zrzuca lód i kieruje powietrze do łopat.", [-5.65, -2.0, 5.77]),
        el("Osłony wentylatora", "Dwie duże osłony na zawiasach przy pylonie, spięte na dole zatrzaskami. Mechanik otwiera je na boki, żeby dostać się do osprzętu: zbiornika oleju, komputera silnika, pomp i skrzynki napędów.", [-5.2, -1.2, 6.65]),
        el("Odwracacz ciągu", "Cztery obrotowe drzwi w tylnej części gondoli. Po przyziemieniu zamykają kanał obejścia i kierują zimny strumień do przodu, pomagając hamować.", [-4.2, -1.35, 6.6]),
        el("Dysza obejścia", "Wylot zimnego strumienia z wentylatora – to on daje większość ciągu.", [-3.27, -2.0, 6.65]),
        el("Dysza rdzenia", "Wylot gorących spalin z rdzenia. Metal ma tu brązowy nalot od żaru.", [-2.3, -2.0, 6.25]),
        el("Stożek i rura odpowietrzenia", "Stożek w środku dyszy wygładza strumień spalin. Cienka rura na jego końcu wypuszcza powietrze z wnętrza silnika.", [-1.6, -2.0, 5.77]),
        el("Pylon", "Wysięgnik, na którym silnik wisi pod skrzydłem. Prowadzi przewody paliwa, powietrza, prądu i sterowania. Jest tak zbudowany, żeby w razie wielkiego przeciążenia silnik oderwał się bez rozrywania zbiornika paliwa w skrzydle.", [-4.2, -0.65, 5.8]),
    ]
}

/* ------------------------------------------------------------------ podwozie */

/// Zakładka z przebiegiem drzwi etapami; ujęcie startowe – ujęcie pierwszego etapu.
fn door_lab(title: &'static str, m: DoorMode, text: &'static str) -> Tab {
    let (eye, target, inside) = crate::dr::view(m, 0);
    let mut t = Tab::new(title, View { eye, target, inside, wide: 0.0 }, text).focus(Part::Doors).tl(TlMode::Door(m));
    if !crate::dr::flight(m) {
        t = t.plane(|p| p.air = 0.0);
    }
    t
}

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
        summary: "Goleń z amortyzatorem, koła i hamulce z autobrake, chowanie w locie, skręcanie kół i zawracanie na pasie",
        icon: icon::CIRCLES_THREE,
        part: Some(Part::Gear),
        elements: vec![
            el("Podwozie przednie", "Dwa mniejsze koła pod kokpitem. Można je skręcać – tak samolot kołuje po lotnisku. W locie goleń chowa się do przodu, do wnęki w nosie.", [-12.8, -2.4, 0.9]),
            el("Zastrzał przedni", "Składana podpora, która trzyma goleń przednią w pionie. Mała rozpórka obok blokuje ją w pozycji wyprostowanej, żeby goleń nie złożyła się na ziemi.", [-13.35, -1.95, 0.35]),
            el("Siłowniki skrętu", "Dwa poziome cylindry po bokach goleni. Ciśnienie oleju przesuwa w nich zębatkę, która obraca koła przednie.", [-12.95, -2.55, 0.45]),
            el("Podwozie główne", "Dwie golenie pod skrzydłami, każda z dwoma dużymi kołami. Niosą prawie cały ciężar samolotu – nawet 78 ton.", [-0.2, -1.9, 4.5]),
            el("Amortyzator", "Chromowany tłok w goleni, wypełniony olejem i azotem. Przy przyziemieniu ugina się i łagodzi uderzenie o pas.", [-0.15, -2.7, 4.1]),
            el("Zastrzał boczny", "Składane ramię, które podpiera goleń od środka. Wyprostowane i zablokowane nie pozwala jej się złożyć pod ciężarem samolotu.", [-1.0, -1.75, 3.1]),
            el("Siłownik chowania", "Cylinder z olejem pod ciśnieniem, który podnosi goleń po starcie. Leży wysoko, we wnęce pod skrzydłem.", [-0.45, -1.05, 3.2]),
            el("Hamulce", "Tarcze z włókna węglowego wewnątrz kół głównych. Po mocnym hamowaniu nagrzewają się do kilkuset stopni.", [-0.2, -3.2, 3.2]),
            el("Osłona goleni", "Blacha przykręcona do goleni. Po schowaniu podwozia zamyka otwór w spodzie skrzydła, więc nie potrzebuje własnego napędu.", [-0.75, -1.9, 4.2]),
            el("Drzwi kół głównych", "Duże drzwi pod kadłubem, na zawiasach przy środku samolotu. Otwierają się tylko wtedy, gdy goleń się chowa albo wysuwa, a potem znów zamykają – także na ziemi.", [-0.2, -2.35, 0.95]),
            el("Drzwi wnęki przedniej", "Długie drzwi z przodu otwierają się tylko na czas ruchu goleni. Krótkie drzwi z tyłu są połączone z golenią cięgnem i na ziemi zostają otwarte.", [-13.9, -2.1, 0.6]),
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
                "Amortyzator",
                view([6.5, -2.5, 10.5], [-0.2, -2.7, 3.9]),
                "W każdej goleni jest **amortyzator**: cylinder wypełniony sprężonym azotem i olejem. Gdy goleń \
                 przyjmuje ciężar, błyszczące **tłoczysko** wsuwa się w cylinder, gaz się ściska i odpycha coraz \
                 mocniej – działa jak sprężyna. Na postoju tłoczysko jest wsunięte o ok. 33 cm, a najwięcej może \
                 o 47 cm.\n\n\
                 Olej przeciska się przy tym przez małe otwory i stawia opór – zamienia energię uderzenia w ciepło. \
                 Dzięki temu samolot po przyziemieniu nie podskakuje, tylko łagodnie siada. **Nożyce** z przodu \
                 goleni pozwalają tłoczysku wsuwać się i wysuwać, ale nie obracać.\n\n\
                 Animacja pokazuje przyziemienie na pasie: koła zbliżają się do niego z wysuniętymi amortyzatorami, \
                 dotykają go, tłoczyska wsuwają się głęboko, a po kilku gasnących wahaniach goleń przyjmuje ciężar \
                 samolotu. Potem pilot opuszcza nos, aż koła przednie dotkną pasa.\n\n\
                 Po wyłączeniu animacji suwak zmienia obciążenie: 0% – koła ledwo dotykają pasa (np. tuż przed \
                 oderwaniem), 100% – postój, 200% – twarde lądowanie.",
            )
            .focus(Part::Gear)
            .tl(TlMode::Shock)
            .ctl(Ctl::Toggle { field: Field::E(EP::GLand), label: "Lądowanie (animacja)" })
            .ctl(Ctl::Slider { field: Field::E(EP::GLoad), label: "Obciążenie goleni (bez animacji)", min: 0.0, max: 200.0, unit: "%", scale: 1.0 }),
            Tab::new(
                "Chowanie podwozia",
                view([-12.0, -8.5, 17.0], [-4.0, -2.4, 1.0]),
                "Zaraz po starcie pilot przestawia dźwignię podwozia na **UP**. Schowane koła nie stawiają \
                 oporu powietrza – samolot leci szybciej i spala mniej paliwa.\n\n\
                 Najpierw otwierają się **drzwi wnęk**, potem ruszają golenie: przednia składa się **do przodu**, \
                 do wnęki w nosie, a główne **do środka**, do wnęk pod kadłubem. Na końcu drzwi się zamykają \
                 i spód samolotu znów jest gładki. Czujniki pilnują kolejności – goleń nie ruszy, dopóki drzwi \
                 nie są do końca otwarte.\n\n\
                 Wszystko porusza hydraulika – płyn pod ciśnieniem ok. 200 atmosfer. Gdyby zawiodła, pilot \
                 kręci korbą w kokpicie: otwiera ona zamki i podwozie wypada samo pod własnym ciężarem. Drzwi \
                 zostają wtedy otwarte.",
            )
            .focus(Part::Gear)
            .plane(|p| {
                p.air = 1.0;
                p.run = 1.0;
            })
            .ctl(play("Chowanie i wypuszczanie", Anim::GearCycle)),
            Tab::new(
                "Drzwi i wnęki podwozia",
                view([-3.3, -3.5, 2.9], [-0.05, -1.6, 0.62]),
                "Patrzysz od spodu, jak mechanik podczas przeglądu. Na ziemi **drzwi kół głównych** są zwykle \
                 zamknięte, choć podwozie jest wypuszczone – otwiera się je osobną dźwignią, żeby zajrzeć do \
                 środka.\n\n\
                 Każda strona ma własną **wnękę**, a między nimi biegnie mocna **belka kilowa**, do której \
                 przymocowane są zawiasy drzwi. W locie leżą tu koła, a dookoła nich rury i zawory – \
                 pokazują je następne zakładki. Schowaną goleń trzyma u góry stalowy hak – **zamek położenia schowanego**, więc \
                 hydraulika nie musi jej ciągle podpierać.\n\n\
                 Goleń przechodzi też przez spód skrzydła. Ten otwór zamyka **osłona** przykręcona do samej \
                 goleni i mała klapka obok. Zamknij drzwi przełącznikiem i zobacz, co zostaje odkryte na ziemi.",
            )
            .focus(Part::Gear)
            .plane(|p| p.gear_doors = 1.0)
            .ctl(Ctl::Toggle { field: Field::GearDoors, label: "Otwarte drzwi wnęk" }),
            Tab::new(
                "Wnęka główna: zbiornik i rury",
                view([-0.75, -2.05, 1.15], [0.55, -1.15, 0.80]),
                "Zaglądasz do lewej wnęki, w stronę ogona. Podwozie, klapy i hamulce porusza **olej pod \
                 ciśnieniem ok. 200 atmosfer** – to jest hydraulika. Szary walec w rogu to **zbiornik** jednego z \
                 trzech niezależnych układów, zielonego. Okrągły wskaźnik pokazuje mechanikowi, ile płynu zostało.\n\n\
                 Płyn rozprowadzają stalowe **rury**. **Kolorowe opaski** mówią, co w nich płynie, a obejmy \
                 trzymają je z dala od siebie, żeby od drgań nie przetarły się nawzajem. Czarne wiązki to przewody \
                 elektryczne.\n\n\
                 Mała skrzynka na belce kilowej należy do **wypuszczania awaryjnego**. Gdy hydraulika zawiedzie, \
                 pilot kręci korbą w kokpicie, wałek otwiera zamki i podwozie opada pod własnym ciężarem.\n\n\
                 Wszystko tłoczy się przy ścianach, bo środek po starcie zajmuje koło.",
            )
            .focus(Part::Gear)
            .plane(|p| p.gear_doors = 1.0),
            Tab::new(
                "Wnęka główna: akumulator i zawory",
                view([0.42, -2.0, 0.95], [-1.0, -1.35, 1.02]),
                "To ta sama wnęka, ale w stronę dziobu. Pod stropem wisi lekka **rama**, a na niej osprzęt \
                 hydrauliki.\n\n\
                 **Akumulator** działa jak sprężyna. W środku jest sprężony azot, na który napiera płyn. Oddaje \
                 ciśnienie, gdy pompa nie nadąża, i łagodzi uderzenia w rurach.\n\n\
                 **Zawory** są sterowane prądem. Dźwignia w kokpicie nie jest połączona z podwoziem – wysyła \
                 sygnał, a zawór wpuszcza płyn do właściwej rury. **Filtr** wyłapuje drobiny metalu, zanim \
                 porysują tłoki.\n\n\
                 Nad ramą biegnie **wał**, który napędza klapy w obu skrzydłach naraz.",
            )
            .focus(Part::Gear)
            .plane(|p| p.gear_doors = 1.0),
            Tab::new(
                "Wnęka główna: zespół PTU",
                view([-0.32, -1.62, -0.95], [0.46, -1.06, -0.36]),
                "W prawej wnęce stoi **PTU**, zespół przekazywania mocy. To dwie maszyny na jednym wale: jedna \
                 należy do układu **zielonego**, druga do **żółtego**.\n\n\
                 Gdy w jednym układzie ciśnienie spadnie, drugi obraca wał i pompuje za niego. Płyny się przy \
                 tym **nie mieszają** – przechodzi tylko ruch, więc wyciek z jednego układu nie opróżni drugiego.\n\n\
                 To właśnie PTU słychać czasem w kabinie A320 przed startem i po lądowaniu. Urywany dźwięk, podobny do \
                 szczekania psa albo piłowania, jest zupełnie normalny.",
            )
            .focus(Part::Gear)
            .plane(|p| p.gear_doors = 1.0),
            Tab::new(
                "Wnęka przednia",
                view([-14.55, -3.30, -0.12], [-12.95, -1.25, 0.06]),
                "Przednia wnęka jest wąska, bo mieści tylko jedną goleń z dwoma małymi kołami. Goleń składa się \
                 **do przodu**. Dzięki temu przy wypuszczaniu awaryjnym pęd powietrza pomaga ją otworzyć.\n\n\
                 Na jednym boku są **zawory** drzwi i skręcania kół oraz mały **akumulator**, na drugim skrzynki, do \
                 których schodzą się przewody **czujników**. To one mówią załodze, czy goleń jest zablokowana.\n\n\
                 Skośny **zastrzał** podpiera wypuszczoną goleń, a przy chowaniu składa się jak łokieć. Klapa w \
                 tylnej ścianie prowadzi do **przedziału elektroniki**, gdzie stoją komputery samolotu.",
            )
            .focus(Part::Gear)
            .plane(|p| p.gear_doors = 1.0),
            Tab::new(
                "Koła i hamulce",
                view([3.0, -2.75, 6.9], [-0.05, -2.95, 3.75]),
                "Koła główne mają opony o średnicy prawie **1,2 m**, napompowane azotem do ok. **14 atmosfer** \
                 – pięć razy mocniej niż opony samochodu. Azot nie pali się i nie zawiera wilgoci.\n\n\
                 Rowki wokół opony odprowadzają wodę z mokrego pasa. **Felga** jest skręcona z dwóch połówek, bo \
                 tak sztywnej opony nie da się naciągnąć na jednoczęściową.\n\n\
                 W środku każdego koła głównego jest pakiet **tarcz hamulcowych z węgla**: co druga kręci się \
                 z kołem, pozostałe stoją. **Tłoczki** dookoła ściskają cały pakiet. Komputer pilnuje, \
                 żeby koło się nie zablokowało (jak ABS w aucie), a po wylądowaniu może hamować sam, \
                 z siłą wybraną przez pilota (autobrake).",
            )
            .focus(Part::Gear),
            Tab::new(
                "Hamulce i autobrake",
                view([7.5, -2.4, 12.5], [-1.0, -3.1, 3.8]),
                "A320 właśnie wylądował, ok. 400 m za progiem pasa, z prędkością ok. 130 węzłów (240 km/h). Pas ma \
                 3 km – czy samolot się zatrzyma i jak długo to potrwa, zależy od hamowania.\n\n\
                 Hamują tylko **cztery koła główne**. W każdym jest zestaw tarcz z **kompozytu węglowego**: lekkiego \
                 i odpornego na bardzo wysoką temperaturę. Hamowanie zamienia ruch samolotu w ciepło – tarcze \
                 nagrzewają się do kilkuset stopni i potem długo stygną.\n\n\
                 Przed lądowaniem pilot wybiera siłę **automatycznego hamowania** (autobrake): **LO** – łagodnie, \
                 na długich pasach, albo **MED** – mocniej, na krótszych. Po przyziemieniu samolot sam hamuje \
                 równo, z wybraną siłą. Bez hamulców kół zwalniają go tylko odwracacze ciągu i opór spoilerów – \
                 wtedy dobieg jest bardzo długi.\n\n\
                 Patrz na temperatury w ramce, takie jak na ekranie kół (WHEEL) w kokpicie: przy mocnym hamowaniu \
                 tarcze zaczynają się żarzyć.",
            )
            .focus(Part::Gear)
            .tl(TlMode::Brakes)
            .ctl(Ctl::Choice { field: Field::E(EP::GAb), label: "Hamowanie", options: crate::gl::AB_OPTS }),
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
            Tab::new(
                "Zawracanie na pasie",
                view([-40.0, 82.0, -30.0], [-3.0, -3.7, 7.0]),
                "Czasem samolot musi zawrócić na końcu pasa – np. na małym lotnisku, gdzie nie ma drogi \
                 kołowania wzdłuż pasa. Samolot nie umie jechać do tyłu, więc zawraca jednym ciągłym łukiem.\n\n\
                 Obraca się wokół punktu leżącego na przedłużeniu **osi kół głównych**, które się nie skręcają. \
                 Im mocniej skręcone koła przednie, tym bliżej kadłuba ten punkt i tym ciaśniejszy zakręt. Dlatego \
                 pilot najpierw podjeżdża pod przeciwną krawędź pasa, a dopiero potem skręca kierownicę (tiller) \
                 do oporu.\n\n\
                 Ustaw suwakiem skręt kół (w lewo albo w prawo) i wybierz nawierzchnię – od razu zobaczysz, czy \
                 samolot się zmieści, a animacja pokaże cały zawrót. Przerywane linie to przewidywany tor kół \
                 i końcówek skrzydeł, a pomarańczowe – wymagany zapas 3 m od krawędzi. Jeśli któreś koło wjedzie \
                 w zapas, samolot staje, a miejsce zaznacza czerwone kółko. A320 przy pełnym skręcie potrzebuje \
                 ok. 27 m nawierzchni – na pasie szerokości 30 m zawróci, na drodze kołowania już nie.",
            )
            .focus(Part::Gear)
            .tl(TlMode::Steer)
            .ctl(Ctl::Slider { field: Field::E(EP::GTiller), label: "Skręt kół przednich (tiller): ← prawo · lewo →", min: -75.0, max: 75.0, unit: "°", scale: 1.0 })
            .ctl(Ctl::Choice { field: Field::E(EP::GLvl), label: "Nawierzchnia", options: crate::gl::LVL_OPTS })
            .ctl(Ctl::Toggle { field: Field::E(EP::GHint), label: "Przewidywany tor" }),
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
            door_lab(
                "Otwieranie drzwi",
                DoorMode::Open,
                "Drzwi pasażerskie A320 otwiera się w kilku krokach: **dźwignia w górę**, drzwi **unoszą się** \
                 z ograniczników, **wysuwają** na zewnątrz i **obracają do przodu** na ramieniu, aż staną wzdłuż \
                 kadłuba.\n\n\
                 Każdy krok ma swój powód – poniżej widać, dlaczego drzwi nie mogą po prostu otworzyć się jak w \
                 samochodzie.",
            ),
            door_lab(
                "Uzbrajanie zjeżdżalni",
                DoorMode::Arm,
                "W dolnej części drzwi jest złożona **zjeżdżalnia**. To, czy wystrzeli przy otwarciu, zależy od \
                 **dźwigni uzbrajania**: na ARMED drążek zjeżdżalni zostaje przypięty do podłogi.\n\n\
                 Stąd komunikaty, które słychać na każdym locie: „arm doors and cross-check” przed odepchnięciem \
                 i „disarm doors” po przylocie.",
            ),
            door_lab(
                "Otwarcie awaryjne",
                DoorMode::Slide,
                "Gdy drzwi są **uzbrojone**, wystarczy podnieść dźwignię. Resztę robi samolot: **siłownik** z \
                 butlą gazu otwiera drzwi, a drążek w podłodze wyciąga **zjeżdżalnię**, która napełnia się w ok. \
                 6 sekund.",
            ),
            door_lab(
                "Wyjście nad skrzydłem",
                DoorMode::Wing,
                "Nad skrzydłem są **dwie pary** mniejszych wyjść awaryjnych. Otwiera je pasażer siedzący obok – \
                 dlatego przed startem załoga pyta, czy zgadza się pomóc.\n\n\
                 Klapa odskakuje do góry, a pasażerowie wychodzą na **skrzydło** i zjeżdżają na ziemię po \
                 zjeżdżalni rozkładanej za skrzydłem.",
            ),
            door_lab(
                "Ewakuacja w 90 sekund",
                DoorMode::Evac,
                "Wszystkie wyjścia otwierają się naraz: **cztery drzwi** ze zjeżdżalniami i **cztery wyjścia** nad \
                 skrzydłami. Przepisy wymagają, żeby komplet pasażerów opuścił samolot w **90 sekund** – nawet \
                 gdy działa tylko połowa wyjść.",
            ),
            door_lab(
                "Drzwi w locie",
                DoorMode::Press,
                "Czy pasażer może otworzyć drzwi w czasie lotu? **Nie** – i nie chodzi o zamek. Drzwi działają \
                 jak **korek**: ciśnienie w kabinie dociska je od środka do ramy z siłą kilku ton.",
            ),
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
        summary: "Pozycyjne, beacon, stroboskopy, reflektory, lampy skrzydła i logo – jak są zbudowane, co świeci i kiedy",
        icon: icon::LIGHTBULB,
        part: Some(Part::Lights),
        elements: vec![
            el("Pozycyjne", "Czerwone na lewym końcu skrzydła, zielone na prawym, białe z tyłu. Po ich kolorach widać z daleka, w którą stronę leci samolot.", [2.75, 0.18, 16.96]),
            el("Beacon", "Czerwone, migające światło na grzbiecie i pod brzuchem. Świeci, gdy pracują silniki – ostrzega obsługę naziemną.", [-3.0, 2.15, 0.0]),
            el("Stroboskopy", "Białe, bardzo jasne błyski na końcach skrzydeł i ogonie. Włączane przy wejściu na pas.", [19.34, 0.83, 0.0]),
            el("Światła lądowania", "Dwa silne reflektory pod skrzydłami, przy kadłubie. Wysuwają się w dół i oświetlają pas.", [-1.66, -1.45, 2.75]),
            el("Światła na goleni", "Na przedniej goleni: u góry reflektor startu i reflektor kołowania (do przodu), niżej dwa światła zjazdu z pasa (na boki).", [-12.76, -2.35, 0.19]),
            el("Reflektor skrzydła", "Lampa w boku kadłuba oświetla przednią krawędź skrzydła i silnik, żeby załoga mogła sprawdzić, czy nie ma na nich lodu.", [-5.4, 0.3, 1.95]),
            el("Logo", "Lampy w stateczniku poziomym oświetlają znak linii na usterzeniu pionowym.", [16.2, 1.12, 1.95]),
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
                 Na goleni przedniej są jeszcze cztery. **Reflektor startu** pomaga oświetlić pas, **reflektor \
                 kołowania** świeci szerzej i bliżej, a dwa **reflektory zjazdu z pasa** – na boki, żeby w nocy \
                 trafić w zakręt drogi kołowania.",
            )
            .focus(Part::Lights)
            .night()
            .plane(|p| {
                p.run = 1.0;
                p.landing = true;
                p.taxi = true;
                p.turnoff = true;
            }),
            Tab::new(
                "Światła pozycyjne (NAV)",
                view([-12.0, 2.5, 62.0], [-1.0, 0.0, 0.0]),
                "Nocą z samolotu widać tylko jego światła. Żeby pilot innego samolotu wiedział, w którą stronę \
                 lecimy, **światła pozycyjne** świecą tylko w wyznaczonych kierunkach (sektorach): **czerwone** na \
                 końcu lewego skrzydła – od nosa 110° w lewo, **zielone** na prawym – 110° w prawo, a **białe** \
                 z tyłu – 140° do tyłu. Sektory prawie na siebie nie zachodzą.\n\n\
                 Patrzysz z kokpitu innego samolotu, nocą. Widzisz **czerwone**? To jego lewy bok – leci z prawej na \
                 lewo. **Zielone** – prawy bok, leci z lewej na prawo. **Czerwone i zielone naraz** – leci prosto na \
                 ciebie. **Tylko białe** – oddala się. Mapka w ramce pokazuje z góry, w który sektor patrzysz. Tak \
                 samo oznakowane są statki.",
            )
            .focus(Part::Lights)
            .night()
            .tl(TlMode::LNav)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
            })
            .ctl(Ctl::Choice { field: Field::E(EP::LView), label: "Samolot przed tobą", options: NAV_VIEW }),
            Tab::new(
                "Beacon i stroboskopy",
                view([-14.0, 12.0, 32.0], [1.0, -1.0, 0.0]),
                "Światła ostrzegawcze błyskają, bo błysk przyciąga wzrok dużo lepiej niż stałe światło. Czerwone \
                 **beacony** na grzbiecie i pod brzuchem błyskają ok. 55 razy na minutę. Piloci zapalają je \
                 tuż przed wypchnięciem i uruchomieniem silników. Dla ludzi na płycie to znak: silniki pracują albo \
                 zaraz ruszą – trzymaj się z daleka.\n\n\
                 Białe **stroboskopy** na końcach skrzydeł błyskają podwójnie, a na ogonie – pojedynczo. Są tak \
                 jasne, że na ziemi oślepiałyby innych, więc świecą dopiero na pasie startowym i w powietrzu. \
                 W położeniu **AUTO** zapalają się same, gdy koła oderwą się od ziemi – wyłącz „Samolot \
                 w powietrzu” i zobacz.",
            )
            .focus(Part::Lights)
            .night()
            .tl(TlMode::LAnti)
            .ctl(Ctl::Toggle { field: Field::E(EP::LAir), label: "Samolot w powietrzu" }),
            Tab::new(
                "Lampy na końcu skrzydła",
                view([1.75, 0.62, 17.75], [2.80, 0.17, 16.92]),
                "W przedniej krawędzi końcówki skrzydła jest przezroczysty **klosz** o kształcie skrzydła – \
                 dzięki temu powietrze opływa go tak samo jak blachę. Pod kloszem siedzą dwa różne światła.\n\n\
                 **Światło pozycyjne** ma kolorową osłonę: na lewym skrzydle czerwoną, na prawym zieloną. Są tu \
                 dwie jednakowe lampy, główna i zapasowa.\n\n\
                 **Stroboskop** działa jak lampa błyskowa w aparacie: w zwiniętej szklanej rurce z gazem \
                 (ksenonem) przeskakuje krótki, bardzo silny impuls prądu.",
            )
            .focus(Part::Lights)
            .plane(|p| p.nav = true)
            .ctl(Ctl::Toggle { field: Field::Nav, label: "Światło pozycyjne" })
            .ctl(Ctl::Toggle { field: Field::Strobe, label: "Stroboskop" }),
            Tab::new(
                "Lampy na ogonie",
                view([20.35, 1.20, 0.62], [19.32, 0.90, 0.0]),
                "Na samym końcu kadłuba, pod wylotem spalin małego silnika **APU**, jest jeszcze jeden klosz. \
                 Świeci z niego **białe światło pozycyjne**, które widać tylko z tyłu, i błyska trzeci \
                 **stroboskop**.\n\n\
                 Dwa stroboskopy na skrzydłach i ten na ogonie razem widać z każdej strony samolotu.",
            )
            .focus(Part::Lights)
            .plane(|p| p.nav = true)
            .ctl(Ctl::Toggle { field: Field::Nav, label: "Światło pozycyjne" })
            .ctl(Ctl::Toggle { field: Field::Strobe, label: "Stroboskop" }),
            Tab::new(
                "Beacon z bliska",
                view([-3.55, 2.48, 0.46], [-3.0, 2.12, 0.0]),
                "**Beacon** to lampa błyskowa pod czerwonym kloszem. Jedna jest na grzbiecie kadłuba, druga \
                 pod brzuchem, więc ostrzegawczy błysk widzi i mechanik pod skrzydłem, i kontroler w wieży.\n\n\
                 **Odbłyśnik** pod rurką rozrzuca światło na boki. Klosz jest niski i zaokrąglony, żeby jak \
                 najmniej hamował samolot, a podstawa jest przykręcona do poszycia i uszczelniona, bo kabina pod \
                 nią jest pod ciśnieniem.",
            )
            .focus(Part::Lights)
            .ctl(Ctl::Toggle { field: Field::Beacon, label: "Beacon włączony" }),
            Tab::new(
                "Reflektor lądowania",
                view([-2.12, -2.32, 3.16], [-1.70, -1.46, 2.77]),
                "Pod nasadą każdego skrzydła jest **wnęka** z reflektorem lądowania. Schowany leży szybą w dół, \
                 równo ze skrzydłem, i nie stawia oporu powietrzu.\n\n\
                 Gdy pilot go włączy, mały **silnik elektryczny** obraca go na **zawiasie** do przodu. Lampa \
                 zapala się dopiero wtedy, gdy jest całkiem wysunięta. Żebra na obudowie oddają ciepło, bo żarówka \
                 ma moc ok. 600 W – tyle co kilkadziesiąt domowych żarówek LED.\n\n\
                 Przełącznik ma trzy położenia: **ON** – wysunięty i świeci, **OFF** – wysunięty, ale zgaszony, \
                 **RETRACT** – schowany.",
            )
            .focus(Part::Lights)
            .plane(|p| p.landing = true)
            .ctl(Ctl::Toggle { field: Field::Landing, label: "Reflektor włączony" }),
            Tab::new(
                "Reflektory na goleni przedniej",
                view([-14.75, -2.28, 0.06], [-12.75, -2.43, 0.0]),
                "Na przedniej goleni są cztery reflektory. Dwa górne świecą prosto: większy **reflektor startu** \
                 (ok. 600 W) i **reflektor kołowania** (ok. 400 W). Dwa niższe są odchylone na boki – to \
                 **reflektory zjazdu z pasa**.\n\n\
                 Górnymi steruje jeden przełącznik **NOSE**: w położeniu **TAXI** świeci tylko reflektor \
                 kołowania, a w położeniu **T.O.** (od angielskiego „take-off”, start) – oba naraz.\n\n\
                 Są przymocowane na stałe do goleni, więc po starcie chowają się razem z nią i gasną same.",
            )
            .focus(Part::Lights)
            .plane(|p| p.taxi = true)
            .ctl(Ctl::Toggle { field: Field::Taxi, label: "Reflektor kołowania" })
            .ctl(Ctl::Toggle { field: Field::Landing, label: "Reflektory startu i lądowania" })
            .ctl(Ctl::Toggle { field: Field::Turnoff, label: "Zjazd z pasa" }),
            Tab::new(
                "Lądowanie nocą",
                view([42.0, 6.0, 6.0], [-60.0, -8.0, 0.0]),
                "Lądowanie nocą. Dwa **reflektory lądowania** pod skrzydłami oświetlają pas przed samolotem – im \
                 niżej samolot, tym jaśniejsza plama światła na pasie. Gdy samolot zwolni do prędkości kołowania, \
                 załoga gasi reflektory lądowania i zapala reflektory na przedniej goleni.\n\n\
                 Do pasa prowadzą **światła podejścia** – „biegnący” błysk wskazuje, gdzie zaczyna się pas. \
                 Zielone światła oznaczają **początek pasa**, białe – jego krawędzie i środek. Z lewej świecą \
                 cztery lampy **PAPI**, które mówią pilotowi, czy schodzi pod właściwym kątem: dwie białe i dwie \
                 czerwone – dobrze; więcej białych – za wysoko; więcej czerwonych – za nisko.\n\n\
                 Reflektory lądowania zapala się przy starcie i przy zniżaniu poniżej ok. 3 km: wtedy samolot \
                 lepiej widzą inni piloci – i ptaki.",
            )
            .focus(Part::Lights)
            .night()
            .tl(TlMode::LLand),
            Tab::new(
                "Kołowanie i zjazd z pasa",
                view([30.0, 15.0, 28.0], [-30.0, -4.0, -6.0]),
                "Po wylądowaniu samolot zwalnia i skręca z pasa na drogę kołowania – tu po łuku **szybkiego \
                 zjazdu**. Na przedniej goleni świeci **reflektor kołowania** – szeroka wiązka przed samolotem – \
                 a dwa **reflektory zjazdu z pasa** oświetlają ukośnie boki zakrętu, tam, gdzie samolot zaraz \
                 skręci.\n\n\
                 Drogę wskazują światła w nawierzchni: **zielone** wyznaczają oś drogi kołowania, a **niebieskie** \
                 świecą na jej krawędziach. Gdy samolot zjedzie z pasa, załoga gasi reflektory zjazdu i stroboskopy \
                 – zobacz, jak znika światło po bokach.",
            )
            .focus(Part::Lights)
            .night()
            .tl(TlMode::LTaxi),
            Tab::new(
                "Oświetlenie skrzydła",
                view([-12.5, 2.4, 2.4], [-2.0, -0.8, 10.0]),
                "Lot nocą, w chmurze ze śniegiem. Na boku kadłuba przed skrzydłem jest **reflektor skrzydła**. \
                 Oświetla **przednią krawędź skrzydła** i **wlot silnika** – miejsca, na których lód osadza się \
                 najpierw.\n\n\
                 Załoga zapala go na chwilę, żeby sprawdzić, czy na skrzydle jest lód i czy działa ogrzewanie \
                 przeciw oblodzeniu. Na początku reflektor jest zgaszony – skrzydła prawie nie widać i lód łatwo \
                 przegapić. Po chwili pilot włącza go przełącznikiem **WING** na panelu górnym. Płatki śniegu \
                 błyszczą tylko w świetle reflektora – widać, dokąd on świeci.",
            )
            .focus(Part::Lights)
            .night()
            .tl(TlMode::LWing)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
            })
            .ctl(Ctl::Toggle { field: Field::E(EP::LIce), label: "Lód na krawędzi natarcia" })
            .ctl(Ctl::Toggle { field: Field::E(EP::LSnow), label: "Lot w chmurze ze śniegiem" }),
            Tab::new(
                "Światła logo",
                view([36.0, 5.0, 22.0], [15.0, 4.0, 0.0]),
                "Na górze poziomych „skrzydełek” ogona, przy kadłubie, są **światła logo**. Świecą w górę \
                 i oświetlają statecznik pionowy ze znakiem linii lotniczej. To nie tylko reklama: jasno oświetlony \
                 ogon dobrze widać z wieży i z innych samolotów na lotnisku.\n\n\
                 W A320 włącza je ten sam przełącznik co światła pozycyjne – **NAV & LOGO** na panelu górnym. Logo \
                 świeci tylko na ziemi albo przy wypuszczonych klapach, czyli przy starcie i lądowaniu. Na \
                 początku ogon tonie w ciemności – po chwili pilot włącza przełącznik i statecznik się rozjaśnia.",
            )
            .focus(Part::Lights)
            .night()
            .tl(TlMode::LLogo),
        ],
    }
}

/// Położenie obserwatora w zakładce o światłach pozycyjnych.
const NAV_VIEW: &[(&str, f32)] = &[("z lewej strony", 0.0), ("z prawej strony", 1.0), ("z przodu", 2.0), ("z tyłu", 3.0), ("z góry – sektory", 4.0)];

/* ------------------------------------------------------------------ APU */

fn apu() -> Module {
    Module {
        id: "apu",
        title: "APU",
        summary: "Mały silnik w ogonie: prąd i sprężone powietrze na ziemi",
        icon: icon::LIGHTNING,
        part: Some(Part::Apu),
        elements: vec![
            el("Rozrusznik-prądnica", "Przy rozruchu kręci całym APU jak rozrusznik w samochodzie. Gdy APU już pracuje, ta sama maszyna wytwarza prąd.", [15.65, 0.76, 0.00]),
            el("Skrzynka napędów", "Koła zębate napędzają stąd prądnicę, pompę oleju i pompę paliwa. Na dole jest zbiornik oleju, obok filtry.", [15.83, 0.57, 0.00]),
            el("Komora wlotowa", "Blaszana skrzynia z siatką. Stąd powietrze rozchodzi się do obu sprężarek.", [16.15, 0.56, -0.32]),
            el("Kanał chłodzenia oleju", "Pomarańczowy kanał z tworzywa bierze powietrze do wentylatora, który chłodzi olej.", [16.08, 1.29, -0.22]),
            el("Komora spalania", "Tu pali się paliwo. Srebrna mata zatrzymuje ciepło, żeby nie nagrzewało ogona.", [16.55, 0.51, 0.04]),
            el("Turbina", "Dwa wieńce łopatek obracane przez gorące spaliny. Napędzają sprężarki i prądnicę.", [16.75, 0.60, 0.00]),
            el("Tłumik i rura wylotowa", "Wycisza APU i prowadzi spaliny na sam koniec ogona.", [17.23, 0.63, 0.00]),
            el("Ściana ogniowa", "Metalowa ściana, która w razie pożaru oddziela APU od reszty samolotu.", [15.31, 0.48, 0.29]),
            el("Drzwi komory", "Dwoje drzwi od spodu. Mechanik otwiera je, żeby obejrzeć albo wyjąć APU.", [16.6, -0.75, 1.5]),
            el("Kanał wlotowy", "Skrzynia na prawych drzwiach. Po zamknięciu jej czerwona uszczelka przylega do komory wlotowej.", [16.1, -0.55, -1.25]),
            el("Wylot spalin", "Otwór na samym końcu stożka ogonowego.", [19.4, 1.1, 0.0]),
        ],
        tabs: vec![
            Tab::new(
                "Silnik w ogonie",
                view([15.0, -2.9, 1.5], [16.4, 0.3, 0.0]),
                "**APU** (Auxiliary Power Unit) to mały silnik turbinowy w stożku ogonowym. Nie pcha \
                 samolotu – daje **prąd** i **sprężone powietrze**, gdy duże silniki stoją.\n\n\
                 Dzięki niemu na postoju działa klimatyzacja i oświetlenie, a sprężone powietrze z APU \
                 kręci rozruszniki silników przed odlotem. W razie awarii może też zasilać samolot w locie.\n\n\
                 Patrzysz od spodu, jak mechanik na podnośniku. Komora ma **dwoje drzwi**. Na prawych jest kanał, \
                 którym powietrze wpada do APU. Zamknij drzwi przełącznikiem poniżej i zobacz, że z zewnątrz \
                 widać tylko klapę wlotu i otwór wylotu.",
            )
            .focus(Part::Apu)
            .plane(|p| p.apu_doors = 1.0)
            .ctl(Ctl::Toggle { field: Field::ApuDoors, label: "Otwarte drzwi komory" }),
            Tab::new(
                "APU od środka",
                view([17.4, 1.45, 2.7], [16.35, 0.85, 0.0]),
                "W przekroju widać, jak mało miejsca zajmuje APU A320 (Honeywell 131-9A): to turbina wielkości \
                 dużej walizki, ważąca ok. 160 kg. Z przodu ma **skrzynkę napędów z rozrusznikiem-prądnicą**, \
                 za nią **sprężarkę obciążeniową**, która daje powietrze do samolotu, potem **sprężarkę** \
                 i **komorę spalania** części napędowej, a z tyłu dwustopniową **turbinę**.\n\n\
                 Spaliny przechodzą przez tłumik i długą rurę do otworu na końcu stożka. Cały przedział APU jest \
                 oddzielony **ścianą ogniową**, ma pętle czujników pożaru i własną butlę gaśniczą.",
            )
            .focus(Part::Apu)
            .plane(|p| p.apu_lamp = true)
            .half_left(),
            apu_lab(
                "Rozruch APU",
                ApMode::Start,
                view([17.1, 1.3, 2.5], [16.15, 0.8, 0.0]),
                "APU uruchamia się z akumulatorów – to pierwsze, co robi załoga po wejściu na pokład, jeśli na \
                 lotnisku nie ma zasilania naziemnego. **MASTER SW** otwiera klapę wlotu powietrza, **START** \
                 włącza rozrusznik. Przy ok. 7% obrotów wtryskiwacze dostają paliwo i świece je zapalają, przy \
                 ok. 55% rozrusznik się odłącza, a po dojściu do 100% na ekranie pojawia się **AVAIL**.",
            ),
            apu_lab(
                "Przepływ przez APU",
                ApMode::Flow,
                view([17.0, 1.35, 2.3], [16.3, 0.85, 0.0]),
                "Powietrze wchodzi przez **klapę wlotu** na prawej burcie stożka. Część trafia do **sprężarki \
                 obciążeniowej** i płynie przewodem do samolotu (błękitne), reszta przechodzi przez drugą \
                 sprężarkę do **komory spalania** (żółte). Gorące spaliny (czerwone) kręcą **turbiną**, a ta – \
                 przez wał – wszystkimi sprężarkami i prądnicą.",
            ),
            apu_lab(
                "Prąd i powietrze dla samolotu",
                ApMode::Loads,
                view([30.0, 14.0, 26.0], [2.0, -0.5, 1.5]),
                "Na postoju APU zastępuje silniki: **prądnica** (90 kVA) zasila samolot, a **sprężone \
                 powietrze** płynie do pakietów klimatyzacji i do rozrusznika silnika. Załoga włącza po kolei \
                 APU BLEED, oba pakiety, a na końcu uruchamia silnik 1.\n\n\
                 Im więcej prądu i powietrza bierze samolot, tym więcej paliwa spala APU i tym wyższa jest \
                 temperatura spalin.",
            )
            .ctl(Ctl::Slider { field: Field::E(EP::ApLoad), label: "Pobór prądu w samolocie", min: 0.0, max: 90.0, unit: "kVA", scale: 1.0 }),
            apu_lab(
                "Wyłączanie i zabezpieczenia",
                ApMode::Stop,
                view([17.2, 1.4, 2.6], [16.2, 0.85, 0.0]),
                "Wyłączone przyciskiem MASTER SW APU, które dawało powietrze, najpierw **chłodzi się** ok. minuty \
                 bez obciążenia, a dopiero potem gaśnie.\n\n\
                 Sterownik APU sam je wyłącza przy **nadobrotach**, **przegrzaniu** albo **spadku ciśnienia oleju**. \
                 Przy **pożarze** na ziemi APU gaśnie samo, a butla gaśnicza wyładowuje się samoczynnie – załoga \
                 i tak wciska APU FIRE i wyłącza MASTER SW.",
            )
            .ctl(Ctl::Choice { field: Field::E(EP::ApFault), label: "Co się dzieje", options: crate::ap::FAULT_OPTS }),
        ],
    }
}

/// Zakładka z laboratorium APU (przekrój stożka ogonowego; w zakładce o prądzie i powietrzu – cały samolot).
fn apu_lab(title: &'static str, m: ApMode, v: crate::lesson::View, text: &'static str) -> Tab {
    let t = Tab::new(title, v, text).focus(Part::Apu).tl(TlMode::Apu(m)).plane(|p| p.air = 0.0);
    if m == ApMode::Loads {
        t
    } else {
        t.plane(|p| {
            p.air = 0.0;
            p.apu_lamp = true;
        })
        .half_left()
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
                 do ponad 80 cm.\n\n\
                 Jasne paski na podłodze świecą w ciemności i prowadzą do wyjść, gdy zgaśnie światło albo kabinę \
                 wypełni dym.",
            )
            .focus(Part::Cabin)
            .inside(),
            Tab::new(
                "Fotel z bliska",
                view([-1.95, 1.05, 0.25], [-2.75, 0.33, -0.60]),
                "Fotel w samolocie jest cienki i lekki, bo każdy kilogram kosztuje paliwo. Musi jednak wytrzymać \
                 szarpnięcie **16 razy większe** od ciężaru pasażera.\n\n\
                 Cała trójka stoi na wspólnej ramie, a jej nogi są zapięte w metalowych **szynach** w podłodze. \
                 Dzięki nim linia może przesunąć rzędy bliżej albo dalej. Nisko przy podłodze biegnie **pałąk**: nie \
                 pozwala, żeby przy hamowaniu bagaż spod fotela pojechał do przodu.\n\n\
                 Z tyłu oparcia są **stolik** z obrotowym zatrzaskiem, kieszeń z instrukcją bezpieczeństwa i **siatka** \
                 na drobiazgi. Mały przycisk w podłokietniku pochyla oparcie. Pod siedziskiem leży kamizelka \
                 ratunkowa – wyciąga się ją za czerwoną taśmę.",
            )
            .focus(Part::Cabin)
            .inside(),
            Tab::new(
                "Nad głową",
                view([-6.9, 1.30, 0.42], [-4.9, 1.30, -0.95]),
                "Nad fotelami wiszą **schowki** na bagaż podręczny. Klapa otwiera się w górę i sama zostaje \
                 w tym położeniu. Jej wypukły kształt daje miejsce na walizki, a nie zabiera go nad głową.\n\n\
                 Przed startem załoga sprawdza, czy każda klapa jest zatrzaśnięta. Przy turbulencjach bagaż \
                 potrafi wypaść z siłą, która robi krzywdę.\n\n\
                 Światło kabiny jest ukryte między schowkami a sufitem, więc nie razi w oczy. Obok niego są \
                 szczeliny, którymi wpada świeże powietrze.",
            )
            .focus(Part::Cabin)
            .inside()
            .plane(|p| p.cabin_open = 1.0)
            .ctl(Ctl::Toggle { field: Field::CabinOpen, label: "Otwarte schowki" }),
            Tab::new(
                "Panel nad fotelem",
                view([-4.62, 0.52, -0.62], [-4.50, 1.10, -1.27]),
                "Tak wygląda panel, gdy siedzisz i patrzysz w górę. Każde miejsce w trójce ma własną **lampkę** \
                 i **nawiew**, który można przekręcić albo zamknąć.\n\n\
                 Niebieski przycisk **wzywa załogę**. Pomarańczowe znaki przypominają o pasach i zakazie palenia, \
                 a z **głośnika** słychać komunikaty.\n\n\
                 Za jasną klapką obok leżą **maski tlenowe**. Klapka otwiera się sama, gdy w kabinie spadnie \
                 ciśnienie. Masek są cztery na trzy fotele, żeby starczyło też dla dziecka na kolanach.",
            )
            .focus(Part::Cabin)
            .inside(),
            Tab::new(
                "Okno z bliska",
                view([-8.33, 0.84, -1.02], [-8.63, 0.60, -1.80]),
                "Patrzysz przez **trzy szyby**. Tej od strony kabiny można dotknąć: nie trzyma ciśnienia, tylko \
                 chroni dwie pozostałe przed porysowaniem. Dwie grubsze siedzą dalej, w poszyciu samolotu.\n\n\
                 Na dole widać mały **otworek**. Jest w środkowej szybie i wyrównuje ciśnienie, żeby całe obciążenie \
                 brała szyba zewnętrzna. Przy okazji wypuszcza wilgoć, więc okno mniej paruje.\n\n\
                 **Roletę** podnosi się do startu i lądowania. Wzrok przyzwyczaja się wtedy do światła na zewnątrz, \
                 a załoga od razu zauważy, gdyby coś działo się przy skrzydle.",
            )
            .focus(Part::Cabin)
            .inside()
            .ctl(Ctl::Slider { field: Field::Shade, label: "Roleta", min: 0.0, max: 1.0, unit: "%", scale: 100.0 }),
            Tab::new(
                "Z czego składa się okno",
                view([-8.02, 1.03, -0.94], [-8.60, 0.66, -1.54]),
                "To samo okno rozłożone na części, w kolejności od kabiny do poszycia.\n\n\
                 **Ramka** z roletą i **szyba ochronna** należą do wykładziny kabiny. Za nimi jest właściwe okno: \
                 **dwie szyby z akrylu** osadzone we wspólnej gumowej **uszczelce**. Akryl jest lżejszy od szkła \
                 i nie rozpryskuje się na ostre kawałki.\n\n\
                 Na wysokości przelotowej powietrze w kabinie napiera na okno z siłą ok. **400 kg**. Trzyma je szyba \
                 zewnętrzna. Gdyby pękła, obciążenie przejmie środkowa.\n\n\
                 Okno wkłada się od środka, więc ciśnienie samo dociska je do **ramy** kadłuba. Ta rama, kuta z jednego \
                 kawałka metalu i nitowana, wzmacnia osłabione otworem poszycie.",
            )
            .focus(Part::Cabin)
            .inside()
            .plane(|p| {
                p.win_open = 1.0;
                p.shade = 0.0;
            })
            .ctl(Ctl::Toggle { field: Field::WinOpen, label: "Rozłożone okno" }),
            Tab::new(
                "Okna z zewnątrz",
                view([-9.75, 0.95, 3.35], [-8.75, 0.58, 1.95]),
                "Okna mają **zaokrąglone narożniki**. W ostrym rogu naprężenia się skupiają i z czasem rośnie tam \
                 pęknięcie. Lotnictwo przekonało się o tym w latach 50., gdy rozpadły się w locie dwa samoloty Comet.\n\n\
                 Szyby leżą równo z poszyciem, żeby nie zaburzać opływu powietrza. Wokół każdej jest cienka metalowa \
                 **ramka** i gumowa **uszczelka**.\n\n\
                 Okna stoją co ok. **53 cm**, tyle co wręgi, czyli żebra kadłuba. Rzędy foteli linia rozstawia po \
                 swojemu, dlatego nie każdy pasażer ma okno dokładnie obok siebie.",
            )
            .focus(Part::Fuselage),
            Tab::new(
                "Wyjścia nad skrzydłem",
                view([-3.30, 1.02, -0.15], [-3.86, 0.52, -1.80]),
                "W środku kabiny, po obu stronach, są po dwa małe **wyjścia nad skrzydłem**. Zwykle są zamknięte \
                 i wyglądają jak ściana z oknem.\n\n\
                 W razie ewakuacji pasażer zdejmuje **pokrywę** u góry i ciągnie za ukrytą pod nią klamkę. Potem \
                 chwyta klapę także za dolny **uchwyt** i wyrzuca ją na zewnątrz. Waży ok. 15 kg. Na skrzydle \
                 napełnia się zjeżdżalnia.\n\n\
                 Dlatego przy tych rzędach jest więcej miejsca na nogi, a siedzieć tu mogą tylko osoby, które \
                 poradzą sobie z otwarciem.",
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
                "Stanowisko załogi",
                view([-11.9, 0.98, -0.10], [-13.3, 0.80, 1.07]),
                "Przy drzwiach załoga ma własne, składane **siedzenia**. Gdy ktoś wstaje, siedzisko samo się podnosi \
                 i nie blokuje drogi do wyjścia. **Szelki** trzymają ramiona, bo przy hamowaniu stewardesa albo \
                 steward musi być cały i gotowy do ewakuacji.\n\n\
                 Wyżej jest **panel kabiny**. Ustawia się na nim światła i temperaturę, a także sprawdza drzwi \
                 i zapas wody.\n\n\
                 Przez **słuchawkę** załoga rozmawia z pilotami i mówi do pasażerów. Zasłona oddziela tę część \
                 od foteli, ale przy starcie i lądowaniu musi być **zsunięta i związana**.",
            )
            .focus(Part::Cabin)
            .inside(),
            Tab::new(
                "Kuchnia z bliska",
                view([10.72, 1.15, 0.30], [12.3, 0.75, -0.50]),
                "To tylna kuchnia, największa w samolocie. Na dole stoją **wózki** z jedzeniem i napojami. Pełny \
                 waży nawet 100 kg, więc trzymają go hamulec i **czerwone blokady** u góry.\n\n\
                 Nad blatem są **ekspresy** do kawy i czajniki oraz **piekarniki**, które tylko podgrzewają gotowe \
                 posiłki. Mikrofalówek i palników tu nie ma.\n\n\
                 Wyżej są **skrzynki** na zapasy. Mają jeden wymiar na całym świecie, więc pasują do wielu \
                 samolotów, a firma cateringowa wymienia je razem z zawartością.",
            )
            .focus(Part::Cabin)
            .inside(),
            Tab::new(
                "Toaleta",
                view([10.95, 1.32, 0.36], [10.55, 0.54, -0.95]),
                "Toaleta ma niecały metr szerokości, a mieści muszlę, **umywalkę**, lustro i kosz.\n\n\
                 Spłukuje prawie bez wody. Po naciśnięciu **przycisku** otwiera się zawór, a **podciśnienie** \
                 wciąga wszystko do zbiornika z tyłu samolotu. Stąd ten nagły, głośny dźwięk.\n\n\
                 W suficie jest czujnik dymu, a kosz ma własną gaśnicę. Na drzwiach jest popielniczka, choć palić \
                 nie wolno: gdyby ktoś jednak zapalił, musi mieć gdzie bezpiecznie zgasić papierosa.",
            )
            .focus(Part::Cabin)
            .inside()
            .plane(|p| p.cabin_open = 1.0)
            .ctl(Ctl::Toggle { field: Field::CabinOpen, label: "Otwarte drzwi" }),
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

/// Przebieg w kokpicie (ND, ECAM, FCU): kamera podjeżdża do tego, czego pilot dotyka, a potem do ekranu.
fn ck_lab(title: &'static str, m: CkMode, text: &'static str) -> Tab {
    let (_, eye, target) = crate::ck::shot(m, 0.0);
    let t = Tab::new(title, View { eye, target, inside: true, wide: 0.0 }, text).focus(Part::Cockpit).tl(TlMode::Ck(m));
    if crate::ck::flight(m) {
        t.plane(|p| {
            p.air = 1.0;
            p.run = 1.0;
            p.thrust = 0.6;
            p.gear_up = 1.0;
        })
    } else {
        t.plane(|p| p.apu = 1.0)
    }
}

fn cockpit() -> Module {
    Module {
        id: "kokpit",
        title: "Kokpit",
        summary: "Sześć ekranów, sidesticki, pedestał z dźwigniami i panel górny – miejsce pracy dwóch pilotów",
        icon: icon::STEERING_WHEEL,
        part: Some(Part::Cockpit),
        elements: vec![
            el("Panel główny", "Sześć jednakowych ekranów: przed każdym pilotem PFD i ND, pośrodku dwa ekrany ECAM o silnikach i systemach.", [-16.3, 0.3, 0.5]),
            el("Osłona z FCU", "Daszek nad ekranami chroni je przed słońcem. Na nim panel autopilota (FCU): pokrętła prędkości, kursu, wysokości i wznoszenia.", [-16.15, 0.62, 0.0]),
            el("Pedestał", "Konsola między fotelami: komputery nawigacyjne (MCDU), dźwignie, radia.", [-15.50, -0.10, 0.0]),
            el("Dźwignie ciągu", "Dwie dźwignie z zatrzaskami CL, FLX/MCT i TOGA. Do tyłu – odwracacz ciągu. Czerwony przycisk z boku wyłącza automat ciągu.", [-15.79, 0.09, 0.0]),
            el("Koła trymera", "Dwa czarno-białe koła po bokach dźwigni ciągu przestawiają statecznik poziomy. W locie kręci nimi komputer, a pilot może je obrócić ręką.", [-15.76, 0.0, 0.09]),
            el("Dźwignia klap", "Pięć położeń: 0, 1, 2, 3 i FULL. Wysuwa klapy z tyłu skrzydła i sloty z przodu, żeby samolot mógł lecieć wolniej.", [-15.586, -0.02, -0.08]),
            el("Panel górny", "Przełączniki systemów: paliwo, prąd, hydraulika, klimatyzacja, światła. Zgaszony przycisk znaczy: wszystko w porządku.", [-15.4, 1.2, 0.0]),
            el("Sidestick", "Mały drążek z boku fotela zamiast wolantu. Ruch sidesticka trafia do komputerów sterowania lotem.", [-15.9, 0.27, 0.87]),
            el("Fotel kapitana", "Kapitan siedzi po lewej, pierwszy oficer po prawej. Fotele przesuwają się elektrycznie.", [-14.95, 0.55, 0.77]),
        ],
        tabs: vec![
            Tab::new(
                "Kokpit A320",
                view([-14.45, 1.0, 0.0], [-16.1, 0.2, 0.0]),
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
                view([-14.8, 0.66, 0.0], [-16.3, 0.24, 0.0]),
                "Przed każdym pilotem są dwa ekrany: **PFD** (najważniejsze przyrządy lotu) i **ND** (mapa \
                 z trasą). Pośrodku dwa ekrany **ECAM**: górny (E/WD) pokazuje silniki, klapy i ostrzeżenia, \
                 dolny (SD) – wybrany system, tu podwozie i hamulce.\n\n\
                 Ekrany są jednakowe – gdy jeden się zepsuje, jego obraz przechodzi na sąsiedni.",
            )
            .focus(Part::Cockpit)
            .inside(),
            Tab::new(
                "PFD – przyrządy lotu",
                view([-15.67, 0.445, 0.552], [-16.231, 0.282, 0.552]),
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
            ck_lab(
                "ND – mapa trasy",
                CkMode::Nd,
                "**ND** (Navigation Display) to mapa widziana z góry, po jednej dla każdego pilota. Pokazuje \
                 zaplanowaną **trasę**, jej punkty i to, co jest w pobliżu: lotniska, burze, inne samoloty.\n\n\
                 Pilot wybiera **zasięg** i **tryb** mapy pokrętłami na panelu EFIS, nad swoimi ekranami. \
                 Lot jest tu przyspieszony ok. 6 razy.",
            ),
            ck_lab(
                "ECAM – uruchamianie silników",
                CkMode::Start,
                "**ECAM** to dwa ekrany pośrodku. Górny zawsze pokazuje silniki: **N1** (obroty wentylatora), \
                 **EGT** (temperatura spalin), **N2** (obroty rdzenia) i **FF** (zużycie paliwa). Dolny pokazuje \
                 jeden wybrany system.\n\n\
                 Najlepiej widać to przy **uruchamianiu silników**. Zwykle jako pierwszy rusza silnik 2, czyli prawy.",
            ),
            ck_lab(
                "ECAM – pożar silnika",
                CkMode::Fire,
                "Gdy coś się psuje, ECAM mówi nie tylko **co**, ale też **co zrobić**. Pod czerwonym tytułem wyświetla \
                 niebieską listę czynności, a wykonane punkty same z niej znikają.\n\n\
                 Pożar silnika zdarza się bardzo rzadko, ale każda załoga ćwiczy go w symulatorze. Jeden pilot \
                 prowadzi samolot, drugi czyta listę i wykonuje czynności.",
            ),
            Tab::new(
                "Sidestick i pedały",
                view([-15.38, 0.72, 0.42], [-15.9, 0.18, 0.86]),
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
            ck_lab(
                "FCU – panel autopilota",
                CkMode::Fcu,
                "Na osłonie nad ekranami jest **FCU**, panel autopilota. Ma cztery pokrętła: **prędkość** (SPD), \
                 **kurs** (HDG), **wysokość** (ALT) i **prędkość pionowa** (V/S). Pośrodku są przyciski dwóch \
                 autopilotów, **AP1** i **AP2**, a pod nimi **A/THR**, automat ciągu.\n\n\
                 Zasada jest prosta: **pociągnij** pokrętło – samolot słucha pilota, **wciśnij** – słucha komputera \
                 z planem lotu.",
            ),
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

/* ------------------------------------------------------------------ skrzydło */

const FLAP_STEPS: &[(&str, f32)] = &[("0", 0.0), ("1", 0.2), ("1+F", 0.4), ("2", 0.6), ("3", 0.8), ("FULL", 1.0)];

const SPOILER_USE: &[(&str, f32)] = &[("hamulce w locie", 0.0), ("po przyziemieniu", 1.0), ("pomoc lotkom", 2.0)];
const VORTEX_CAM: &[(&str, f32)] = &[("z tyłu", 0.0), ("z boku", 1.0), ("z góry", 2.0), ("końcówka skrzydła", 3.0)];
const PROFILE_CMP: &[(&str, f32)] = &[("bez porównania", 0.0), ("NACA 0012 – symetryczny", 1.0), ("NACA 2412 – lekko wygięty", 2.0), ("NACA 4412 – mocno wygięty", 3.0), ("NACA 6409 – cienki, wygięty", 4.0)];
const FLOW_VIEW: &[(&str, f32)] = &[("smugi (tory cząstek)", 0.0), ("linie czasu", 1.0)];
const DIM: &[(&str, f32)] = &[("2D – przekrój", 0.0), ("3D – kawałek skrzydła", 1.0)];

/// W powietrzu, podwozie schowane.
fn flying(p: &mut crate::model::a320::PlaneState) {
    p.air = 1.0;
    p.gear_up = 1.0;
    p.run = 1.0;
    p.thrust = 0.5;
}

/// Zakładka na cienkim plastrze lewego skrzydła: kamera z boku, od końca skrzydła, lekko z góry.
fn slice_tab(title: &'static str, text: &'static str, mode: TlMode, alpha: f32) -> Tab {
    let (eye, target) = crate::tl::view_of(mode, 0).unwrap_or_default();
    Tab::new(title, view(eye.to_array(), target.to_array()), text).focus(Part::Wing).plane(flying).tl(mode).e(EP::WAlpha, alpha)
}

/// Przełącznik widoku zakładek plastra: cienki przekrój albo większy kawałek skrzydła z silnikiem.
fn dim() -> Ctl {
    Ctl::Choice { field: Field::E(EP::WDim), label: "Widok", options: DIM }
}

fn wing() -> Module {
    Module {
        id: "skrzydlo",
        title: "Skrzydło",
        summary: "Profil i opływ skrzydła, ciśnienie, siła nośna i jej wzór, przeciągnięcie, klapy i sloty w przekroju, spoilery, lotki, zakręt i wiry brzegowe",
        icon: icon::AIRPLANE_TILT,
        part: Some(Part::Wing),
        elements: vec![
            el("Sloty", "Wąskie listwy na przedniej krawędzi. Wysuwają się do przodu i w dół, żeby powietrze nie odrywało się od skrzydła przy małej prędkości.", [-2.05, -0.62, 9.9]),
            el("Prowadnica slotu", "Zakrzywiona szyna, po której slot wyjeżdża. Obraca ją koło zębate na wspólnym wale. Koniec szyny chowa się w niebieskiej, szczelnej osłonie, żeby nie dotykał paliwa.", [-0.72, 0.04, 8.0]),
            el("Dźwigar przedni", "Długa belka przez całe skrzydło. Razem z tylną przenosi siłę nośną na kadłub.", [1.55, 0.28, 12.6]),
            el("Dźwigar tylny", "Druga główna belka. Za nią są już tylko klapy, spoilery, lotki i ich napęd.", [1.62, 0.02, 9.2]),
            el("Żebra", "27 poprzecznych ścianek. Trzymają kształt skrzydła. Przez otwory przepływa paliwo i przechodzą rury, a w czasie przeglądu zagląda tamtędy mechanik.", [-0.55, 0.02, 6.6]),
            el("Podłużnice", "Listwy wzdłuż skrzydła, przymocowane do blachy. Dzięki nim cienkie poszycie się nie wygina.", [0.98, -0.02, 10.2]),
            el("Zbiornik paliwa", "Osobnego zbiornika nie ma: paliwo wypełnia wnętrze skrzydła między dźwigarami. Wszystkie łączenia są uszczelnione.", [-1.1, -0.35, 4.3]),
            el("Pompy paliwa", "Dwie pompy przy kadłubie, w najniższym miejscu zbiornika. Tłoczą paliwo grubą rurą do silnika.", [-1.9, -0.85, 2.25]),
            el("Komora odpowietrzająca", "Pusta komora przy końcu skrzydła. Wpuszcza powietrze w miejsce zużytego paliwa i zbiera paliwo, które przelało się w zakręcie.", [3.0, 0.22, 15.4]),
            el("Spoilery", "Pięć płyt na górze każdego skrzydła. Podniesione psują opływ: hamują w powietrzu, pomagają lotkom, a po przyziemieniu dociskają samolot do pasa.", [1.95, 0.42, 10.3]),
            el("Siłownik spoilera", "Tłok poruszany olejem pod ciśnieniem. Podnosi płytę w ułamku sekundy.", [1.05, -0.12, 7.25]),
            el("Klapy", "Duże płyty na tylnej krawędzi. Jadą do tyłu i w dół – skrzydło robi się większe i bardziej wygięte, więc niesie przy mniejszej prędkości.", [2.75, -0.75, 7.6]),
            el("Prowadnica klapy", "Mocna belka z szyną, ukryta w wystającej pod skrzydłem owiewce. Po szynie jedzie wózek, który niesie klapę.", [0.95, -0.72, 8.3]),
            el("Napęd klap", "Długi wał wzdłuż skrzydła kręci przekładniami przy prowadnicach. Każda przekładnia obraca korbę, a korba wypycha klapę do tyłu.", [0.45, -0.42, 9.6]),
            el("Lotki", "Ruchome końcówki tylnej krawędzi. Jedna idzie w górę, druga w dół – samolot się przechyla.", [3.35, 0.06, 14.5]),
            el("Siłowniki lotki", "Dwa tłoki poruszane olejem. Jeden pracuje, drugi czeka w rezerwie.", [2.35, 0.1, 13.95]),
            el("Wingtip fence", "Mała płetwa na końcu skrzydła, w górę i w dół. Osłabia wir na końcówce, więc samolot spala trochę mniej paliwa.", [3.4, 0.7, 17.0]),
        ],
        tabs: vec![
            Tab::new(
                "Skrzydło A320",
                view([-8.0, 9.0, 19.5], [0.9, -0.4, 9.2]),
                "Skrzydło A320 ma **34,1 m** rozpiętości i ponad **122 m²** powierzchni. Jest skośne – odchylone do tyłu \
                 o 25° – bo takie skrzydło dobrze znosi lot z prędkością blisko 830 km/h.\n\n\
                 W środku jest puste i mocne jak pudełko: dwie długie belki (**dźwigary**), między nimi **27 żeber**, \
                 a wzdłuż blachy – podłużnice. To pudełko jest zarazem **zbiornikiem paliwa**.\n\n\
                 Przed nim i za nim są ruchome części. **Sloty** i **klapy** powiększają skrzydło przy starcie \
                 i lądowaniu, gdy samolot leci dwa razy wolniej niż w przelocie. **Spoilery** psują siłę nośną po \
                 przyziemieniu.\n\n\
                 Lewe skrzydło ma zdjęte górne poszycie. Załóż je z powrotem przełącznikiem poniżej i zobacz, jak \
                 mechanizmy chowają się w środku.",
            )
            .focus(Part::Wing)
            .plane(|p| {
                p.wing_open = 1.0;
                p.flaps = 1.0;
                p.spoilers = 1.0;
            })
            .ctl(Ctl::Toggle { field: Field::WingOpen, label: "Zdjęte poszycie" })
            .ctl(Ctl::Toggle { field: Field::WingFuel, label: "Paliwo w zbiorniku" })
            .ctl(Ctl::Steps { field: Field::Flaps, label: "Klapy i sloty", options: FLAP_STEPS })
            .ctl(Ctl::Slider { field: Field::Spoilers, label: "Spoilery", min: 0.0, max: 1.0, unit: "°", scale: 50.0 })
            .ctl(Ctl::Slider { field: Field::Roll, label: "Lotki", min: -1.0, max: 1.0, unit: "°", scale: 25.0 }),
            Tab::new(
                "Paliwo w środku skrzydła",
                view([-6.0, 7.5, 14.5], [0.0, -0.4, 7.0]),
                "Skrzydło nie ma w środku żadnego worka ani beczki. Paliwo wlewa się wprost między blachy, a wszystkie \
                 łączenia są zalane masą uszczelniającą. W obu skrzydłach mieści się ok. **15,6 tys. litrów**, a reszta \
                 w zbiorniku środkowym w kadłubie.\n\n\
                 Pełne żebra dzielą skrzydło na komory. **Wewnętrzna** jest przy kadłubie, **zewnętrzna** dalej. \
                 Paliwo w zewnętrznej zostaje najdłużej: jego ciężar ciągnie skrzydło w dół, gdy siła nośna wygina \
                 je w górę, więc nasada mniej się męczy.\n\n\
                 Przy samym końcu jest **komora odpowietrzająca**. Bez niej w opróżnianym zbiorniku powstałoby \
                 podciśnienie i pompy przestałyby podawać paliwo.",
            )
            .focus(Part::Wing)
            .plane(|p| {
                p.wing_open = 1.0;
                p.wing_fuel = true;
            })
            .ctl(Ctl::Toggle { field: Field::WingFuel, label: "Paliwo w zbiorniku" })
            .ctl(Ctl::Toggle { field: Field::WingOpen, label: "Zdjęte poszycie" }),
            Tab::new(
                "Skąd się bierze siła nośna",
                {
                    // z przodu i z boku (przed końcówką skrzydła), na strugi przy stacji 13 m
                    let c = crate::model::a320::wing_chord(13.0, 0.5);
                    view([c.x - 8.0, c.y + 1.2, c.z + 11.0], [c.x + 0.8, c.y - 0.3, c.z])
                },
                "Przekrój skrzydła – **profil** – jest zaokrąglony z przodu, ostry z tyłu i lekko wygięty. Skrzydło \
                 ustawione jest pod niewielkim kątem do nadlatującego powietrza, więc kieruje strumień powietrza \
                 **w dół**.\n\n\
                 Skoro skrzydło pcha powietrze w dół, powietrze pcha skrzydło w górę – to właśnie **siła nośna**. Nad \
                 skrzydłem powietrze płynie szybciej i ma niższe ciśnienie, pod nim – wolniej i wyższe. Ta różnica \
                 ciśnień na całej powierzchni ok. **122 m²** utrzymuje w powietrzu nawet 78 ton.\n\n\
                 Na modelu widać strugi powietrza przy końcu skrzydła: **niebieskie** nad skrzydłem płyną szybciej, \
                 **pomarańczowe** pod nim – wolniej. Za skrzydłem cały strumień odchyla się w dół.\n\n\
                 Siła nośna rośnie z kwadratem prędkości: dwa razy szybciej – cztery razy więcej siły. Dlatego przy \
                 wolnym locie potrzebna jest pomoc klap i slotów.",
            )
            .focus(Part::Wing)
            .plane(flying)
            .flow(),
            slice_tab(
                "Budowa profilu",
                "Samolot „wyciął się” do cienkiego plasterka lewego skrzydła – patrzymy na jego **profil**, czyli \
                 przekrój. Przód profilu – **krawędź natarcia** – jest zaokrąglony, a tył – **krawędź spływu** – ostry. \
                 Prosty odcinek od przodu do tyłu to **cięciwa**.\n\n\
                 Profil jest lekko **wygięty**, jak łuk. Od wygięcia i grubości zależy, jak mocno skrzydło niesie \
                 samolot i ile stawia oporu. Skrzydła odrzutowców pasażerskich mają profil dość płaski z wierzchu, \
                 z wybrzuszeniem od spodu przy tylnej krawędzi – dobry do lotu z prędkością bliską prędkości dźwięku.\n\n\
                 Najważniejszy kąt w lotnictwie to **kąt natarcia α** – kąt między cięciwą a kierunkiem, z którego \
                 napływa powietrze. Przesuń suwak: samolot unosi nos, a powietrze dalej płynie poziomo – kąt natarcia \
                 rośnie.\n\n\
                 Wybierz profil do porównania: na przekrój A320 nałoży się kontur klasycznego profilu **NACA** o tej \
                 samej cięciwie. Cyfry w nazwie kodują jego wymiary – np. w NACA 2412 wygięcie to 2% cięciwy, leży \
                 w 40% jej długości, a grubość to 12%.",
                TlMode::Profile,
                5.0,
            )
            .ctl(Ctl::Slider { field: Field::E(EP::WAlpha), label: "Kąt natarcia α", min: -5.0, max: 20.0, unit: "°", scale: 1.0 })
            .ctl(Ctl::Choice { field: Field::E(EP::WProfile), label: "Porównaj z profilem", options: PROFILE_CMP })
            .ctl(Ctl::Toggle { field: Field::E(EP::WLabels), label: "Opisy" })
            .ctl(dim()),
            slice_tab(
                "Opływ skrzydła",
                "Wokół plasterka skrzydła płynie powietrze – jego ruch jest tu obliczony z modelu fizycznego. Nad \
                 skrzydłem powietrze przyspiesza i jego ciśnienie spada (kolor niebieski), a pod skrzydłem lekko \
                 zwalnia i ciśnienie rośnie (czerwony). Ta różnica ciśnień pcha skrzydło w górę.\n\n\
                 Wybierz **linie czasu**: drobinki powietrza wypuszczone w tej samej chwili przelatują nad skrzydłem \
                 **szybciej** niż pod nim i za skrzydłem już się nie spotykają. Popularne wyjaśnienie, że „górą i dołem \
                 powietrze musi dolecieć w tym samym czasie”, jest więc mitem.\n\n\
                 Za skrzydłem cały strumień powietrza jest skierowany **w dół**. Skrzydło spycha masę powietrza w dół, \
                 więc powietrze pcha skrzydło w górę – jak przy odrzucie. Różnica ciśnień i spychanie powietrza w dół \
                 to dwa opisy tego samego zjawiska.",
                TlMode::Flow,
                6.0,
            )
            .ctl(Ctl::Slider { field: Field::E(EP::WAlpha), label: "Kąt natarcia α", min: -6.0, max: 14.0, unit: "°", scale: 1.0 })
            .ctl(Ctl::Choice { field: Field::E(EP::WView), label: "Wizualizacja", options: FLOW_VIEW })
            .ctl(Ctl::Toggle { field: Field::E(EP::WPress), label: "Pole ciśnienia" })
            .ctl(dim()),
            slice_tab(
                "Rozkład ciśnienia",
                "Strzałki pokazują ciśnienie na każdym kawałku powierzchni skrzydła: **niebieskie** „ciągną” na \
                 zewnątrz (podciśnienie), **czerwone** naciskają (nadciśnienie).\n\n\
                 Najsilniejsze podciśnienie jest na górze skrzydła, tuż za przednią krawędzią – to ono daje większość \
                 siły nośnej. Skrzydło jest więc bardziej „zasysane” w górę z wierzchu niż pchane od spodu. Na wykresie \
                 w ramce pole między krzywą górną i dolną odpowiada sile nośnej.\n\n\
                 Zwiększ kąt natarcia: podciśnienie z przodu rośnie. Za nim powietrze musi „wspinać się pod górkę” – \
                 w stronę coraz wyższego ciśnienia przy tylnej krawędzi. Z tego bierze się przeciągnięcie (zobacz dalej).",
                TlMode::Pressure,
                6.0,
            )
            .ctl(Ctl::Slider { field: Field::E(EP::WAlpha), label: "Kąt natarcia α", min: -6.0, max: 14.0, unit: "°", scale: 1.0 })
            .ctl(dim()),
            Tab::new(
                "Wzór na siłę nośną",
                view([-8.0, 3.5, 46.0], [-1.0, 0.0, 0.0]),
                "**L = ½ · ρ · v² · S · CL**. Siła nośna (L) rośnie z gęstością powietrza (ρ), z **kwadratem** prędkości \
                 (v – dwa razy szybciej to cztery razy więcej siły), z powierzchnią skrzydeł (S – w A320 to 122,6 m²) \
                 i ze współczynnikiem CL. W nim kryje się kształt profilu i kąt natarcia.\n\n\
                 W locie poziomym siła nośna równoważy ciężar samolotu (Q). Zmień wysokość: wyżej powietrze jest \
                 rzadsze, więc żeby utrzymać się w powietrzu, trzeba lecieć szybciej albo zwiększyć kąt natarcia. Gdy \
                 siła nośna jest większa od ciężaru, samolot się wznosi, a gdy mniejsza – opada.\n\n\
                 Dlatego A320 na wysokości 11 km leci ok. 830 km/h, a przy lądowaniu tylko ok. 250 km/h: przy ziemi \
                 powietrze jest gęstsze, samolot jest lżejszy o spalone paliwo, a wysunięte klapy powiększają skrzydło.",
            )
            .focus(Part::Wing)
            .plane(flying)
            .tl(TlMode::Lift)
            .ctl(Ctl::Slider { field: Field::E(EP::Vel), label: "Prędkość", min: 200.0, max: 900.0, unit: "km/h", scale: 1.0 })
            .ctl(Ctl::Slider { field: Field::E(EP::WHeight), label: "Wysokość", min: 0.0, max: 12000.0, unit: "m", scale: 1.0 })
            .ctl(Ctl::Slider { field: Field::E(EP::WCl), label: "Współczynnik CL", min: 0.1, max: 1.6, unit: "", scale: 1.0 })
            .ctl(Ctl::Slider { field: Field::E(EP::WMass), label: "Masa (% maks.)", min: 50.0, max: 100.0, unit: "%", scale: 1.0 }),
            slice_tab(
                "Kąt natarcia i przeciągnięcie",
                "Im większy kąt natarcia, tym większa siła nośna – na początku rośnie równo, stopień po stopniu. Ale \
                 powietrze nad skrzydłem musi płynąć „pod górkę”: od niskiego ciśnienia z przodu do wyższego przy \
                 tylnej krawędzi.\n\n\
                 Przy dużym kącie natarcia cienka warstwa powietrza tuż przy skrzydle traci rozpęd i **odrywa się** od \
                 powierzchni – najpierw przy tylnej krawędzi, potem coraz bliżej przodu. Za skrzydłem powstają wiry.\n\n\
                 Po przekroczeniu **kąta krytycznego** (ok. 15°) siła nośna gwałtownie spada, a opór rośnie – to \
                 **przeciągnięcie**. Ważne: zależy ono od kąta natarcia, a nie od prędkości. Samolot może przeciągnąć \
                 przy każdej prędkości, jeśli kąt będzie za duży – dlatego komputery A320 na to nie pozwalają \
                 (ochrona kąta natarcia).",
                TlMode::Stall,
                5.0,
            )
            .ctl(Ctl::Slider { field: Field::E(EP::WAlpha), label: "Kąt natarcia α", min: -4.0, max: 22.0, unit: "°", scale: 1.0 })
            .ctl(dim()),
            Tab::new(
                "Klapy i sloty",
                view([9.0, 1.4, 12.5], [1.2, -0.6, 8.0]),
                "Pilot ustawia jedną dźwignię na pedestale, a komputery wysuwają **sloty** z przodu i **klapy** z tyłu \
                 skrzydła. Klapy Fowlera najpierw jadą do tyłu – skrzydło robi się większe – a potem wychylają się \
                 w dół i mocniej wyginają skrzydło.\n\n\
                 Do startu wystarcza położenie **1+F** albo **2**, do lądowania **3** albo **FULL**. Więcej klap to \
                 więcej siły nośnej, ale też większy opór – dlatego po starcie chowa się je krok po kroku.",
            )
            .focus(Part::Wing)
            .ctl(Ctl::Steps { field: Field::Flaps, label: "Dźwignia klap", options: FLAP_STEPS })
            .ctl(play("Klapy po kolei", Anim::FlapsSequence)),
            Tab::new(
                "Mechanizm klap",
                view([3.6, -2.35, 11.6], [0.85, -0.62, 8.45]),
                "Pod skrzydłem wystają podłużne **owiewki**. Tu są zdjęte, żeby było widać, co chowają: **prowadnicę** \
                 klapy, czyli mocną belkę z szyną.\n\n\
                 Klapy nie poruszają osobne siłowniki, tylko jeden wspólny napęd. Dwa silniki hydrauliczne we wnęce \
                 podwozia kręcą **wałem**, który biegnie wzdłuż obu skrzydeł. Dzięki temu lewe i prawe klapy wysuwają \
                 się równo. Przy każdej prowadnicy **przekładnia** zamienia szybki obrót wału na powolny, mocny ruch \
                 **korby**.\n\n\
                 Korba pcha klapę, a klapa jedzie na **wózku** po pochyłej szynie. Najpierw cofa się prawie bez \
                 wychylenia, a dopiero potem coraz mocniej opada – do **35°** w położeniu FULL. Tył owiewki opada \
                 razem z nią, bo ciągnie go niebieska **dźwignia**.\n\n\
                 Gdyby wał pękł, klapy na jednym skrzydle mogłyby zostać w tyle i samolot by się przechylił. Dlatego \
                 na końcu wału jest **hamulec**: komputer porównuje obie strony i w razie różnicy zatrzymuje całość.\n\n\
                 Zmieniaj położenie dźwigni i patrz, jak kręci się korba. Potem załóż owiewki z powrotem.",
            )
            .focus(Part::Wing)
            .plane(|p| {
                p.flap_open = 1.0;
                p.flaps = 0.8;
            })
            .ctl(Ctl::Steps { field: Field::Flaps, label: "Dźwignia klap", options: FLAP_STEPS })
            .ctl(Ctl::Toggle { field: Field::FlapOpen, label: "Zdjęte owiewki" })
            .ctl(play("Klapy po kolei", Anim::FlapsSequence)),
            slice_tab(
                "Klapy i sloty w przekroju",
                "Wracamy do plasterka skrzydła – tym razem z prawdziwą mechanizacją. Wybierz konfigurację: **slot** na \
                 przedniej krawędzi wysuwa się do przodu i w dół, a **klapa** z tyłu wychodzi do tyłu i w dół. Skrzydło \
                 robi się większe i mocniej wygięte.\n\n\
                 Między slotem a skrzydłem otwiera się wąska **szczelina**. Płynie przez nią szybki strumień powietrza \
                 spod skrzydła (żółte smugi) i „zdmuchuje” na górną powierzchnię zmęczoną, zwolnioną warstwę powietrza – \
                 dzięki temu powietrze trzyma się skrzydła nawet przy dużym kącie natarcia. To samo dzieje się \
                 w szczelinie przed klapą. W zagłębieniu za slotem kręci się mały wir (pomarańczowy).\n\n\
                 Niebieskie smugi pokazują, jak cały strumień coraz mocniej skręca w dół – skrzydło spycha więcej \
                 powietrza, więc niesie więcej. Na wykresie w ramce widać, że każda konfiguracja przesuwa krzywą siły \
                 nośnej w górę, a **prędkość przeciągnięcia** przy lądowaniu spada o kilkadziesiąt km/h. Wartości są \
                 przybliżone.\n\n\
                 Przełącz widok na **3D**: strumień przez szczelinę płynie tylko tam, gdzie na danym kawałku skrzydła \
                 jest slot albo klapa – za silnikiem, na pylonie, slotu nie ma.",
                TlMode::Flaps,
                3.0,
            )
            .ctl(Ctl::Choice { field: Field::E(EP::WCfg), label: "Konfiguracja", options: crate::wl::CONFIG_OPTS })
            .ctl(dim()),
            Tab::new(
                "Spoilery",
                view([22.0, 17.0, 9.0], [1.0, -0.5, 8.0]),
                "**Spoilery** to płyty na górze skrzydła, tuż przed klapami – A320 ma ich pięć na każdym skrzydle. \
                 Schowane są gładką częścią skrzydła. Podniesione psują przepływ powietrza za sobą: **zmniejszają \
                 siłę nośną** i **zwiększają opór** – odwrotnie niż klapy.\n\n\
                 Mają trzy zadania. W locie działają jak **hamulce**. Po przyziemieniu **„gaszą” siłę nośną**, żeby \
                 koła mocno docisnęły pas i hamulce działały skutecznie. A przy przechylaniu **pomagają lotkom** – \
                 podnoszą się tylko na skrzydle, które ma opaść.\n\n\
                 Przełączaj zastosowania i patrz, które płyty się podnoszą i jak wysoko. Wychylenia są przybliżone.",
            )
            .focus(Part::Wing)
            .plane(|p| p.run = 1.0)
            .tl(TlMode::Spoiler)
            .ctl(Ctl::Choice { field: Field::E(EP::WUse), label: "Zastosowanie", options: SPOILER_USE }),
            Tab::new(
                "Napęd lotek",
                view([5.6, 2.3, 15.9], [2.65, 0.05, 14.35]),
                "Lotkę porusza **siłownik**: tłok pchany olejem pod ciśnieniem 200 razy większym niż w powietrzu wokół nas. \
                 Na każdej lotce są dwa. Jeden pracuje, drugi czeka w rezerwie i tłumi drgania. Biorą olej z dwóch \
                 różnych układów – zielonego i niebieskiego.\n\n\
                 Pilot nie ciągnie za żadną linkę. Komputer wysyła sygnał do zaworu na siłowniku, a zawór wpuszcza olej \
                 z jednej albo z drugiej strony tłoka.",
            )
            .focus(Part::Wing)
            .plane(|p| {
                p.ctrl_open = true;
                p.roll = 0.6;
            })
            .ctl(Ctl::Slider { field: Field::Roll, label: "Lotki", min: -1.0, max: 1.0, unit: "°", scale: 25.0 })
            .ctl(Ctl::Toggle { field: Field::CtrlOpen, label: "Zdjęte osłony siłowników" }),
            Tab::new(
                "Lotki i przechylanie",
                view([40.0, 6.0, 13.0], [0.0, -0.5, 0.0]),
                "**Lotki** to wąskie klapki przy końcach skrzydeł. Pracują na zmianę: gdy lewa idzie w dół, prawa \
                 idzie w górę. Skrzydło z lotką opuszczoną dostaje więcej siły nośnej i unosi się, drugie opada – \
                 samolot się **przechyla**. Zielone strzałki pokazują, jak siła nośna rozkłada się między skrzydła, \
                 a smugi – jak powietrze za opuszczoną lotką schodzi mocniej w dół.\n\n\
                 Przesuń sidestick w bok. W A320 sidestick nie ustawia lotek wprost – mówi komputerowi, **jak szybko** \
                 samolot ma się przechylać (najwyżej ok. 15° na sekundę). Gdy przechylenie jest takie, jak chcesz, \
                 puszczasz sidestick: lotki wracają prawie do zera, a samolot **trzyma przechylenie** i dalej skręca. \
                 Wyprowadzenie z zakrętu to sidestick w drugą stronę.\n\n\
                 Komputer pilnuje granic: puszczony sidestick przy przechyleniu większym niż **33°** – samolot sam \
                 wraca do 33°; więcej niż **67°** nie da się przechylić. Lotkom pomagają spoilery 2–5 na skrzydle, \
                 które ma opaść.",
            )
            .focus(Part::Wing)
            .plane(flying)
            .tl(TlMode::Roll)
            .ctl(Ctl::Slider { field: Field::E(EP::WStick), label: "Sidestick w bok (w prawo +)", min: -1.0, max: 1.0, unit: "%", scale: 100.0 }),
            Tab::new(
                "Siły w zakręcie",
                view([48.0, 2.5, 0.0], [0.0, -4.0, 0.0]),
                "Samolot nie skręca sterem kierunku jak łódka – **przechyla się**, jak rowerzysta na zakręcie. Siła \
                 nośna jest prostopadła do skrzydeł, więc przechyla się razem z samolotem. Jej **pionowa** część dalej \
                 niesie samolot, a **pozioma** ciągnie go w bok i zakrzywia jego tor. Ster kierunku tylko pilnuje, żeby \
                 samolot nie „ślizgał się” na bok.\n\n\
                 Pionowa część musi dalej równoważyć ciężar, więc cała siła nośna musi wzrosnąć: **n = 1 / cos φ** \
                 (φ – kąt przechylenia). Przy przechyleniu 30° skrzydła niosą 1,15 ciężaru samolotu, przy 60° – dwa razy \
                 więcej. Pasażerowie prawie tego nie zauważają: w dobrze wykonanym zakręcie wszystko jest dociskane \
                 prosto do podłogi, tylko mocniej.\n\n\
                 W zakręcie rośnie też prędkość przeciągnięcia, a promień zakrętu to r = v² / (g · tg φ): im szybciej, \
                 tym szerszy łuk. Samoloty pasażerskie przechylają się zwykle najwyżej o 25°. W A320 komputery same \
                 cofają przechylenie do 33°, gdy pilot puści sidestick, i nie pozwalają przekroczyć 67°.",
            )
            .focus(Part::Wing)
            .plane(flying)
            .tl(TlMode::Turn)
            .e(EP::Vel, 450.0)
            .ctl(Ctl::Slider { field: Field::E(EP::WBank), label: "Przechylenie φ", min: 0.0, max: 70.0, unit: "°", scale: 1.0 })
            .ctl(Ctl::Slider { field: Field::E(EP::Vel), label: "Prędkość", min: 250.0, max: 900.0, unit: "km/h", scale: 1.0 }),
            Tab::new(
                "Wiry brzegowe i opór indukowany",
                view([62.0, 17.0, 46.0], [18.0, -1.5, 0.0]),
                "Pod skrzydłem ciśnienie jest wyższe niż nad nim. Dlatego pod skrzydłem powietrze ucieka lekko \
                 **w stronę końca skrzydła** (różowe smugi), a nad nim – **w stronę kadłuba** (niebieskie). Na samym \
                 końcu skrzydła powietrze przelewa się z dołu na górę (żółte) i zaczyna się kręcić.\n\n\
                 Za samolotem ten ruch zwija się w dwa **wiry**, po jednym za każdym skrzydłem. Między nimi powietrze \
                 opada w dół (niebieskie smugi), a po ich zewnętrznej stronie – unosi się.\n\n\
                 Bo powietrze za skrzydłem opada, siła nośna jest lekko pochylona do tyłu – i część jej hamuje samolot. \
                 To tzw. **opór indukowany** – cena za to, że skrzydło niesie samolot. Jest tym większy, im wolniej \
                 samolot leci, więc przy podejściu do lądowania to nawet ponad połowa całego oporu. Inżynierowie liczą \
                 go wzorem CDi = CL² / (π·e·λ): długie, smukłe skrzydła (duże λ) mają go mniej.\n\n\
                 Wiry utrzymują się 2–3 minuty, opadają i znosi je wiatr. Mały samolot, który w nie wleci, może zostać \
                 gwałtownie przechylony – dlatego kontrolerzy zachowują odstępy między samolotami. Mała płetwa na końcu \
                 skrzydła A320 – **wingtip fence** – trochę osłabia wir; nowsze A320 mają zamiast niej duże \
                 **sharklety**, które zmniejszają opór o ok. 4%.",
            )
            .focus(Part::Wing)
            .plane(flying)
            .tl(TlMode::Vortex)
            .e(EP::WCl, 1.2)
            .ctl(Ctl::Slider { field: Field::E(EP::WCl), label: "Współczynnik CL", min: 0.3, max: 1.6, unit: "", scale: 1.0 })
            .ctl(Ctl::Toggle { field: Field::E(EP::Fence), label: "Wingtip fence" })
            .ctl(Ctl::Toggle { field: Field::E(EP::WFollow), label: "Samolot w śladzie" })
            .ctl(Ctl::Choice { field: Field::E(EP::WCam), label: "Ujęcie", options: VORTEX_CAM }),
        ],
    }
}

/* ------------------------------------------------------------------ usterzenie */

fn tail() -> Module {
    Module {
        id: "usterzenie",
        title: "Usterzenie",
        summary: "Stateczniki i stery, fly-by-wire, odchylenie niekorzystne, równowaga momentów, podmuch, fugoida, wznios oraz masa i wyważenie",
        icon: icon::AIRPLANE_IN_FLIGHT,
        part: Some(Part::Tail),
        elements: vec![
            el("Statecznik pionowy", "Pionowa płetwa ogona, prawie 6 m wysokości. Trzyma samolot prosto jak lotki strzały.", [14.6, 4.4, 0.0]),
            el("Ster kierunku", "Tylna część statecznika pionowego. Pilot porusza nim pedałami – nos idzie w lewo albo w prawo.", [17.8, 5.0, 0.0]),
            el("Statecznik poziomy", "Małe skrzydełko z tyłu. Cały obraca się o kilka stopni (trym), żeby samolot leciał równo bez ciągłego trzymania sidesticka.", [16.0, 1.0, 3.0]),
            el("Stery wysokości", "Tylne części statecznika poziomego. Podnoszą i opuszczają nos samolotu.", [17.8, 1.05, 3.6]),
            el("Siłowniki steru kierunku", "Trzy siłowniki, każdy zasilany z innego układu hydraulicznego. Gdy jeden zawiedzie, zostają dwa.", [15.95, 3.65, 0.25]),
            el("Siłowniki steru wysokości", "Po dwa na każdy ster. Zwykle pracuje jeden, a drugi tylko tłumi drgania i czeka w rezerwie.", [16.95, 1.05, 1.85]),
            el("Odprowadzacze ładunków", "Cienkie pręciki na krawędzi. Oddają do powietrza elektryczność, która zbiera się na samolocie w locie i zakłóca radio.", [19.0, 6.5, 0.0]),
        ],
        tabs: vec![
            Tab::new(
                "Usterzenie A320",
                view([25.5, 7.2, 10.5], [16.2, 2.9, 0.6]),
                "Na końcu kadłuba jest **usterzenie**: pionowy i poziomy statecznik, każdy z ruchomym sterem. \
                 Stateczniki pilnują, żeby samolot leciał prosto i sam wracał do równego lotu, a stery go obracają.\n\n\
                 Statecznik pionowy A320 jest z kompozytu z włókna węglowego – lżejszy od aluminium. W A321 jest taki sam, \
                 a w krótszym A318 – wyższy, żeby wystarczył na krótkim kadłubie.\n\n\
                 Z lewej strony zdjęto osłony, więc widać **siłowniki** – tłoki poruszane olejem pod ciśnieniem. \
                 Kolorowa opaska pokazuje, z którego układu hydraulicznego bierze olej każdy z nich. Porusz sterami \
                 suwakami poniżej.",
            )
            .focus(Part::Tail)
            .plane(|p| p.ctrl_open = true)
            .ctl(Ctl::Toggle { field: Field::CtrlOpen, label: "Zdjęte osłony siłowników" })
            .ctl(Ctl::Slider { field: Field::Yaw, label: "Ster kierunku", min: -1.0, max: 1.0, unit: "°", scale: 25.0 })
            .ctl(Ctl::Slider { field: Field::Pitch, label: "Stery wysokości", min: -1.0, max: 1.0, unit: "°", scale: 25.0 })
            .ctl(Ctl::Slider { field: Field::Trim, label: "Trym", min: -1.0, max: 1.0, unit: "°", scale: 5.0 }),
            Tab::new(
                "Siłowniki steru kierunku",
                view([21.0, 4.3, 5.4], [16.3, 3.55, 0.1]),
                "Ster kierunku A320 jest wielki, a pędzące powietrze mocno go odpycha. Siłą nóg nikt by go nie ruszył. \
                 Robią to **trzy siłowniki** ukryte w stateczniku: tłok wysuwa się albo chowa i pcha ster.\n\n\
                 Każdy bierze olej z innego układu: zielonego, niebieskiego i żółtego. Pracują razem, ale do sterowania \
                 wystarczy jeden. Po awarii jednego układu pilot nadal ma ster.\n\n\
                 Przesuń suwak i popatrz, jak tłoczyska chodzą razem.",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.ctrl_open = true;
                p.yaw = 0.6;
            })
            .ctl(Ctl::Slider { field: Field::Yaw, label: "Ster kierunku", min: -1.0, max: 1.0, unit: "°", scale: 25.0 })
            .ctl(Ctl::Toggle { field: Field::CtrlOpen, label: "Zdjęte osłony siłowników" }),
            Tab::new(
                "Siłowniki steru wysokości",
                view([18.6, 3.0, 4.6], [16.7, 1.0, 1.9]),
                "Każdy ster wysokości ma **dwa siłowniki**. Na co dzień pracuje jeden, a drugi jest w rezerwie: \
                 przepuszcza olej i tylko tłumi drgania. Gdy pierwszy zawiedzie, komputer od razu przełącza na drugi.\n\n\
                 Stery siedzą na zawiasach, a ich przednia krawędź jest zaokrąglona. Dzięki temu przy wychyleniu \
                 nie robi się szeroka szczelina, przez którą uciekałoby powietrze.",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.ctrl_open = true;
                p.pitch = 0.5;
            })
            .ctl(Ctl::Slider { field: Field::Pitch, label: "Stery wysokości", min: -1.0, max: 1.0, unit: "°", scale: 25.0 })
            .ctl(Ctl::Toggle { field: Field::CtrlOpen, label: "Zdjęte osłony siłowników" }),
            Tab::new(
                "Śruba trymera",
                view([13.0, 1.75, 2.9], [14.35, 1.05, 0.0]),
                "Cały statecznik poziomy przestawia jedna długa **śruba**. Silniki u góry ją obracają, a nakrętka na \
                 przodzie statecznika jedzie po gwincie w górę albo w dół. Statecznik obraca się wtedy na zawiasach \
                 z tyłu.\n\n\
                 Śruba działa jak podnośnik do samochodu: silnik łatwo podnosi nią ciężar, ale ciężar sam jej nie \
                 obróci. Statecznik zostaje więc tam, gdzie go ustawiono.\n\n\
                 Przesuń suwak: śruba się kręci, a przód statecznika powoli jedzie.",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.ctrl_open = true;
                p.trim = 0.04;
            })
            .half_left()
            .ctl(Ctl::Slider { field: Field::Trim, label: "Trym", min: -1.0, max: 1.0, unit: "°", scale: 5.0 }),
            Tab::new(
                "Trym – statecznik poziomy",
                view([25.0, 1.6, 14.0], [16.4, 1.0, 2.0]),
                "Cały **statecznik poziomy** obraca się o kilka stopni na zawiasach z tyłu, a jego przód podnosi \
                 i opuszcza długa śruba. Kręci nią silnik hydrauliczny, a w kokpicie widać to na kółkach trymera przy dźwigniach ciągu.\n\n\
                 Gdy pasażerowie i paliwo przesuwają środek ciężkości, trym ustawia statecznik tak, żeby samolot \
                 leciał równo bez trzymania sidesticka. W A320 komputery robią to same przez cały lot.",
            )
            .focus(Part::Tail)
            .ctl(Ctl::Slider { field: Field::Trim, label: "Trym", min: -1.0, max: 1.0, unit: "°", scale: 5.0 }),
            Tab::new(
                "Ster wysokości",
                view([28.0, 5.0, 11.0], [17.2, 1.0, 3.0]),
                "Stery wysokości to tylne części statecznika poziomego. Pilot ciągnie **sidestick** do siebie – stery \
                 idą w górę, ogon w dół, a nos w górę. Od siebie – na odwrót.\n\n\
                 Oba stery wysokości poruszają się razem, każdy zasilany z dwóch układów hydraulicznych.",
            )
            .focus(Part::Tail)
            .ctl(Ctl::Slider { field: Field::Pitch, label: "Ster wysokości", min: -1.0, max: 1.0, unit: "°", scale: 25.0 }),
            Tab::new(
                "Ster kierunku",
                view([30.0, 7.0, -9.0], [16.5, 4.5, 0.0]),
                "Ster kierunku porusza się **pedałami**. Przy normalnym zakręcie prawie nie pracuje – samolot skręca \
                 przechylając się. Ster jest potrzebny przy bocznym wietrze na lądowaniu i gdy przestanie działać \
                 jeden silnik: drugi ciągnie wtedy samolot w bok, a ster to równoważy.",
            )
            .focus(Part::Tail)
            .ctl(Ctl::Slider { field: Field::Yaw, label: "Ster kierunku", min: -1.0, max: 1.0, unit: "°", scale: 25.0 }),
            Tab::new(
                "Fly-by-wire",
                view([-30.0, 14.0, 30.0], [2.0, 0.0, 0.0]),
                "A320 jako pierwszy samolot pasażerski nie ma linek ani drążków między pilotem a sterami. **Sidestick** \
                 wysyła sygnał do **siedmiu komputerów** sterowania lotem, a one wychylają lotki, spoilery i stery.\n\n\
                 Komputery pilnują granic: nie pozwolą przeciągnąć samolotu, przechylić go za mocno ani przekroczyć \
                 prędkości. Gdy pilot puści sidestick, samolot trzyma zadany kierunek i pochylenie.",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.air = 1.0;
                p.run = 1.0;
                p.gear_up = 1.0;
                p.thrust = 0.6;
            })
            .ctl(play("Wszystkie stery", Anim::ControlsCycle)),
            Tab::new(
                "Lotki i odchylenie niekorzystne",
                view([28.0, 33.0, 14.0], [-2.5, 0.0, 0.0]),
                "Żeby skręcić, samolot musi się **przechylić** – jak rowerzysta na zakręcie. Wtedy siła, która go \
                 niesie, ciągnie go trochę w bok i samolot zakręca. Pilot przechyla samolot **lotkami**: skrzydło \
                 z lotką opuszczoną w dół unosi się, a skrzydło z lotką podniesioną opada.\n\n\
                 Jest jednak haczyk. Skrzydło, które mocniej niesie, jest też mocniej hamowane przez powietrze \
                 (pomarańczowe strzałki). Dlatego na początku przechylania nos samolotu ucieka na chwilę w stronę \
                 **przeciwną** do zakrętu – widać to względem przerywanej linii kierunku lotu. To **odchylenie \
                 niekorzystne**.\n\n\
                 Konstruktorzy zmniejszają ten efekt: lotki wychylają się w górę bardziej niż w dół, pomagają im \
                 spoilery, a ster kierunku sam wychyla się w stronę zakrętu. Pilot sprawdza to na wskaźniku \
                 z **kulką**: gdy kulka wychodzi ze środka, samolot leci lekko bokiem.",
            )
            .focus(Part::Tail)
            .plane(flying)
            .tl(TlMode::Adverse)
            .ctl(Ctl::Slider { field: Field::E(EP::Ail), label: "Wychylenie lotek (sidestick)", min: -1.0, max: 1.0, unit: "", scale: 1.0 })
            .ctl(Ctl::Choice { field: Field::E(EP::YawMode), label: "Sposób sterowania", options: crate::tl::YAW_MODE_OPTS }),
            Tab::new(
                "Równowaga momentów",
                view([-2.5, -0.5, 54.0], [-2.5, -1.5, 0.0]),
                "Gdy samolot leci równo, wszystkie siły, które go obracają, muszą się znosić – jak na huśtawce, na \
                 której dwie osoby siedzą w takich odległościach, że deska stoi poziomo. Ciężar samolotu działa w jego \
                 **środku ciężkości**, a siła nośna skrzydła – w punkcie nieco za nim. Do tego wygięte skrzydło samo \
                 z siebie lekko „kręci” nosem w dół.\n\n\
                 Resztę wyrównuje **poziomy statecznik** na końcu kadłuba. W typowym samolocie dociska on ogon **w dół**, \
                 więc skrzydło musi nieść trochę więcej niż sam ciężar samolotu. Im bardziej z przodu jest środek \
                 ciężkości, tym mocniej statecznik musi dociskać – a to kosztuje trochę dodatkowego oporu i paliwa.\n\n\
                 Ważny jest **punkt neutralny** – fioletowy znacznik na skali pod samolotem. Dopóki środek ciężkości \
                 leży przed nim, samolot jest stabilny: gdy nos sam się uniesie, powstaje siła, która go opuszcza \
                 z powrotem. Odległość między tymi punktami to **zapas stabilności**. Przesuń suwak za punkt neutralny \
                 i zobacz, co dzieje się na wykresie. (Odległości podajemy w procentach tzw. średniej cięciwy – \
                 umownej „szerokości” skrzydła, w skrócie SCA; w A320 to ok. 4,2 m.)",
            )
            .focus(Part::Tail)
            .plane(flying)
            .tl(TlMode::Balance)
            .ctl(Ctl::Slider { field: Field::E(EP::Cg), label: "Środek ciężkości (% SCA)", min: 5.0, max: 60.0, unit: "%", scale: 1.0 }),
            Tab::new(
                "Podmuch: stateczność dynamiczna",
                view([-2.0, 1.0, 48.0], [-2.0, -0.6, 0.0]),
                "Stabilny samolot po zaburzeniu wraca do równowagi. Ale w jaki sposób? Szybko i bez kołysania, \
                 z kilkoma gasnącymi wahnięciami, a może wcale? To opisuje **stateczność dynamiczna**.\n\n\
                 Co kilka sekund samolot wpada w **podmuch od dołu** – smugi powietrza uderzają w niego z dołu. Gdy \
                 środek ciężkości jest z przodu, samolot wraca szybko i „sztywno”. Gdy przesuwasz go do tyłu, wahania \
                 stają się wolniejsze i dłużej trwają. Za punktem neutralnym każde zaburzenie **narasta** i samolot sam \
                 się nie uspokoi.\n\n\
                 W A320 przez cały czas pracuje komputerowy system sterowania (**fly-by-wire**): po każdym podmuchu sam \
                 wychyla ster wysokości, lotki, spoilery i ster kierunku, a pilot nie musi ruszać sidesticka. Wyłącz \
                 go, żeby zobaczyć „gołe” zachowanie samolotu: nos wraca do poprzedniego położenia sam, przechylenie \
                 zostaje, a nos kiwa się na boki. Myśliwce, np. F-16, projektuje się celowo jako niestabilne – są przez \
                 to zwrotniejsze, ale bez komputera nie dałoby się nimi latać.",
            )
            .focus(Part::Tail)
            .plane(flying)
            .tl(TlMode::Gust)
            .ctl(Ctl::Slider { field: Field::E(EP::Cg), label: "Środek ciężkości (% SCA)", min: 10.0, max: 60.0, unit: "%", scale: 1.0 })
            .ctl(Ctl::Toggle { field: Field::E(EP::Fbw), label: "Stabilizacja komputerowa (fly-by-wire)" }),
            Tab::new(
                "Fugoida – długie wahania",
                view([22.0, 3.5, 95.0], [22.0, 0.0, 0.0]),
                "Samolot wytrącony z równowagi wraca do niej dwoma rodzajami ruchu. Pierwszy to szybkie kiwnięcie nosem \
                 po podmuchu – gaśnie w kilka sekund. Drugi, nazywany **fugoidą**, jest bardzo powolny: jedno pełne \
                 wahnięcie trwa minutę albo dłużej. Samolot nie kiwa się wtedy nosem – zmienia się jego prędkość \
                 i wysokość.\n\n\
                 Co jakiś czas samolot dostaje lekkiego „kopniaka”, np. od podmuchu z przodu. Z nadmiarem prędkości \
                 skrzydła niosą mocniej, więc samolot łagodnie się wznosi. Wspinając się, zwalnia, więc skrzydła niosą \
                 słabiej – samolot zaczyna schodzić i znów przyspiesza. I tak w kółko. Na **szczycie** fali leci \
                 najwolniej, w **dołku** najszybciej – tak jak wahadło albo wagonik kolejki górskiej. Za samolotem \
                 rysuje się jego tor; w pionie jest powiększony, bo prawdziwe wahania to kilkadziesiąt metrów na \
                 odcinku wielu kilometrów.\n\n\
                 Im szybciej leci samolot, tym dłuższe są te wahania, a im lepiej szybuje, tym wolniej gasną: szybowiec \
                 kołysze się długo, cegła – krótko. W A320 autopilot i komputery tłumią fugoidę, zanim pasażerowie \
                 cokolwiek poczują.",
            )
            .focus(Part::Tail)
            .plane(flying)
            .tl(TlMode::Phugoid)
            .e(EP::Vel, 500.0)
            .ctl(Ctl::Slider { field: Field::E(EP::Vel), label: "Prędkość lotu", min: 250.0, max: 900.0, unit: "km/h", scale: 1.0 })
            .ctl(Ctl::Slider { field: Field::E(EP::Ld), label: "Doskonałość L/D", min: 4.0, max: 40.0, unit: "", scale: 1.0 }),
            Tab::new(
                "Wznios i statecznik pionowy",
                view([50.0, 11.0, 7.0], [0.0, 0.0, 4.0]),
                "Samolot sam wraca do prostego lotu po zaburzeniu dzięki dwóm sprytnym rozwiązaniom. Każde pokazuje \
                 osobne doświadczenie – przełączasz je w ustawieniach. Co 8 sekund podmuch wytrąca samolot, a wykres \
                 w ramce pokazuje, czy i jak szybko wraca.\n\n\
                 **Przechylenie – wznios** (widok od tyłu). Gdy podmuch przechyli samolot, ten zaczyna się zsuwać \
                 w bok, w stronę opuszczonego skrzydła, a powietrze napływa na niego z ukosa (smugi płyną skośnie). \
                 Jeśli skrzydła są uniesione ku końcom w literę V – to właśnie **wznios** – ten boczny napływ sprawia, \
                 że opuszczone skrzydło niesie mocniej, a uniesione słabiej. Samolot sam się wypoziomuje. Skrzydła na \
                 górze kadłuba działają podobnie jak wznios, a na dole – osłabiają ten efekt. Dlatego A320, ze \
                 skrzydłami na dole kadłuba, ma wyraźny wznios (ok. 5°), a duże samoloty transportowe ze skrzydłami na \
                 górze – skrzydła opuszczone ku końcom.\n\n\
                 **Odchylenie – statecznik pionowy** (widok z góry). Gdy podmuch obróci nos w bok, powietrze napływa na \
                 samolot z ukosa. Statecznik, daleko za środkiem ciężkości, dostaje wtedy boczne pchnięcie, które \
                 obraca nos z powrotem pod wiatr – tak samo ustawia się chorągiewka albo strzała z lotkami. Przód \
                 kadłuba działa odwrotnie i chce obracać nos dalej. Zmniejsz statecznik poniżej ok. 0,35 – kadłub \
                 przeważy i samolot ustawi się bokiem.",
            )
            .focus(Part::Tail)
            .plane(flying)
            .tl(TlMode::Lateral)
            .ctl(Ctl::Choice { field: Field::E(EP::Exp), label: "Doświadczenie", options: crate::tl::EXP_OPTS })
            .ctl(Ctl::Slider { field: Field::E(EP::Dih), label: "Wznios skrzydeł (przechylenie)", min: -6.0, max: 10.0, unit: "°", scale: 1.0 })
            .ctl(Ctl::Choice { field: Field::E(EP::Layout), label: "Położenie skrzydła (przechylenie)", options: crate::tl::LAYOUT_OPTS })
            .ctl(Ctl::Slider { field: Field::E(EP::Fin), label: "Wielkość statecznika pionowego (odchylenie)", min: 0.0, max: 2.0, unit: "", scale: 1.0 }),
            Tab::new(
                "Masa i wyważenie",
                view([-2.0, 10.0, 50.0], [-2.5, -0.5, 0.0]),
                "Wszystko, co mówiliśmy o stabilności, zależy od tego, gdzie leży **środek ciężkości**. Dlatego przed \
                 każdym lotem powstaje **arkusz załadunkowy**: zestawienie, ile waży każdy element (pasażerowie, bagaż, \
                 ładunek, paliwo) i gdzie się znajduje. Z niego wynika masa samolotu i położenie środka ciężkości. \
                 Pasażerów (kropki – 180 miejsc w 30 rzędach) i ładunek w lukach widać „przez” poszycie.\n\n\
                 Środek ciężkości musi leżeć w dopuszczalnym obszarze – na wykresie to **obwiednia**. Nie może być za \
                 bardzo z przodu, bo przy lądowaniu stery nie dałyby rady podnieść nosa. Nie może być za bardzo z tyłu, \
                 bo samolot stałby się niestabilny. Sprawdza się dwa stany: bez paliwa i na starcie – bo w czasie lotu \
                 paliwo się spala, a środek ciężkości przesuwa.\n\n\
                 Spróbuj posadzić wszystkich pasażerów z tyłu przy pustym przednim luku. Właśnie dlatego w pustawym \
                 samolocie załoga czasem prosi kogoś o przesiadkę. Od położenia środka ciężkości zależy też ustawienie \
                 **trymera** statecznika do startu.",
            )
            .focus(Part::Tail)
            .tl(TlMode::Mass)
            .ctl(Ctl::Slider { field: Field::E(EP::PaxF), label: "Pasażerowie z przodu – rzędy 1–12", min: 0.0, max: 72.0, unit: "", scale: 1.0 })
            .ctl(Ctl::Slider { field: Field::E(EP::PaxR), label: "Pasażerowie z tyłu – rzędy 13–30", min: 0.0, max: 108.0, unit: "", scale: 1.0 })
            .ctl(Ctl::Slider { field: Field::E(EP::CargoF), label: "Przedni luk bagażowy", min: 0.0, max: 3400.0, unit: "t", scale: 0.001 })
            .ctl(Ctl::Slider { field: Field::E(EP::CargoR), label: "Tylny luk bagażowy", min: 0.0, max: 4500.0, unit: "t", scale: 0.001 })
            .ctl(Ctl::Slider { field: Field::E(EP::MFuel), label: "Paliwo", min: 0.0, max: 19000.0, unit: "t", scale: 0.001 }),
        ],
    }
}

/* ------------------------------------------------------------------ systemy */

/// Ujęcie dolnego ekranu ECAM z fotela między pilotami.
const SD_VIEW: ([f32; 3], [f32; 3]) = ([-15.68, 0.245, -0.013], [-16.18, 0.110, -0.013]);

fn sys_tab(title: &'static str, page: f32, text: &'static str) -> Tab {
    Tab::new(title, view(SD_VIEW.0, SD_VIEW.1), text)
        .focus(Part::Cockpit)
        .inside()
        .plane(|p| p.run = 1.0)
        .e(EP::SdPage, page)
        .ctl(play("Uruchamianie samolotu", Anim::PowerUp))
}

fn systems() -> Module {
    Module {
        id: "systemy",
        title: "Systemy",
        summary: "Hydraulika, prąd, paliwo i powietrze – co je wytwarza i jak wyglądają na dolnym ekranie ECAM",
        icon: icon::GEAR_SIX,
        part: None,
        elements: vec![
            el("Generator i pompa silnika", "Na skrzynce napędów pod silnikiem: generator prądu i pompa hydrauliczna, obracane przez silnik.", [-4.8, -2.9, 5.8]),
            el("APU", "Mały silnik w ogonie. Na ziemi daje prąd i sprężone powietrze, zanim ruszą główne silniki.", [18.0, 1.4, 0.0]),
            el("Zbiorniki paliwa", "Dwa zbiorniki w skrzydłach i jeden w środku kadłuba – razem ok. 24 tys. litrów.", [-0.6, -0.45, 5.5]),
            el("Pakiety klimatyzacji", "Dwie chłodziarki w owiewce pod kadłubem. Gorące powietrze z silników zmieniają w chłodne do kabiny.", [-2.5, -2.3, 1.2]),
            el("RAT", "Mała turbinka wiatrowa schowana w kadłubie. Wysuwa się, gdy zgasną oba silniki, i daje prąd oraz ciśnienie w hydraulice.", [2.6, -2.2, -1.1]),
            el("Akumulatory", "Dwa akumulatory w przedziale elektroniki pod kokpitem. Zasilają samolot, zanim ruszy APU.", [-14.5, -1.3, 0.0]),
        ],
        tabs: vec![
            Tab::new(
                "Systemy samolotu",
                view([-28.0, 4.0, 26.0], [-2.0, -1.0, 0.0]),
                "Żeby samolot mógł lecieć, potrzebuje czterech rzeczy poza samym ciągiem: **hydrauliki** do poruszania \
                 sterami i podwoziem, **prądu** do komputerów i ekranów, **paliwa** podawanego do silników i **powietrza** \
                 do klimatyzacji i ciśnienia w kabinie.\n\n\
                 Wszystko to wytwarzają silniki, a na ziemi – APU. Piloci widzą każdy system na **dolnym ekranie ECAM**: \
                 schemat rysowany na zielono, gdy działa, i na bursztynowo, gdy coś nie działa.",
            ),
            sys_tab(
                "Hydraulika",
                1.0,
                "A320 ma **trzy niezależne układy hydrauliczne**: zielony, niebieski i żółty. Płyn pod ciśnieniem \
                 **3000 psi** (ok. 200 atmosfer) porusza stery, klapy, podwozie i hamulce. Każdy ster dostaje płyn \
                 z co najmniej dwóch układów.\n\n\
                 Zielony i żółty napędzają pompy silników, niebieski – pompa elektryczna. **PTU** przekazuje \
                 ciśnienie między zielonym a żółtym bez mieszania płynu, a gdy zgasną oba silniki, **RAT** daje \
                 ciśnienie niebieskiemu.",
            ),
            sys_tab(
                "Prąd",
                2.0,
                "Każdy silnik obraca **generator** prądu przemiennego 115 V o częstotliwości 400 Hz – wyższej niż \
                 w gniazdku, dzięki temu generatory są małe i lekkie. Trzeci generator ma **APU**, a na lotnisku \
                 można podłączyć zasilanie z zewnątrz.\n\n\
                 Prąd stały **28 V** dla komputerów dają prostowniki i dwa **akumulatory**. Gdy jeden generator \
                 padnie, drugi sam przejmuje całą sieć.",
            ),
            sys_tab(
                "Paliwo",
                3.0,
                "Paliwo jest w **skrzydłach** i w **zbiorniku środkowym** w kadłubie – razem ok. 19 ton. Pompy \
                 w zbiornikach podają je do silników; najpierw zużywa się paliwo ze środka, żeby skrzydła \
                 jak najdłużej były ciężkie – to odciąża ich nasady.\n\n\
                 Ekran pokazuje, ile kilogramów jest w każdym zbiorniku (**FOB** – całe paliwo na pokładzie) \
                 i ile już spalono.",
            ),
            sys_tab(
                "Powietrze",
                4.0,
                "Ze sprężarek silników upuszcza się trochę gorącego, sprężonego **powietrza** (bleed). Idzie do dwóch \
                 **pakietów klimatyzacji** pod kadłubem, które je chłodzą i wpuszczają do kabiny. To samo powietrze \
                 utrzymuje ciśnienie w kabinie na wysokości 11 km i ogrzewa przednie krawędzie skrzydeł przed lodem.\n\n\
                 Na ziemi powietrze daje **APU** – ono też kręci rozrusznikami silników.",
            ),
        ],
    }
}

/* ------------------------------------------------------------------ elektryka */

/// Przebieg elektryki etapami: na płycie (zasilanie z lotniska, APU, rozruch silników) albo w locie.
fn el_lab(title: &'static str, m: ElMode, text: &'static str) -> Tab {
    let (eye, target, inside) = crate::el::view(m, 0);
    let v = View { eye, target, inside, wide: 0.0 };
    let t = Tab::new(title, v, text).tl(TlMode::Elec(m)).e(EP::SdPage, 2.0);
    if crate::el::flight(m) {
        t.plane(|p| {
            p.air = 1.0;
            p.gear_up = 1.0;
            p.run = 1.0;
            p.thrust = 0.55;
        })
    } else {
        t.plane(|p| p.air = 0.0)
    }
}

fn electrics() -> Module {
    use crate::model::a320_elec as m;
    let at = |v: Vec3| v.to_array();
    Module {
        id: "elektryka",
        title: "Elektryka",
        summary: "Skąd samolot bierze prąd: zasilanie z lotniska, APU, generatory silników, akumulatory, szyny i awaryjna turbina wiatrowa RAT",
        icon: icon::LIGHTNING,
        part: None,
        elements: vec![
            el("Generatory silników (IDG)", "Na skrzynce napędów w dole każdej gondoli jest jeden generator IDG o mocy 90 kVA. Wbudowana przekładnia kręci nim zawsze tak samo szybko, więc prąd ma stałe 400 Hz, choć obroty silnika się zmieniają.", at(m::idg(1.0) + Vec3::new(0.0, -0.3, 0.0))),
            el("Generator APU", "APU w ogonie napędza swój generator (też 90 kVA). Na ziemi zasila samolot, gdy nie ma wózka, a w locie zastępuje generator silnika, który się zepsuł.", at(crate::model::a320_apu::gen_center() + Vec3::new(0.0, 0.5, 0.0))),
            el("Gniazdo zasilania z płyty", "W spodzie kadłuba, tuż za przednim podwoziem. Na postoju mechanik wkłada tu wtyczkę z wózka z agregatem (GPU) albo z instalacji przy rękawie.", at(m::socket() + Vec3::new(0.0, -0.2, 0.0))),
            el("Wózek zasilania (GPU)", "Lotniskowy agregat prądotwórczy: silnik diesla z generatorem na wózku z dyszlem. Gruby kabel prowadzi prąd 115 V, 400 Hz do gniazda pod nosem samolotu.", at(m::gpu_park() + Vec3::new(0.0, 1.5, 0.0))),
            el("Akumulatory", "Dwa akumulatory 28 V w przedziale elektroniki pod kokpitem. Budzą samolot rano, uruchamiają APU i przez krótki czas podtrzymują najważniejsze urządzenia, gdy zawiodą wszystkie generatory.", at(m::battery(-1.0))),
            el("Przedział elektroniki", "Pod podłogą kokpitu stoją szafy z komputerami i rozdzielnice z szynami AC, DC i ESS. Tu komputery decydują, które źródło zasila którą szynę, i same przełączają zasilanie przy awarii.", at(m::ebay() + Vec3::new(-0.3, 0.3, 0.0))),
            el("RAT – turbina awaryjna", "Mała turbina wiatrowa schowana w owiewce pod kadłubem. Wysuwa się sama, gdy samolot w locie straci prąd z obu generatorów silników. Napędza pompę niebieskiego układu hydraulicznego, a ten – generator awaryjny.", at(m::rat_hinge() + Vec3::new(0.3, -0.1, 0.0))),
        ],
        tabs: vec![
            Tab::new(
                "Prąd w samolocie",
                view([-31.0, 2.0, -19.0], [-12.0, -2.2, -1.0]),
                "Prawie wszystko w samolocie działa na prąd: ekrany i komputery w kokpicie, sterowanie, pompy paliwa, \
                 światła, kuchnie, ogrzewanie szyb. Sieć A320 daje prąd przemienny **115 V o częstotliwości 400 Hz** – \
                 wyższej niż w gniazdku, dzięki temu generatory i transformatory są małe i lekkie – oraz prąd stały \
                 **28 V** dla elektroniki.\n\n\
                 Skąd bierze się prąd? W locie dają go **generatory silników** – po jednym na każdym. Na ziemi – \
                 **APU** w ogonie albo **zasilanie z lotniska** z wózka z agregatem (GPU). Do tego są dwa \
                 **akumulatory** i awaryjna turbina wiatrowa **RAT**. Prąd płynie do przedziału elektroniki pod \
                 kokpitem, a stamtąd przez **szyny** do wszystkich urządzeń.\n\n\
                 Samolot stoi na płycie i jest zasilany z wózka. Pilot widzi całą sieć na stronie **ELEC** dolnego \
                 ekranu ECAM.",
            )
            .e(EP::SdPage, 2.0)
            .plane(|p| p.elec = Some([1.0, 1.0, 0.0, 0.0])),
            el_lab(
                "Zasilanie z płyty",
                ElMode::Gpu,
                "Jak „budzi się” samolot rano? Najpierw akumulatory – zasilają tylko kilka urządzeń. Potem pod nos \
                 podjeżdża wózek z agregatem, gruby kabel trafia do gniazda pod kadłubem, a po wciśnięciu EXT PWR \
                 cały samolot dostaje prąd.",
            ),
            el_lab(
                "Generator APU",
                ElMode::Apu,
                "Przed odlotem samolot musi stać się niezależny od lotniska. APU w ogonie rusza na prądzie \
                 z akumulatorów, jego generator przejmuje sieć, a wózek odjeżdża.",
            ),
            el_lab(
                "Generatory silników",
                ElMode::Eng,
                "Silniki ruszają, a ich generatory włączają się do sieci i przejmują ją od APU. Zobaczysz, dlaczego \
                 prąd z generatora ma zawsze 400 Hz, choć obroty silnika się zmieniają.",
            ),
            el_lab(
                "Szyny i odbiorniki",
                ElMode::Dist,
                "Prąd z generatorów nie płynie prosto do urządzeń. Najpierw trafia na **szyny** – główne linie \
                 zasilające, jak rozdzielnia w bloku. Zobaczysz, co zasila każda szyna i co się dzieje, gdy jeden \
                 generator się zepsuje.",
            ),
            el_lab(
                "RAT – turbina awaryjna",
                ElMode::Rat,
                "Co, jeśli zgasną oba silniki? To niezwykle rzadkie, ale samolot jest na to przygotowany. Przez chwilę \
                 najważniejsze urządzenia zasilają akumulatory, a spod kadłuba wysuwa się **RAT** – mała turbina \
                 wiatrowa, dzięki której piloci mają ekrany, sterowanie i radio aż do lądowania.",
            ),
        ],
    }
}

/* ------------------------------------------------------------------ warianty */

/// Widok z boku obejmujący najdłuższy wariant (A321, prawie 45 m).
fn side() -> crate::lesson::View {
    view([4.0, 6.0, 58.0], [1.5, 0.5, 0.0])
}

fn variant_tab(title: &'static str, k: f32, text: &'static str) -> Tab {
    Tab::new(title, side(), text).e(EP::Variant, k)
}

/// Silnik i końcówka skrzydła z przodu, z boku.
fn engine_tab(title: &'static str, k: f32, text: &'static str) -> Tab {
    Tab::new(title, view([-20.0, 1.0, 19.0], [-3.0, -0.6, 7.5]), text).e(EP::Variant, k)
}

fn variants() -> Module {
    Module {
        id: "warianty",
        title: "Warianty",
        summary: "Rodzina A320: krótsze A318 i A319, dłuższy A321, inne silniki i nowa wersja neo z sharkletami",
        icon: icon::AIRPLANE,
        part: None,
        elements: vec![
            el("Odcinki przed skrzydłem", "Tu dokłada się albo wycina kawałki kadłuba, gdy powstaje krótszy lub dłuższy wariant.", [-8.0, 2.2, 0.0]),
            el("Odcinki za skrzydłem", "Drugie miejsce zmiany długości – kadłub rośnie albo maleje po obu stronach skrzydła.", [6.0, 2.2, 0.0]),
            el("Silnik", "W rodzinie A320 są dwa rodzaje silników starszej wersji (CFM56 i V2500) i dwa nowej (LEAP-1A i PW1100G).", [-4.8, -1.6, 5.8]),
            el("Końcówka skrzydła", "W starszej wersji mała płytka (wingtip fence), w nowej – wysoki, wygięty w górę sharklet.", [5.5, 0.4, 17.0]),
            el("Statecznik pionowy", "W A318 wyższy, bo krótki kadłub daje mniejsze ramię dźwigni do utrzymania kierunku.", [14.6, 4.4, 0.0]),
        ],
        tabs: vec![
            Tab::new(
                "Rodzina A320",
                side(),
                "**A320** to nie jeden samolot, ale cała rodzina. Wszystkie mają ten sam kokpit, to samo skrzydło i te same \
                 systemy – pilot z uprawnieniem na A320 może latać każdym z nich po krótkim szkoleniu.\n\n\
                 Różnią się **długością kadłuba**: Airbus dokłada albo wycina kawałki przed skrzydłem i za nim. \
                 Tak powstały krótsze **A318** i **A319** oraz dłuższy **A321**. Później doszła nowa wersja **neo** \
                 z oszczędniejszymi silnikami. Wszędzie indziej pokazujemy zwykły A320ceo z silnikami CFM56.",
            ),
            variant_tab(
                "A318 – najkrótszy",
                1.0,
                "**A318** jest o ok. 6 m krótszy od A320 (31,4 m). Mieści ok. 110 pasażerów i ma tylko jedną parę \
                 wyjść nad skrzydłem.\n\n\
                 Krótki kadłub ma mniejszą „dźwignię” do trzymania kierunku, dlatego statecznik pionowy jest **wyższy** \
                 o ok. 0,8 m. A318 może lądować na krótkich lotniskach o stromym podejściu, np. London City.",
            ),
            variant_tab(
                "A319 – krótszy",
                2.0,
                "**A319** jest krótszy od A320 o ok. 3,7 m (33,8 m) i zabiera ok. 140 pasażerów. Ma jedną parę \
                 wyjść nad skrzydłem zamiast dwóch.\n\n\
                 Lżejszy samolot z tymi samymi silnikami i skrzydłem doleci dalej i wystartuje z krótszego pasa. \
                 Na jego bazie powstał też odrzutowiec dla firm – ACJ319.",
            ),
            variant_tab(
                "A320 – podstawowy",
                0.0,
                "**A320ceo** ma 37,6 m długości i zabiera ok. 150–180 pasażerów. Ma dwie pary małych wyjść nad skrzydłem \
                 i drzwi z przodu i z tyłu po obu stronach.\n\n\
                 „ceo” znaczy „current engine option” – wersja z pierwszymi silnikami. Właśnie ten samolot pokazujemy \
                 w całym programie.",
            ),
            variant_tab(
                "A321 – najdłuższy",
                3.0,
                "**A321** jest o prawie 7 m dłuższy od A320 (44,5 m) i mieści do ok. 220 pasażerów. Zamiast małych \
                 wyjść nad skrzydłem ma **dodatkowe pełne drzwi** przed skrzydłem i za nim – przy tylu ludziach \
                 ewakuacja musi być szybsza.\n\n\
                 Cięższy samolot potrzebuje mocniejszych silników i większych klap, ale skrzydło i kokpit zostały te same.",
            ),
            engine_tab(
                "Silnik V2500",
                4.0,
                "Linie lotnicze mogą wybrać silniki. Obok **CFM56** w A320ceo montowano **IAE V2500**. Jego gondola jest \
                 **dłuższa i smuklejsza** – powietrze z wentylatora płynie w niej aż do końca silnika.\n\n\
                 Oba silniki dają podobny ciąg, a pilot obsługuje je tak samo. W modelu V2500 to wydłużona gondola CFM56 – \
                 pokazuje różnicę kształtu, nie szczegóły silnika.",
            ),
            engine_tab(
                "A320neo LEAP-1A",
                5.0,
                "**A320neo** („new engine option”) od 2016 r. ma nowe silniki z dużo **większym wentylatorem**. \
                 Więcej powietrza przepływa obok rdzenia silnika, więc samolot spala ok. 15–20% mniej paliwa i jest cichszy.\n\n\
                 Na końcach skrzydeł neo ma **sharklety** – wysokie, wygięte w górę końcówki. Zmniejszają wir za skrzydłem, \
                 który zabiera energię. Tu silnik **CFM LEAP-1A**, w modelu jako powiększona gondola CFM56.",
            ),
            engine_tab(
                "A320neo PW1100G",
                6.0,
                "Drugi silnik neo to **Pratt & Whitney PW1100G** – ma największy wentylator w rodzinie. Wentylator kręci się \
                 wolniej od reszty silnika dzięki **przekładni**, więc może być duży i cichy.\n\n\
                 Z zewnątrz gondola jest najszersza ze wszystkich wariantów. W modelu to powiększona gondola CFM56.",
            ),
            variant_tab(
                "A321neo",
                7.0,
                "**A321neo** łączy długi kadłub A321 z nowymi silnikami i sharkletami. Oszczędność paliwa pozwoliła \
                 zrobić wersje dalekiego zasięgu (**LR** i **XLR**), które przelatują nad Atlantykiem – to, co kiedyś \
                 robiły tylko duże samoloty z dwoma korytarzami.\n\n\
                 Dziś A321neo to najczęściej zamawiany samolot z całej rodziny.",
            ),
        ],
    }
}

/* ------------------------------------------------------------------ kadłub */

/// Zakładka w przekroju (zdjęta prawa połowa samolotu).
fn cut(t: Tab) -> Tab {
    t.half().focus(Part::Fuselage)
}

/// Sam szkielet kadłuba (bez foteli, ścian kabiny i kontenerów).
fn bare(t: Tab) -> Tab {
    cut(t).plane(|p| p.bare = true)
}

fn fuselage() -> Module {
    Module {
        id: "kadlub",
        title: "Kadłub",
        summary: "Przekrój kadłuba: wręgi i podłużnice, podłoga, centropłat, grodzie ciśnieniowe i przedział awioniki",
        icon: icon::CUBE_TRANSPARENT,
        part: Some(Part::Fuselage),
        elements: vec![
            el("Gródź przednia", "Płaska ściana za radarem. Od niej zaczyna się szczelna część kadłuba, w której jest ciśnienie.", [-16.78, 0.1, 0.5]),
            el("Przedział awioniki", "Regały z komputerami samolotu pod kokpitem, po bokach wnęki przedniego podwozia.", [-13.0, -1.1, 0.9]),
            el("Kabina", "Górne piętro kadłuba: fotele pasażerów, kuchnie i toalety.", [-6.0, 0.8, 0.5]),
            el("Ładownia przednia", "Dolne piętro przed skrzydłem – bagaż w kontenerach.", [-8.6, -1.2, 0.6]),
            el("Centropłat", "Skrzynia między skrzydłami pod podłogą. Łączy oba skrzydła i jest zbiornikiem paliwa.", [-2.9, -1.0, 0.6]),
            el("Wnęka podwozia", "Za centropłatem chowają się koła podwozia głównego.", [0.3, -1.6, 0.6]),
            el("Ładownia tylna", "Druga ładownia za skrzydłem, z ładownią na bagaż luzem na końcu.", [5.0, -1.2, 0.6]),
            el("Gródź tylna", "Kopuła zamykająca szczelną część kadłuba z tyłu. Za nią ogon nie ma ciśnienia.", [13.6, 0.35, 0.5]),
            el("Pakiety klimatyzacji", "Dwie chłodziarki w owiewce pod środkiem skrzydła. Robią z gorącego powietrza z silników zimne i suche.", [-3.8, -1.75, 0.85]),
            el("Zbiornik wody", "Walec na ok. 200 l wody pitnej pod podłogą, za przednią ładownią.", [-5.75, -1.55, 0.0]),
            el("Zbiornik ścieków", "Zbiornik ścieków z toalet (ok. 170 l), za ładownią na bagaż luzem.", [10.55, -1.2, 0.0]),
            el("Mieszalnik", "Walec pod podłogą przed centropłatem. Miesza świeże powietrze z pakietów z przefiltrowanym powietrzem z kabiny.", [-5.55, -0.75, 0.0]),
        ],
        tabs: vec![
            cut(Tab::new(
                "Kadłub od środka",
                view([1.0, 5.0, -47.0], [0.5, -0.4, 0.0]),
                "Samolot jest przecięty wzdłuż na pół – prawą połowę zdjęliśmy, żeby zajrzeć do środka. Kadłub A320 \
                 to rura o długości **37,6 m** i szerokości prawie **4 m**. **Podłoga** dzieli go na dwa piętra: na górze \
                 jest kabina pasażerska, na dole ładownie, instalacje i schowane podwozie.\n\n\
                 W nosie, pod owiewką, jest **radar pogodowy**, a za nim **gródź przednia** – ściana, od której zaczyna \
                 się szczelna część kadłuba. Pod kokpitem stoją komputery samolotu (**przedział awioniki**). Pod \
                 podłogą są dwie **ładownie**, a między nimi **centropłat** – środek skrzydła – i wnęka podwozia.\n\n\
                 Z tyłu kabinę zamyka **gródź tylna** w kształcie kopuły. Za nią, w zwężającym się ogonie, nie ma już \
                 ciśnienia – są tam okucia usterzenia, **rejestratory lotu** i APU.",
            )),
            bare(Tab::new(
                "Konstrukcja kadłuba",
                view([-5.0, 1.4, -8.5], [-9.0, -0.4, 1.2]),
                "Zdjęliśmy fotele, ściany kabiny i podłogę – został sam **szkielet**. Kadłub A320 jest z **aluminium**: \
                 cienka blacha poszycia (1–2 mm) jest usztywniona od środka siatką belek.\n\n\
                 **Wręgi** (zielone) to poprzeczne pierścienie co ok. 54 cm – tyle, ile odstęp między oknami. \
                 Trzymają okrągły kształt kadłuba. **Podłużnice** (złote) to długie listwy wzdłuż kadłuba – nie \
                 pozwalają poszyciu się pofałdować, gdy kadłub ugina się w locie.\n\n\
                 Każdy otwór osłabia kadłub, więc drzwi i wyjścia mają mocne **ramy** (pomarańczowe), a każde okno – \
                 własną ramkę. Na wręgach leżą poprzeczne **belki podłogi** (fioletowe), a na nich **szyny foteli**: \
                 fotele są do nich przykręcone, więc linia lotnicza może zmienić układ kabiny.",
            )),
            bare(Tab::new(
                "Centropłat i podwozie",
                view([-2.6, -0.4, -8.8], [-1.3, -1.35, 0.5]),
                "Pod podłogą, w połowie długości kadłuba, przechodzi **centropłat** (zielony) – skrzynia z dwoma \
                 mocnymi ścianami (**dźwigarami**) z przodu i z tyłu. Do jej boków przykręcone są oba skrzydła, więc \
                 przez nią przechodzi cały ciężar samolotu w locie. W środku skrzyni jest **zbiornik paliwa**.\n\n\
                 Za centropłatem chowają się koła podwozia głównego. W spodzie kadłuba jest tam wielki otwór \
                 bez wręg i podłużnic, więc obciążenia przejmuje mocna belka w osi kadłuba – **belka kilowa** \
                 (różowa), jak kil łodzi. Nad kołami jest strop wnęki, a za nią ściana, która zamyka ją od tyłu.",
            )),
            bare(Tab::new(
                "Ciśnienie i gródź tylna",
                view([9.6, 1.2, -5.6], [13.6, 0.2, 0.6]),
                "Na wysokości 11 km powietrze ma ponad cztery razy mniejsze ciśnienie niż przy ziemi. Dlatego kabina \
                 jest **szczelna**, a klimatyzacja wtłacza do niej powietrze przez cały lot. W przelocie w kabinie \
                 jest ciśnienie jak na wysokości ok. **2300 m** – tyle wystarczy, żeby swobodnie oddychać.\n\n\
                 Powietrze w środku naciska na ściany z siłą ok. **6 ton na każdy metr kwadratowy**. Kadłub w każdym \
                 locie „nadmuchuje się” i opada jak balon, więc jego konstrukcja jest obliczona na dziesiątki \
                 tysięcy takich cykli.\n\n\
                 Szczelną część zamykają dwie **grodzie**. Przednia, za radarem, jest płaska. Tylna (różowa) jest \
                 **wypukłą kopułą** jak dno puszki z napojem – taki kształt najlepiej znosi ciśnienie. Usztywniają \
                 ją promieniowe żebra, a na obwodzie trzyma ją mocny pierścień.",
            )),
            bare(Tab::new(
                "Przedział awioniki",
                view([-10.2, -0.5, -4.6], [-13.0, -1.15, 0.7]),
                "Pod kokpitem, po bokach wnęki przedniego podwozia, stoją **regały z komputerami** (awioniką). Są tu \
                 komputery sterowania lotem, nawigacji, autopilota, silników, łączności i radaru pogodowego.\n\n\
                 Każdy komputer to zamknięta skrzynka wsuwana na półkę i podłączana wtyczką z tyłu. Gdy się zepsuje, \
                 mechanik wymienia ją w kilka minut i samolot leci dalej, a uszkodzona skrzynka jedzie do warsztatu. \
                 Skrzynki są chłodzone powietrzem z wentylatorów, bo w zwartym przedziale robi się gorąco.",
            )),
            fus_lab(
                "Ciśnienie i klimatyzacja",
                FusMode::Press,
                "Na wysokości 11 km powietrze jest bardzo rzadkie i mroźne – ok. −56 °C. Dlatego do szczelnej kabiny \
                 przez cały lot trzeba wtłaczać świeże, ogrzane albo schłodzone powietrze. Tym razem zdjęliśmy lewą \
                 połowę samolotu, żeby było widać instalację po prawej stronie.\n\n\
                 Przebieg prowadzi krok po kroku przez całą drogę powietrza w skróconym locie – od startu do \
                 lądowania. Zaczyna się w silniku: część sprężonego tam, gorącego powietrza zostaje odebrana (to tzw. \
                 **upust**). Potem chłodzą je dwa **pakiety klimatyzacji** w owiewce pod skrzydłem, w **mieszalniku** \
                 łączy się z przefiltrowanym powietrzem z kabiny i płynie rurami w ścianach do **kanałów nad \
                 sufitem**.\n\n\
                 Ciśnienie w kabinie nie bierze się z „pompowania do pełna”. Do kabiny wpływa stale mniej więcej \
                 tyle samo powietrza, a **zawór wylotowy** decyduje, ile go wypuścić. Strona ECAM w ramce pokazuje to, \
                 co widzą piloci: **BLEED** (upust i pakiety), **COND** (temperatury stref) i **CAB PRESS** (ciśnienie).",
            ),
            fus_lab(
                "Dekompresja",
                FusMode::Decomp,
                "Stoisz w przejściu kabiny, tuż przed wyjściami nad skrzydłem. Samolot leci na wysokości 11,3 km, a w \
                 kabinie ciśnienie jest jak na ok. 2300 m. Po kilku sekundach kabina nagle traci szczelność – to \
                 **dekompresja**. Przyczyną może być np. pęknięta szyba albo uszkodzone uszczelnienie drzwi.\n\n\
                 Powietrze ucieka w ułamku sekundy, gwałtownie się ochładza, a para wodna zamienia się w **mgłę**. \
                 Gdy ciśnienie w kabinie spadnie do takiego, jak na ok. 4,3 km, klapki nad fotelami same się \
                 otwierają i wypadają **maski tlenowe**.\n\n\
                 Najważniejsza zasada: **najpierw maska dla siebie, potem dla dziecka**. Bez tlenu na tej wysokości \
                 człowiek ma tylko kilkadziesiąt sekund, zanim straci zdolność rozsądnego działania. Piloci zakładają \
                 własne maski i od razu sprowadzają samolot na ok. 3 km – to **zniżanie awaryjne**.",
            ),
            fus_lab(
                "Woda i toalety",
                FusMode::Water,
                "Samolot ma własną „instalację wodno-kanalizacyjną”, tylko że musi działać na wysokości 11 km, przy mrozie \
                 za burtą i bez żadnej pompy. Lewa połowa samolotu jest zdjęta – widać rury pod podłogą po prawej \
                 stronie.\n\n\
                 Z przodu, pod podłogą za przednią ładownią, stoi **zbiornik wody pitnej** (ok. 200 l). Z tyłu, za \
                 ładownią na bagaż luzem, jest **zbiornik ścieków** (ok. 170 l). Wodę z umywalek i kuchni – tzw. \
                 **szarą wodę** – samolot wylewa za burtę przez podgrzewane **maszty odpływowe**, a ścieki zostają \
                 w zbiorniku do lądowania.\n\n\
                 Przebieg idzie od napełniania przed lotem, przez spłukanie toalety w locie, aż do opróżniania \
                 zbiorników po lądowaniu. Woda pitna jest **niebieska**, szara woda – **szara**, a ścieki – **brązowe**.",
            ),
            fus_lab(
                "Załadunek ładowni",
                FusMode::Cargo,
                "Bagaż pasażerów jedzie pod podłogą, w dwóch ładowniach: przedniej i tylnej. Lewa połowa samolotu jest \
                 zdjęta, więc widać ładownie od środka i duże **drzwi ładowni** w prawej burcie.\n\n\
                 A320 jest jedynym samolotem tej wielkości, do którego bagaż można ładować w **kontenerach** – \
                 niskich LD3-45. Wiele linii ładuje jednak walizki luzem, po jednej – samolot pozwala na jedno i \
                 drugie. Tu kontenery przywożą wózki, a **podnośniki** unoszą je do progu drzwi.\n\n\
                 Na końcu liczy się nie tylko to, ile ładunku jest na pokładzie, ale też **gdzie** – od tego zależy \
                 środek ciężkości samolotu.",
            ),
            fus_lab(
                "Pożar ładowni",
                FusMode::Fire,
                "Pożar w zamkniętej ładowni to jedna z najgroźniejszych sytuacji w locie – nikt tam nie zajrzy i nie \
                 da się go zgasić gaśnicą z ręki. Dlatego ładownie A320 mają własną ochronę: **czujniki dymu** \
                 w stropie, ognioodporne ściany i **instalację gaśniczą** z butlą gazu.\n\n\
                 Przebieg pokazuje, co się dzieje od pierwszego dymu w kontenerze w przedniej ładowni do lądowania: \
                 jak czujniki wykrywają dym, co widzą piloci na ekranie, jak gaz trafia do ładowni i dlaczego \
                 samolot i tak musi jak najszybciej wylądować. Lewa połowa samolotu jest zdjęta – widać ładownię od \
                 środka.",
            ),
        ],
    }
}

/// Zakładka z przebiegiem kadłuba: w przekroju (bez lewej połowy, widać instalację prawej burty), dekompresja –
/// z przejścia w zamkniętej kabinie. Na ziemi albo w locie – według przebiegu.
fn fus_lab(title: &'static str, m: FusMode, text: &'static str) -> Tab {
    let (eye, target, inside) = crate::fu::view(m, 0);
    let v = View { eye, target, inside, wide: 0.0 };
    let t = Tab::new(title, v, text).focus(Part::Fuselage).tl(TlMode::Fus(m)).plane(|p| {
        p.air = 1.0;
        p.gear_up = 1.0;
        p.run = 1.0;
        p.thrust = 0.6;
    });
    if m == FusMode::Decomp {
        t
    } else {
        t.half_left()
    }
}

/* ------------------------------------------------------------------ radar */

/// Ekran nawigacyjny kapitana z bliska (kokpit, lot).
fn nd_tab(title: &'static str, text: &'static str) -> Tab {
    Tab::new(title, view([-15.69, 0.440, 0.352], [-16.231, 0.282, 0.352]), text)
        .inside()
        .focus(Part::Radar)
        .plane(|p| {
            p.air = 1.0;
            p.run = 1.0;
            p.thrust = 0.55;
            p.gear_up = 1.0;
        })
}

/// Zasięg ekranu nawigacyjnego w zakładce przemiatania.
const WX_RANGE: &[(&str, f32)] = &[("40 NM (74 km)", 40.0), ("80 NM (148 km)", 80.0), ("160 NM (296 km)", 160.0)];

/// Lot przelotowy w laboratoriach radaru: podwozie schowane, silniki pracują.
fn wx_flight(p: &mut crate::model::a320::PlaneState) {
    p.air = 1.0;
    p.run = 1.0;
    p.thrust = 0.55;
    p.gear_up = 1.0;
}

fn radar() -> Module {
    Module {
        id: "radar",
        title: "Radar pogodowy",
        summary: "Radar w nosie samolotu: wiązka i przemiatanie, kolory na ekranie, pochylenie anteny, turbulencje, uskok wiatru i omijanie burzy",
        icon: icon::CLOUD_LIGHTNING,
        part: Some(Part::Radar),
        elements: vec![
            el("Owiewka (radom)", "Osłona nosa z kompozytu przepuszczającego fale radiowe. Na ziemi podnosi się ją do góry jak maskę samochodu.", [-17.75, 0.42, 0.78]),
            el("Antena", "Płaska płyta wysoka na ok. 70 cm, ze ściętymi bokami. Fale wychodzą przez setki wąskich szczelin i razem tworzą wąską wiązkę. Ta sama płyta odbiera echo od kropel deszczu.", [-17.31, -0.42, 0.0]),
            el("Napęd anteny", "Dwa silniki: jeden obraca antenę na boki, drugi pochyla ją w górę i w dół. Dzięki temu wiązka patrzy tam, gdzie trzeba, także w przechyle.", [-16.98, -0.42, 0.09]),
            el("Falowód", "Metalowa rurka o prostokątnym przekroju. Prowadzi fale radiowe między komputerem radaru a anteną – zwykły kabel za mocno by je osłabił.", [-16.92, -0.74, -0.01]),
            el("Podpórki owiewki", "Dwie wysuwane rurki trzymają podniesioną owiewkę. Czerwona blokada nie pozwala im się złożyć.", [-17.04, 0.25, 0.47]),
            el("Anteny lądowania (ILS)", "Odbierają sygnały z lotniska, które prowadzą samolot do pasa: biała poprzeczka na wysięgnikach pilnuje kierunku, mała antena pod nią – kąta schodzenia.", [-16.95, -0.985, 0.17]),
            el("Gródź przednia", "Ściana kadłuba, do której przymocowany jest radar. Za nią zaczyna się szczelna część samolotu, w której jest ciśnienie.", [-16.83, -0.35, 0.62]),
        ],
        tabs: vec![
            Tab::new(
                "Radar w nosie samolotu",
                view([-20.1, -1.05, 1.75], [-17.1, -0.30, 0.0]),
                "W samym nosie samolotu, pod opływową osłoną (**radomem**), pracuje **radar pogodowy**. Osłona jest \
                 z kompozytu, który przepuszcza fale radiowe. Na ziemi można ją podnieść do góry jak maskę samochodu – \
                 tak jest tutaj.\n\n\
                 Na grodzi kadłuba wisi płaska, okrągła **antena** z rzędami wąskich **szczelin**, przez które wychodzą \
                 fale. Silniki obracają ją na boki – co kilka sekund przemiata przestrzeń przed samolotem – \
                 i pochylają w górę i w dół. Komputer radaru stoi w przedziale \
                 awioniki pod kokpitem, a fale płyną do anteny metalową rurą – **falowodem**.\n\n\
                 Antena porusza się tu tylko na pokaz – na ziemi radar zwykle nie nadaje.",
            )
            .focus(Part::Radar)
            .plane(|p| p.radome = 1.0),
            Tab::new(
                "Wiązka i przemiatanie",
                view([16.0, 10.0, 30.0], [-48.0, -9.0, -6.0]),
                "Lecimy na wysokości ok. 10,5 km, a przed nami jest kilka burz. Antena co kilka sekund **przemiata** \
                 przestrzeń przed samolotem – 80° w lewo i 80° w prawo – a z jej płyty wychodzi wąska **wiązka** fal \
                 radiowych, jak snop latarki (ok. 3,5° szerokości).\n\n\
                 Radar wysyła krótki impuls i nasłuchuje, czy wróci echo. Fale lecą z prędkością światła, więc echo \
                 z chmury oddalonej o 74 km wraca po mniej niż milisekundzie. Z **czasu powrotu** radar liczy, jak \
                 daleko jest chmura, a z **siły echa** – ile jest w niej wody. Kolorowe punkty w scenie to miejsca, \
                 z których właśnie wróciło echo.\n\n\
                 Obraz na ekranie w kokpicie odświeża się tylko tam, gdzie właśnie przeszła wiązka. Zmień pochylenie \
                 anteny albo zasięg i zobacz, jak wiązka sięga innych części burz. Burze w scenie są mocno pomniejszone.",
            )
            .tl(TlMode::Wx(WxMode::Scan))
            .focus(Part::Radar)
            .plane(wx_flight)
            .e(EP::Tilt, -1.5)
            .e(EP::WRange, 80.0)
            .ctl(Ctl::Slider { field: Field::E(EP::Tilt), label: "Pochylenie anteny", min: -10.0, max: 10.0, unit: "°", scale: 1.0 })
            .ctl(Ctl::Choice { field: Field::E(EP::WRange), label: "Zasięg", options: WX_RANGE }),
            nd_tab(
                "Kolory na ekranie",
                "Radar wysyła przed samolot krótkie impulsy fal radiowych i odbiera ich echo od kropel deszczu. \
                 Z **czasu powrotu** liczy, jak daleko jest chmura, a z **siły echa** – ile jest w niej wody. Obraz \
                 rysuje na ekranie nawigacyjnym (ND) pod trasą.\n\n\
                 **Zielony** – umiarkowany deszcz, **żółty** – silny, **czerwony** – bardzo silny. **Fioletowy** \
                 oznacza turbulencję albo najsilniejsze opady, zwykle z gradem. Przez czerwone i fioletowe \
                 obszary się nie przelatuje.\n\n\
                 Radar widzi **wodę**, nie samą chmurę: krople odbijają fale dużo mocniej niż lód i śnieg. \
                 Turbulencji w czystym, bezchmurnym powietrzu nie widzi wcale.",
            )
            .e(EP::Wx, 1.0)
            .e(EP::Tilt, -1.0),
            nd_tab(
                "Pochylenie anteny",
                "Wiązka radaru rozszerza się z odległością jak światło latarki. Pilot ustawia jej **pochylenie** \
                 (tilt) – liczba w prawym dolnym rogu ekranu.\n\n\
                 Za wysoko – wiązka przechodzi nad mokrą częścią burzy, przez lód, i burza wygląda **niegroźnie**. \
                 Za nisko – trafia w ziemię i ekran zalewają plamy **odbić od terenu**. Przesuń suwak i zobacz oba \
                 błędy.\n\n\
                 Nowsze radary w A320 robią to same: przemiatają kilka kątów, pamiętają pogodę w trzech wymiarach \
                 i usuwają odbicia od ziemi.",
            )
            .e(EP::Wx, 1.0)
            .e(EP::Tilt, -1.0)
            .ctl(Ctl::Slider { field: Field::E(EP::Tilt), label: "Pochylenie anteny", min: -8.0, max: 6.0, unit: "°", scale: 1.0 }),
            nd_tab(
                "Turbulencje (WX+T)",
                "Radar mierzy nie tylko siłę echa, ale też to, jak szybko krople lecą w stronę anteny albo od niej – \
                 tak jak policyjny radar mierzy prędkość auta (**efekt Dopplera**). W spokojnym deszczu wszystkie \
                 krople dryfują razem. W burzy, gdzie powietrze gwałtownie wznosi się i opada, ich prędkości bardzo \
                 się różnią.\n\n\
                 Duże różnice prędkości to **turbulencja**. W trybie **WX+T** ekran maluje ją na **fioletowo**, ale \
                 tylko do ok. 40 NM (74 km) – dalej echo jest za słabe do pomiaru. Wyłącz tryb i porównaj: te same \
                 burze są wtedy czerwone i żółte.\n\n\
                 Radar widzi turbulencję tylko tam, gdzie pada. W czystym, bezchmurnym powietrzu nie ma kropel, \
                 więc nie ma czego mierzyć – takie trzęsienie zaskakuje pilotów bez ostrzeżenia.",
            )
            .e(EP::Wx, 3.0)
            .e(EP::Tilt, -2.5)
            .e(EP::WRange, 80.0)
            .ctl(Ctl::Toggle { field: Field::E(EP::Wxt), label: "Tryb WX+T (turbulencje)" }),
            Tab::new(
                "Uskok wiatru przy podejściu",
                view([-15.67, 0.445, 0.552], [-16.231, 0.282, 0.552]),
                "Pod burzą może powstać gwałtowny prąd powietrza w dół (**mikroburst**): powietrze uderza w ziemię \
                 i rozlewa się na boki. Samolot podchodzący do lądowania najpierw dostaje wiatr w nos i przybywa mu \
                 prędkości. Zaraz potem wpada w prąd w dół i wiatr w ogon – traci prędkość i wysokość tuż nad ziemią. \
                 To bardzo groźne.\n\n\
                 Poniżej ok. 450 m radar sam szuka przed samolotem takiego układu wiatru (**PWS**). Napis **W/S AHEAD** \
                 („uskok przed nami”) na ekranie lotu jest najpierw bursztynowy, a bliżej – czerwony, z komunikatem \
                 głosowym „GO AROUND, WINDSHEAR AHEAD”. Pilot przerywa lądowanie: pełny ciąg, nos w górę i odlot na \
                 drugie okrążenie. Na ekranie nawigacyjnym uskok jest wycinkiem w pasy.\n\n\
                 Wyłącz PWS: samolot wleci w uskok i dopiero tam alarm **WINDSHEAR** z czujników samolotu każe \
                 przerwać lądowanie – niżej i w trudniejszej sytuacji.",
            )
            .inside()
            .focus(Part::Radar)
            .tl(TlMode::Wx(WxMode::Pws))
            .plane(|p| {
                p.air = 1.0;
                p.run = 1.0;
                p.thrust = 0.35;
                p.gear_up = 0.0;
                p.flaps = 1.0;
                p.landing = true;
            })
            .e(EP::Wx, 4.0)
            .ctl(Ctl::Toggle { field: Field::E(EP::PwsOn), label: "PWS – wykrywanie uskoku wiatru" }),
            nd_tab(
                "Omijanie burzy",
                "Na trasie stoi burza. Piloci widzą ją na radarze z daleka i proszą kontrolerów o zgodę na \
                 **zboczenie z trasy**. Wybierają nowy kurs (niebieska przerywana linia) i mijają silne echo \
                 z dużym zapasem – na wysokości przelotowej ok. **35–40 km**.\n\n\
                 Burzę omija się zwykle **od strony, z której wieje wiatr**: z wiatrem leci grad i kowadło burzy. \
                 Nigdy nie leci się nad burzą – rośnie szybciej, niż samolot się wznosi – ani pod nią. Pod burzą \
                 też nie: tam czekają grad, ulewa i gwałtowne prądy w dół.",
            )
            .e(EP::Wx, 2.0)
            .e(EP::Tilt, -1.0),
        ],
    }
}

/* ------------------------------------------------------------------ rejestratory */

fn rec_tab(title: &'static str, v: crate::lesson::View, text: &'static str) -> Tab {
    Tab::new(title, v, text).half().focus(Part::Recorders).plane(|p| p.bare = true)
}

/// Przebieg rejestratorów etapami: na stole przy ogonie (samolot stoi) albo poszukiwania (lot, przekrój tyłu).
fn rec_lab(title: &'static str, m: RecMode, text: &'static str) -> Tab {
    let (eye, target, inside) = crate::rc::view(m, 0);
    let v = View { eye, target, inside, wide: 0.0 };
    let t = Tab::new(title, v, text).focus(Part::Recorders).tl(TlMode::Rec(m));
    if crate::rc::flight(m) {
        t.half().plane(|p| {
            p.air = 1.0;
            p.gear_up = 1.0;
            p.run = 1.0;
            p.thrust = 0.6;
        })
    } else {
        t.plane(|p| p.air = 0.0)
    }
}

fn recorders() -> Module {
    Module {
        id: "rejestratory",
        title: "Rejestratory lotu",
        summary: "Czarne skrzynki: rejestrator parametrów lotu i rozmów w kokpicie, co jest w środku, próby wytrzymałości i odnajdywanie po wypadku",
        icon: icon::RECORD,
        part: Some(Part::Recorders),
        elements: vec![
            el("Rejestrator parametrów (FDR)", "Zapisuje ostatnie 25 godzin lotu: prędkość, wysokość, położenie sterów, pracę silników i setki innych wartości.", [14.45, 0.15, 0.5]),
            el("Rejestrator rozmów (CVR)", "Nagrywa dźwięk w kokpicie: rozmowy pilotów, łączność radiową i ostrzeżenia.", [14.45, 0.15, 0.22]),
            el("Lokalizator podwodny", "Mały walec na przodzie skrzynki. Po zanurzeniu w wodzie przez 90 dni wysyła sygnał, po którym nurkowie znajdują skrzynkę.", [14.27, 0.12, 0.5]),
            el("Nadajnik awaryjny (ELT)", "Skrzynka pod sufitem tylnej części kabiny z anteną na grzbiecie kadłuba. Przy silnym uderzeniu sama się włącza i wysyła przez satelity sygnał z położeniem samolotu do służb ratunkowych.", (crate::model::a320_rec::elt_ant() + Vec3::new(0.0, 0.35, 0.0)).to_array()),
            el("Gródź tylna", "Rejestratory stoją za nią, w tylnej części kadłuba – przy wypadku ta część najczęściej zostaje najmniej zniszczona.", [13.6, 0.35, 0.5]),
        ],
        tabs: vec![
            rec_tab(
                "Czarne skrzynki",
                view([12.4, 0.8, -2.4], [14.4, 0.1, 0.35]),
                "Każdy samolot pasażerski ma dwa **rejestratory lotu**, nazywane czarnymi skrzynkami. W A320 stoją \
                 w tylnej części kadłuba, za tylną grodzią – po wypadku ta część samolotu zwykle zostaje najmniej \
                 zniszczona.\n\n\
                 Mimo nazwy skrzynki są **jaskrawopomarańczowe** z białymi odblaskowymi paskami – tak łatwiej je \
                 znaleźć wśród szczątków. Jedna zapisuje **parametry lotu** (FDR), druga **dźwięk w kokpicie** (CVR).\n\n\
                 Rejestratory pomagają nie tylko po wypadkach. Badacze odtwarzają z nich każdy incydent, a linie \
                 lotnicze na co dzień analizują dane z lotów, żeby wychwycić błędy, zanim dojdzie do czegoś groźnego.",
            ),
            rec_tab(
                "Rejestrator parametrów (FDR)",
                view([13.6, 0.55, -0.6], [14.45, 0.15, 0.5]),
                "**FDR** („flight data recorder”) zapisuje co najmniej **25 ostatnich godzin** lotu – nowsze dane \
                 nadpisują najstarsze. Komputer w przedziale awioniki zbiera wartości z całego samolotu i kilka \
                 razy na sekundę wysyła je do rejestratora.\n\n\
                 To kilkaset parametrów: prędkość, wysokość, kurs, przechylenie, położenie sidesticków, pedałów \
                 i wszystkich sterów, ciąg i temperatury silników, klapy, podwozie, ostrzeżenia. Z takiego zapisu \
                 da się odtworzyć lot sekunda po sekundzie.\n\n\
                 Dane trafiają do **pamięci półprzewodnikowej** (jak w pendrivie) zamkniętej w osobnym, opancerzonym \
                 module – reszta skrzynki może się zniszczyć, ten moduł musi przetrwać.",
            ),
            rec_tab(
                "Rejestrator rozmów (CVR)",
                view([13.6, 0.5, -0.8], [14.45, 0.15, 0.22]),
                "**CVR** („cockpit voice recorder”) nagrywa dźwięk w kokpicie na **czterech ścieżkach**: mikrofon \
                 kapitana, pierwszego oficera, trzeciego fotela i **mikrofon kokpitu** na panelu górnym. Ten ostatni \
                 łapie wszystko: rozmowy, kliknięcia przełączników, ostrzeżenia, a nawet szum silników.\n\n\
                 Starsze rejestratory pamiętały ostatnie **2 godziny**, w samolotach zbudowanych od 2021 r. – \
                 **25 godzin**. Nagranie rusza samo po uruchomieniu samolotu.\n\n\
                 Nagrania z CVR są chronione: służą tylko do wyjaśniania wypadków i incydentów, nie do oceniania \
                 pilotów na co dzień.",
            ),
            rec_lab(
                "Co jest w środku",
                RecMode::Build,
                "Mechanik wyjmuje rejestrator parametrów z samolotu i kładzie go na stole obok ogona. Zdejmiemy \
                 pokrywę, rozłożymy moduł pamięci warstwa po warstwie i pokażemy nadajnik, który pomaga znaleźć \
                 rejestrator pod wodą.",
            ),
            rec_lab(
                "Próby wytrzymałości",
                RecMode::Tests,
                "Zanim nowy typ rejestratora trafi do samolotów, jego moduł pamięci musi przejść ciężkie próby: \
                 uderzenie, przebicie, zgniatanie, pożar i ciśnienie głębin oceanu. Zobacz je po kolei. Po każdej \
                 z nich zapis musi dać się odczytać.",
            ),
            rec_lab(
                "Odnajdywanie po wypadku",
                RecMode::Search,
                "Rejestrator na nic się nie przyda, jeśli nikt go nie znajdzie. Zobaczysz, jak samolot informuje \
                 o swoim położeniu, jak nadajnik awaryjny w ogonie i nadajniki na rejestratorach pomagają odnaleźć \
                 szczątki na lądzie i pod wodą i co dzieje się z rejestratorem w laboratorium.",
            ),
        ],
    }
}

/* ------------------------------------------------------------------ cykl lotu */

/// Samolot na stanowisku lotniska (kurs na południe, nos przy linii stopu).
fn at_stand(t: Tab) -> Tab {
    let [u, v, h] = crate::flight::STAND;
    t.e(EP::Apt, 1.0).e(EP::AptU, u).e(EP::AptV, v).e(EP::AptH, h)
}

fn phase(title: &'static str, v: crate::lesson::View, text: &'static str, label: &'static str, a: Anim) -> Tab {
    at_stand(Tab::new(title, v, text)).ctl(play(label, a))
}

fn flight() -> Module {
    let g = -3.7;
    Module {
        id: "cykl",
        title: "Lotnisko",
        summary: "Stanowisko postojowe, linia wjazdu, droga kołowania i pas startowy",
        icon: icon::ROAD_HORIZON,
        part: None,
        elements: vec![
            el("Stanowisko postojowe", "Miejsce przy terminalu. Samolot staje kołem przednim na linii stopu, a czerwone linie wyznaczają strefę, do której wjeżdżają pojazdy obsługi.", [-8.0, g, -9.0]),
            el("Linia wjazdu", "Żółta linia, po której pilot wjeżdża na stanowisko i z niego wyjeżdża (tyłem, z holownikiem).", [60.0, g, 0.0]),
            el("Droga kołowania", "Droga równoległa do pasa. Samoloty jadą nią między płytą a końcami pasa, ok. 30 km/h.", [123.0, g, -60.0]),
            el("Pas startowy 09/27", "3 km asfaltu z białymi znakami. Numer to kierunek pasa w dziesiątkach stopni: 09 – na wschód, 27 – na zachód.", [303.0, g, 80.0]),
        ],
        tabs: vec![
            at_stand(Tab::new(
                "Od postoju do postoju",
                view([-90.0, 110.0, 130.0], [110.0, -3.0, 0.0]),
                "Samolot zarabia tylko wtedy, gdy lata. A320 robi zwykle **4–6 lotów dziennie**, a między nimi stoi na \
                 ziemi tylko ok. **30–45 minut**: pasażerowie wysiadają i wsiadają, bagaż jest wyładowywany i ładowany, \
                 kabina sprzątana, a samolot tankowany.\n\n\
                 To małe lotnisko z jednym pasem. Cały lot – od wypychania po wjazd na stanowisko – pokazuje rozdział \
                 „Lot krok po kroku”. Czas kołowania i przelotu jest w nich skrócony.",
            ))
            .plane(|p| {
                p.door = 1.0;
                p.apu = 1.0;
            }),
            phase(
                "Wypychanie i rozruch",
                view([-42.0, 16.0, 34.0], [-6.0, -2.0, 0.0]),
                "Samolot stoi nosem do terminalu, a **nie ma biegu wstecznego** – odwracacze ciągu przy budynku byłyby \
                 niebezpieczne. Dlatego z miejsca wypycha go **holownik** podpięty dyszlem do koła przedniego.\n\n\
                 Przed ruszeniem zapala się czerwony **beacon** – znak dla ludzi na płycie, że samolot zaraz ruszy. \
                 W czasie wypychania piloci uruchamiają **silniki** sprężonym powietrzem z APU. Gdy oba pracują, holownik \
                 odczepia się i odjeżdża, a samolot rusza o własnych siłach.",
                "Wypychanie",
                Anim::Pushback,
            ),
            phase(
                "Kołowanie i start",
                view([34.0, 9.0, 34.0], [-6.0, -1.0, 0.0]),
                "Samolot dojeżdża drogą kołowania do **końca pasa** i staje przy linii oczekiwania. Na pas może wjechać \
                 dopiero po zgodzie wieży.\n\n\
                 Na pasie piloci przestawiają dźwignie ciągu do oporu (**TOGA**). A320 przyspiesza o ok. 8 km/h co \
                 sekundę. Po **V1** start trzeba dokończyć, nawet gdyby zawiódł silnik – A320 poleci na jednym. Przy \
                 **VR** (ok. 270 km/h) pilot ciągnie sidestick, nos idzie w górę i po kilku sekundach koła odrywają się \
                 od pasa. Rozbieg trwa ok. 35 sekund i ma ok. 1,5 km.",
                "Start",
                Anim::Takeoff,
            ),
            phase(
                "Przelot",
                view([-30.0, 7.0, 40.0], [0.0, 0.0, 0.0]),
                "Po ok. 20 minutach wznoszenia A320 dolatuje na **wysokość przelotową** – zwykle 10–12 km. Leci tam \
                 z prędkością ok. **830 km/h**, a prowadzi go **autopilot** według trasy wpisanej przed startem.\n\n\
                 Piloci w tym czasie pilnują trasy, pogody (radaru) i zapasu **paliwa**, rozmawiają z kolejnymi \
                 kontrolerami. W godzinę lotu A320 spala ok. 2,5 tony paliwa.",
                "Przelot",
                Anim::Cruise,
            ),
            phase(
                "Podejście i lądowanie",
                view([-40.0, 4.0, 28.0], [0.0, -1.0, 0.0]),
                "Do pasa samolot schodzi po prostej, nachylonej o **3°** – prowadzą go sygnały radiowe systemu **ILS**. \
                 Ma wysunięte klapy (FULL) i wypuszczone podwozie, leci ok. 250 km/h.\n\n\
                 Kilka metrów nad pasem pilot przestawia ciąg na bieg jałowy i lekko podnosi nos (**wyrównanie**). Po \
                 przyziemieniu stają **spoilery**, otwierają się **odwracacze ciągu**, a hamulce automatyczne zwalniają \
                 samolot. Na końcu samolot zjeżdża z pasa, a piloci gaszą światła lądowania.",
                "Lądowanie",
                Anim::Landing,
            ),
            phase(
                "Wjazd na stanowisko",
                view([-46.0, 18.0, -26.0], [-4.0, -2.0, 0.0]),
                "Z pasa samolot kołuje drogą równoległą do płyty i wjeżdża na stanowisko **po żółtej linii**. Przed \
                 nosem świeci tablica systemu dokowania: pokazuje, czy samolot jedzie środkiem i ile metrów zostało do \
                 linii stopu.\n\n\
                 Po zatrzymaniu piloci wyłączają **silniki**. Gdy przestaną się kręcić, gaśnie beacon – to sygnał, że \
                 obsługa może podejść do samolotu. Podjeżdża rękaw, drzwi się otwierają i zaczyna się przygotowanie \
                 do kolejnego lotu.",
                "Wjazd",
                Anim::Arrival,
            ),
        ],
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn scenarios_are_all_on_the_list() {
        let t = super::topic();
        for m in &t.modules {
            let left: Vec<_> = m.tabs.iter().skip(1).map(|x| x.title).collect();
            assert!(left.is_empty(), "„{}” – poza listą scenariuszy: {left:?}", m.id);
            assert!(!m.elements.is_empty(), "„{}” bez podpisów", m.id);
        }
        assert_eq!(t.scenario_count(), 137);
        assert_eq!(t.scenario_order().count(), 137);
        // adres `podzespół:0` i `rozdział:n` nie może być dwuznaczny
        assert!(t.scenarios.iter().all(|c| t.module(c.id).is_none() && !c.items.is_empty()));
    }
}
