//! Moduł „Kadłub i kabina”: przekrój samolotu (prawa połowa zdjęta) – kokpit, kabina, ładownie, konstrukcja,
//! ciśnienie i klimatyzacja, dekompresja, woda, załadunek i ochrona przed pożarem.

use glam::Vec3;

use crate::fus::FusMode;
use crate::lesson::{view, Ctl, Element, Field, Module, Tab, EP};
use crate::model::a350::{Part, FUS_DY, FWD, PAX_DOORS};
use crate::model::cabin::layout::CREW_REST_AFT;
use crate::model::cabin::{AFT_HOLD_X, BULKHEAD_X, BULK_X, FWD_HOLD_X, WATER_X};
use crate::story::Story;
use crate::ui::theme::icon;

fn run() -> Ctl {
    Ctl::Run { field: Field::E(EP::Run), label: "Rozpocznij", label_on: "Zatrzymaj" }
}

/// Zakładka w przekroju (zdjęta prawa połowa samolotu).
fn sec(t: Tab) -> Tab {
    let mut t = t.focus(Part::Fuselage);
    // dekompresję oglądamy z fotela w zamkniętej kabinie – bez przekroju
    t.half = if t.view.inside { 0.0 } else { 1.0 };
    t
}

fn story(mut t: Tab, m: FusMode) -> Tab {
    t.story = Some(Story::Fus(m));
    t.ctl(run())
}

fn flight(t: Tab) -> Tab {
    t.plane(|p| {
        p.air = 1.0;
        p.gear_up = 1.0;
        p.thrust = 0.6;
    })
}

fn elements() -> Vec<Element> {
    let el = |name, desc, at: [f32; 3]| Element { name, desc, at: Vec3::from_array(at) };
    vec![
        el("radar pogodowy", "Pod opływową osłoną obraca się płyta anteny. Przeszukuje przestrzeń przed samolotem i pokazuje opady na ekranie nawigacyjnym w kokpicie.", [-36.0 + FWD, -0.35 + FUS_DY, 0.3]),
        el("gródź przednia", "Płaska, usztywniona ściana, od której z przodu zaczyna się szczelna część kadłuba. Przed nią, pod osłoną radaru, jest zwykłe ciśnienie zewnętrzne.", [-35.4 + FWD, 0.4 + FUS_DY, 0.3]),
        el("przedział awioniki", "Pod podłogą, tuż za wnęką podwozia przedniego, stoją regały z komputerami samolotu: do sterowania, nawigacji, łączności i prowadzenia lotu. Każdy komputer to skrzynka, którą wsuwa się na półkę i wymienia w kilka minut.", [-28.75, -2.8 + FUS_DY, 0.3]),
        el("odpoczynek pilotów", "Mały przedział nad wejściem przy drzwiach 1, tuż za kokpitem: przedsionek z fotelem i dwie koje – piloci odpoczywają na zmianę w długich lotach. Wchodzi się do niego przez drzwi obok drzwi kokpitu i strome schody. Przedział jest tuż pod dachem kadłuba i bardzo niski – ok. 0,7 m.", [-28.6, 1.6, 0.3]),
        el("pierwsza klasa", "Tuż za pierwszymi drzwiami są tylko dwa rzędy po trzy miejsca (1-1-1) – 6 osobnych apartamentów ze ściankami i drzwiami. Fotel rozkłada się w szerokie łóżko, a rzędy są co ok. 2,1 m.", [PAX_DOORS[0] + 4.0, 0.9, 0.3]),
        el("klasa biznes", "52 fotele w układzie 1-2-1, w dwóch częściach: przed drugimi drzwiami i za nimi. Fotele stoją skośnie jak jodełka – z każdego można wyjść prosto do przejścia – i rozkładają się w płaskie łóżka.", [PAX_DOORS[1] - 5.0, 0.9, 0.3]),
        el("klasa premium", "40 szerszych foteli w układzie 2-4-2, z podnóżkiem i większym ekranem. Rzędy są co ok. 1 m (40 cali).", [PAX_DOORS[1] + 12.0, 0.8, 0.3]),
        el("klasa ekonomiczna 3-3-3", "140 foteli, po dziewięć w rzędzie (3-3-3), rzędy co ok. 84 cm (33 cale). Nad fotelami są schowki na bagaż podręczny: po bokach i pośrodku.", [PAX_DOORS[2] + 8.0, 0.75, 0.3]),
        el("kuchnie i toalety", "Przy każdych drzwiach są kuchnie – z wózkami, piekarnikami i ekspresami – i toalety podciśnieniowe: razem 13 kuchni i 10 toalet. Na składanych fotelach przy drzwiach siada do startu i lądowania 14 osób personelu.", [PAX_DOORS[2] - 1.5, -1.08 + 2.3, 0.3]),
        el("odpoczynek personelu", "Nad sufitem i schowkami tylnej kabiny, tuż przed drzwiami 4, jest przedział z sześcioma kojami dla personelu pokładowego – na lotach trwających kilkanaście godzin pracuje się na zmiany. Wchodzi się do niego z przejścia przy drzwiach 4: przez drzwi zamykane na kod i strome schody do przedsionka ze schowkami na rzeczy osobiste, a dalej za zasłoną są koje – z pasami, lampkami do czytania, zasłonami i maskami tlenowymi. W środku jest tylko ok. 0,7 m wysokości – do koi się wczołguje. Przedział leży nad schowkami, więc pasażerowie pod nim mają schowki na tej samej wysokości co w reszcie kabiny.", [(CREW_REST_AFT[0] + CREW_REST_AFT[1]) / 2.0, 1.6, 0.3]),
        el("kanał klimatyzacji i wiązki kabli", "Nad sufitem biegnie główny kanał klimatyzacji. Co kilka metrów odchodzą od niego odgałęzienia do nawiewów nad schowkami. Po bokach, w korytkach, biegną wiązki kabli – z lewej i prawej osobno, żeby jedno uszkodzenie nie przecięło obu kopii instalacji.", [-6.0, 2.85 + FUS_DY, 0.3]),
        el("podłoga i belki podłogi", "Płyty podłogi leżą na poprzecznych belkach, podpartych od spodu słupkami. W podłodze są szyny do mocowania foteli – linia lotnicza może zmienić układ kabiny.", [-12.5, -1.08 - 0.35, 0.3]),
        el("ładownia przednia", "Ma 20 m długości i mieści 24 kontenery LD3 (po dwa obok siebie). Kontenery wjeżdżają przez drzwi w prawym boku i jadą po rolkach w podłodze. Ładownia jest szczelna i ogrzewana. Ma czujniki dymu i instalację gaśniczą.", [(FWD_HOLD_X.0 + FWD_HOLD_X.1) / 2.0, -2.3, 0.3]),
        el("woda pitna", "Dwa zbiorniki po ok. 550 l pod podłogą za ładownią luzem. Nad wodą jest sprężone powietrze ze sprężarki przy tylnej grodzi – wypycha wodę do kuchni i umywalek bez pompy. Przed lotem napełnia się je z wozu przez panel w spodzie kadłuba.", [WATER_X, -1.05, 0.3]),
        el("rury pod podłogą", "Między podłogą kabiny a stropem ładowni biegną wzdłuż całego samolotu trzy rury: woda pitna w białej otulinie (przy drzwiach grzana taśmą), szara woda z umywalek i zlewów oraz pośrodku błyszcząca rura ścieków, w której przy spłukaniu panuje podciśnienie. Do każdej kuchni i toalety odchodzą od nich krótkie odgałęzienia przez podłogę.", [-12.0, -1.08 - 0.28, 0.3]),
        el("maszty odpływowe", "Dwie małe płetwy pod kadłubem – z przodu i z tyłu. Wylatuje przez nie szara woda z umywalek i zlewów i rozpyla się w powietrzu za samolotem. Są podgrzewane prądem, więc nie zamarzają nawet w mrozie na dużej wysokości.", [crate::model::cabin::plumbing::MASTS[0], -4.1, 0.3]),
        el("centropłat (zbiornik centralny)", "Środkowa część skrzydła – mocna skrzynia, która przechodzi przez kadłub pod podłogą kabiny i łączy oba skrzydła. W środku mieści centralny zbiornik paliwa.", [-4.6, -0.55, 0.3]),
        el("wnęka podwozia i belka kilowa", "Za tylnym dźwigarem centropłatu chowają się oba podwozia główne. Wnęka to wielki otwór w spodzie, więc obciążenia kadłuba przejmuje belka kilowa w osi kadłuba.", [2.4, -3.6, 0.3]),
        el("ładownia tylna", "Druga ładownia na kontenery, za wnęką podwozia, z własnymi drzwiami w prawym boku. Ma 16 m długości i mieści 20 kontenerów LD3.", [(AFT_HOLD_X.0 + AFT_HOLD_X.1) / 2.0, -2.3, 0.3]),
        el("bagaż luzem", "Za tylną ładownią jest mała ładownia na bagaż bez kontenerów, z małymi drzwiami w lewym boku – na rzeczy ładowane w ostatniej chwili, np. wózki dziecięce. Od kabiny oddziela ją siatka.", [(BULK_X.0 + BULK_X.1) / 2.0, -1.15 + FUS_DY, 0.3]),
        el("zbiorniki ścieków", "Dwa zbiorniki po ok. 350 l za ładownią luzem, do których toalety zasysają ścieki rurą podciśnieniową. Na górze mają separator, który wypuszcza za burtę samo powietrze, i dysze płukania, z boku czujniki poziomu, a na dole zawory spustowe. Przed nimi stoi generator podciśnienia – dmuchawa, która ssie, gdy samolot jest na ziemi albo nisko. Po locie wóz do toalet opróżnia zbiorniki przez panel w spodzie kadłuba.", [crate::model::cabin::WASTE_X, -1.35 + FUS_DY, 0.3]),
        el("butle gaśnicze ładowni", "Dwie czerwone butle pod podłogą tuż za przednią ładownią. Pierwsza w kilkadziesiąt sekund wypełnia ładownię gazem, druga przez reduktor dopuszcza go powoli przez kilka godzin. Zawory kierujące posyłają gaz do ładowni przedniej albo tylnej – tam, gdzie czujniki wykryły dym.", [crate::model::cabin::fire::BOTTLE_X, -1.9, 0.3]),
        el("czujniki dymu w ładowniach", "W stropie każdej ładowni wiszą pary czujników dymu. Alarm w kokpicie zapala się, gdy dym wyczują oba czujniki z pary – jeden mógłby się pomylić. Pod stropem biegnie też rura gaśnicza z dyszami.", [-20.0, -1.6, 0.3]),
        el("gródź ciśnieniowa", "Kopuła, która z tyłu zamyka szczelną część kadłuba. Jest wypukła jak dno puszki z napojem – taki kształt najlepiej znosi ciśnienie. Od tyłu usztywniają ją promieniowe żebra, a na obwodzie łączy się z kadłubem mocnym pierścieniem.", [BULKHEAD_X + 0.4, 0.55 + FUS_DY, 0.3]),
        el("ogon za grodzią", "Za grodzią ciśnieniową ogon nie jest szczelny. Mocne wręgi niosą tu okucia, na których wisi statecznik pionowy, i oś obrotu oraz śrubę trymera statecznika poziomego. Wzdłuż ścian biegną przewody hydrauliczne dwóch układów (zielony i żółty) do siłowników sterów i wiązki kabli, a przy spodzie – osłonięty przewód paliwa do APU. Mechanik dostaje się tu przez luk w spodzie ogona i chodzi po pomoście.", [29.0, 0.9 + FUS_DY, 0.3]),
        el("gródź ogniowa APU", "Tytanowa ściana oddziela przedział APU od reszty ogona, żeby ewentualny pożar nie przeszedł dalej.", [33.2, 1.15 + FUS_DY, 0.3]),
    ]
}

pub fn fuselage() -> Module {
    Module {
        id: "kadlub",
        title: "Kadłub i kabina",
        summary: "Przekrój samolotu: kokpit, kabina, ładownie, konstrukcja, ciśnienie i klimatyzacja, dekompresja, woda, załadunek i ochrona przed pożarem",
        icon: icon::AIRPLANE_IN_FLIGHT,
        part: Some(Part::Fuselage),
        elements: elements(),
        tabs: vec![
            sec(Tab::new(
                "Kadłub od środka",
                view([-4.0, 7.0, -78.0], [-2.0, -0.5, 0.0]),
                "Samolot jest przecięty wzdłuż na pół – prawą połowę zdjęliśmy, żeby zajrzeć do środka. Kadłub A350-1000 to rura o długości prawie **74 m** i średnicy ok. **6 m**. **Podłoga** dzieli ją na dwa piętra: na górze jest kabina pasażerska, a na dole ładownie, instalacje i schowane podwozie.

W nosie, pod opływową osłoną, kryje się **radar pogodowy**. Za nim stoi **gródź przednia** – szczelna ściana, od której zaczyna się część kadłuba trzymająca ciśnienie. Dalej jest **kokpit**, a pod nim pomieszczenie z komputerami samolotu (tzw. **przedział awioniki**). Nad kabiną, tuż za kokpitem, piloci mają małą sypialnię na odpoczynek w długich lotach.

Kabina ma układ z dokumentacji Airbusa na najdłuższe trasy – **238 miejsc w czterech klasach**. Od przodu: **pierwsza klasa** (6 apartamentów, po trzy w rzędzie), **klasa biznes** (52 fotele rozkładane w łóżka, po cztery w rzędzie), **premium** (40 szerszych foteli, po osiem w rzędzie) i **ekonomiczna** (140 foteli, po dziewięć w rzędzie). Przy każdych drzwiach są kuchnie, toalety i składane fotele personelu.

Pod podłogą są dwie **ładownie** na bagaż. Między nimi przechodzi **centropłat** – środkowa część skrzydła, która łączy oba skrzydła i jest zarazem zbiornikiem paliwa – a za nim **wnęka podwozia**. Z tyłu kabinę zamyka kopulasta **gródź tylna**. Za nią, w zwężającym się ogonie, nie ma już ciśnienia – są tam okucia usterzenia, mechanizm poruszający statecznikiem, przewody do sterów i **APU**. Nad sufitem tylnej kabiny, tuż przed drzwiami 4, śpi na zmiany personel pokładowy – wchodzi się tam stromymi schodami zza drzwi przy przejściu.",
            ))
            .spot([-12.0, 2.6, 0.5]),
            sec(Tab::new(
                "Konstrukcja kadłuba",
                view([-5.5, 3.0, -11.0], [-12.5, -0.8, 1.5]),
                "Tym razem z kadłuba zniknęło całe wyposażenie – fotele, ściany kabiny, kuchnie i kontenery – i został sam **szkielet**. Każdy rodzaj elementu ma inny kolor.

Szkielet tworzą dwa rodzaje usztywnień. **Wręgi** (zielononiebieskie) to poprzeczne pierścienie co ok. 64 cm – trzymają okrągły kształt rury. W przekroju wyglądają jak litera I: wąska ścianka i szersza półka od środka. **Podłużnice** (złote) to długie listwy biegnące wzdłuż, z przekrojem jak litera Ω przyklejoną do poszycia. Nie pozwalają cienkiemu poszyciu się pofałdować, gdy kadłub ugina się w locie.

Każdy otwór w kadłubie osłabia go, więc trzeba go wzmocnić. Wokół drzwi pasażerskich i drzwi ładowni są mocne **ramy** (pomarańczowe): grubsze wręgi po bokach i belki – progi – nad otworem i pod nim. Wręgi i podłużnice kończą się na ramie i nie przechodzą przez otwór. W pasie okien zamiast podłużnic każde okno ma własną **ramę okna** (niebieską).

Przy drzwiach pasażerskich na wręgach krawędziowych siedzą **okucia** (po sześć z każdej strony): zamknięte drzwi pod ciśnieniem opierają się na nich jak korek w butelce. Nad i pod rzędem okien biegną wzdłuż belki **pasa okien**.

Na wręgach leżą poprzeczne **belki podłogi** (fioletowe), a na nich płyty podłogi. W ładowniach belki podpierają od spodu skośne słupki przy burtach. Na podłodze biegną wzdłuż **szyny foteli** – fotele są do nich przykręcone, więc linia lotnicza może zmienić układ kabiny. Podłoga ładowni ma własne belki i **tory z rolkami**, po których kontenery wjeżdżają na swoje miejsca.

Tam, gdzie chowa się podwozie, kadłub ma od spodu wielki otwór. Obciążenia przenosi tam mocna belka biegnąca wzdłuż dołu kadłuba – **belka kilowa** (różowa, jak kil łodzi). Część kadłuba trzymającą ciśnienie zamykają z przodu i z tyłu dwie **grodzie** (też różowe), a przez środek, pod podłogą, przechodzi skrzynia centropłatu z dwoma **dźwigarami** (zielonymi) – to główne belki skrzydła. W środku skrzyni są **żebra** z dużymi otworami (lżejsze, a paliwo przepływa przez nie swobodnie), a pokrycia od środka usztywniają podłużnice. Nad schowanymi kołami jest szczelny strop wnęki podwozia na belkach, a za wnęką – usztywniona ściana. Podobna szczelna skrzynia otacza z boków i od góry wnękę podwozia przedniego pod kokpitem.

W A350 poszycie kadłuba składa się z wielkich płyt z **kompozytu węglowego** – na każdy odcinek kadłuba przypadają cztery: góra, dwa boki i spód. Ciemne pasy wzdłuż to **szwy płyt**, a ciemne pierścienie w poprzek – **złącza odcinków**: kadłub składa się z kilku gotowych „beczek” zbudowanych w różnych fabrykach i połączonych na linii montażowej. Kompozyt nie rdzewieje i lepiej znosi tysiące „nadmuchań” kadłuba w kolejnych lotach. Dzięki temu w kabinie może być wyższe ciśnienie i bardziej wilgotne powietrze niż w starszych samolotach.",
            ))
            .plane(|p| p.bare = true)
            .spot([-8.0, 1.5, 2.6]),
            flight(story(
                sec(Tab::new(
                    "Ciśnienie i klimatyzacja",
                    view([-15.0, 15.0, -24.0], [-6.0, -1.2, 3.0]),
                    "Na wysokości 12 km powietrze jest bardzo rzadkie – ma pięć razy mniejsze ciśnienie niż przy ziemi – i mroźne: ok. −56 °C. Dlatego kabina jest **szczelna**, a do środka przez cały lot trzeba wtłaczać świeże powietrze: ogrzane albo schłodzone, oczyszczone i pod ciśnieniem.

Przebieg pokazuje krok po kroku całą drogę powietrza w skróconym locie – od startu do lądowania. Zaczyna się w silniku: część sprężonego tam, gorącego powietrza zostaje odebrana (to tzw. **upust**). Potem przechodzi przez dwa **pakiety klimatyzacji** pod kadłubem. W każdym są **wymienniki ciepła**, chłodzone powietrzem zza burty, i **maszyna chłodząca** – sprężarka, turbina i wentylator na jednym wale. Powietrze rozpręża się w turbinie i robi się zimne, a **oddzielacz** wyłapuje z niego wodę.

W **mieszalniku** świeże powietrze łączy się z powietrzem z kabiny, które **wentylator recyrkulacji** przepycha przez **filtry HEPA**. Rurami w bokach kadłuba mieszanka płynie do **kanału nad sufitem**, a **zawory trim** dodają do każdej strefy kabiny odrobinę gorącego powietrza, żeby każda miała swoją temperaturę. Z nawiewów nad schowkami powietrze opada do **kratek przy podłodze** i uchodzi na zewnątrz przez **zawór wylotowy**.

Ciśnienie w kabinie nie bierze się z „pompowania do pełna”. Do kabiny wpływa stale mniej więcej tyle samo powietrza, a zawór wylotowy decyduje, ile go wypuścić: im bardziej przymknięty, tym wyższe ciśnienie w środku. W przelocie A350 utrzymuje w kabinie ciśnienie jak na wysokości ok. 1800 m. Na każdy metr kwadratowy ścian kabiny powietrze w środku naciska wtedy siłą ok. 6 ton. Przed lądowaniem automat powoli wyrównuje ciśnienie z lotniskiem, a gdyby zawiódł, w tylnej grodzi czekają **zawory bezpieczeństwa**.

Ekran ECAM w rogu pokazuje strony, na które patrzą piloci: **BLEED** (upust i pakiety), **COND** (temperatury stref) i **CAB PRESS** (ciśnienie w kabinie).",
                )),
                FusMode::Press,
            ))
            .plane(|p| p.aircon = true)
            .spot([-6.6, -3.6, 1.6]),
            flight(story(
                sec(Tab::new(
                    "Dekompresja",
                    {
                        // na stojąco w przejściu na początku kabiny premium (za przegrodą), twarzą do tyłu:
                        // widać fotele przy oknach i panele nad nimi, z których wypadają maski
                        let mut v = view([PAX_DOORS[1] + 9.6, 0.62, -1.36], [PAX_DOORS[1] + 13.6, -0.12, -2.05]);
                        v.inside = true;
                        v
                    },
                    "Stoisz na początku kabiny klasy premium, nad skrzydłem. Samolot leci na wysokości 12,5 km, a w kabinie ciśnienie jest jak na ok. 1800 m. Po kilku sekundach kabina nagle traci szczelność – to **dekompresja**. Przyczyną może być np. uszkodzona uszczelka drzwi albo pęknięcie poszycia. W nowoczesnych samolotach zdarza się to bardzo rzadko.

Powietrze ucieka z kabiny w ułamku sekundy. Gwałtownie się przy tym ochładza, a para wodna zamienia się w **mgłę**, która po chwili znika. Gdy ciśnienie w kabinie spadnie do takiego, jak na wysokości ok. 4 km, z paneli nad fotelami same wypadają **maski tlenowe**. Pociągnięcie maski uruchamia mały **generator tlenu**, który daje tlen przez ok. 12–15 minut.

Najważniejsza zasada: **najpierw maska dla siebie, potem dla dziecka**. Bez tlenu na tej wysokości człowiek ma tylko kilkanaście sekund, zanim straci zdolność rozsądnego działania.

Piloci zakładają maski i od razu sprowadzają samolot na ok. 3 km – to **zniżanie awaryjne**. Ramka pokazuje wysokość lotu, ciśnienie w kabinie i to, ile sekund zostaje bez tlenu.",
                )),
                FusMode::Decomp,
            ))
            .spot([PAX_DOORS[1] + 10.8, 0.6, -1.8]),
            flight(story(
                sec(Tab::new(
                    "Woda i toalety",
                    view([2.0, 9.0, -30.0], [2.0, -1.4, 0.6]),
                    "Na pokładzie są trzy osobne instalacje: **woda pitna** do kuchni i umywalek, **szara woda** – zużyta woda z umywalek i zlewów – oraz **ścieki** z toalet. Pod podłogą kabiny biegną obok siebie trzy rury, każda na swojej wysokości: najbliżej burty woda pitna (w białej otulinie), obok szara rura odpływów, a bliżej środka błyszcząca rura ścieków.

**Woda pitna** – ok. 1100 litrów – jest w dwóch zbiornikach pod podłogą z tyłu kadłuba, za ładownią na bagaż luzem. Nie ma tu pompy: **sprężarka** przy tylnej grodzi tłoczy nad wodę powietrze, a ono wypycha wodę rurą aż do przodu kabiny. Przy każdej kuchni i toalecie odchodzi od niej pion z **zaworem odcinającym**, a pod każdą umywalką jest mały **podgrzewacz**. W najzimniejszych miejscach, przy drzwiach i przy poszyciu, rury grzeje **taśma grzewcza**.

**Szara woda** nie wraca do zbiorników. Spływa do jednego z dwóch **masztów odpływowych** pod kadłubem – przedniego albo tylnego. Maszty są podgrzewane, więc woda nie zamarza i rozpyla się w powietrzu za samolotem.

**Toalety** są podciśnieniowe. Spłukanie zużywa ok. 0,2 litra wody. Gdy otwiera się zawór pod muszlą, zawartość zostaje zassana rurą do dwóch **zbiorników ścieków** – w locie dzięki różnicy ciśnień między kabiną a rzadkim powietrzem za burtą, a na ziemi i nisko dzięki **generatorowi podciśnienia**. Ścieków nigdy nie wyrzuca się w powietrzu: po locie zbiorniki opróżnia wóz do toalet przez **panel obsługi** w spodzie kadłuba.

Przebieg prowadzi przez cały skrócony lot: od napełnienia wody, przez kuchnię, umywalkę i spłukanie toalety, do opróżnienia zbiorników i spuszczenia wody przed mroźną nocą. Ramka z liczbami pokazuje, ile jest wody i ścieków, co zasysa ścieki i co pokazuje personelowi panel przy drzwiach.",
                )),
                FusMode::Water,
            ))
            .spot([WATER_X, -1.2, 0.8]),
            story(
                {
                    let mut t = Tab::new(
                        "Ładownie i załadunek",
                        view([-6.0, 4.5, 58.0], [-6.0, -4.2, 6.0]),
                        "Pod podłogą kabiny są dwie ładownie: **przednia** przed skrzydłem (24 kontenery) i **tylna** za podwoziem (20 kontenerów), a za nią mała ładownia na bagaż luzem. Bagaż i ładunek jadą w specjalnych **kontenerach** (LD3), które z jednej strony są ścięte, żeby pasowały do zaokrąglonego kadłuba. Tym razem widać prawą połowę samolotu, bo to w prawym boku są **drzwi ładowni**.

Kontenery przywozi mały ciągnik z **wózkami**. Kontener zsuwa się z wózka na platformę podnośnika, platforma unosi go do progu, a kontener wjeżdża przez drzwi i jedzie po **rolkach** w podłodze na swoje miejsce, gdzie blokują go zaczepy.

Kolejność nie jest przypadkowa: ładownię zapełnia się od jej końca, a każdy kontener ma swoje miejsce w **planie załadunku**. Od tego, jak ciężar rozłoży się między przodem a tyłem, zależy **środek ciężkości** samolotu.",
                    )
                    .focus(Part::Fuselage);
                    t.half = -1.0;
                    t
                },
                FusMode::Cargo,
            )
            .spot([-17.0, -2.0, -2.6]),
            flight(story(
                sec(Tab::new(
                    "Pożar w ładowni",
                    view([-26.0, 6.0, -18.0], [-12.0, -1.8, 0.5]),
                    "Ładownie są pod podłogą, zamknięte i niewidoczne dla załogi, a w samolocie nie da się „zjechać na pobocze”. Dlatego mają własną ochronę, która działa w kilku krokach: **wykryć**, **odciąć powietrze**, **udusić ogień** i **dolecieć** na lotnisko.

**Czujniki dymu** wiszą w stropie ładowni parami, na dwóch niezależnych obwodach – alarm zapala się, gdy dym wyczują oba. W kokpicie rozlega się dzwonek, a ekran ECAM pokazuje komunikat i listę czynności. Zawory na wlocie i wylocie **wentylacji** ładowni się zamykają, a wentylator wyciągu staje: ładownia staje się szczelnym pudłem o **ognioodpornych ścianach**.

Pod podłogą, tuż za przednią ładownią, stoją dwie czerwone **butle gaśnicze**. Gdy pilot wciśnie **DISCH**, ładunek w głowicy pierwszej butli przebija membranę, a **zawór kierujący** posyła gaz do ładowni, w której jest dym. Rura biegnie pod stropem ładowni, a **dysze** rozpylają gaz nad kontenerami: w kilkadziesiąt sekund w ładowni robi się ok. 5% gazu. Druga butla przez **reduktor** dopuszcza gaz małym strumieniem i przez kilka godzin trzyma co najmniej 3%.

Gaz **dusi** pożar, ale go całkiem nie gasi. Samolot leci więc na najbliższe odpowiednie lotnisko, a trasę nad oceanem planuje się tak, żeby lotnisko zawsze było bliżej, niż starczy gazu. Po lądowaniu ładownię otwiera dopiero straż pożarna.

Ramka z liczbami pokazuje stężenie gazu, stan czujników, wentylacji i obu butli oraz czas do lądowania i zapas gazu.",
                )),
                FusMode::Fire,
            ))
            .plane(|p| p.fire = true)
            .spot([-13.5, -1.5, 0.8]),
        ],
    }
}
