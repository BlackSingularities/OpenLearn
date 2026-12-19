//! Kadłub A320 od środka (jak w dawnej wersji): przebiegi etapami – droga powietrza klimatyzacji i ciśnienie
//! w kabinie w skróconym locie oraz nagła dekompresja z maskami tlenowymi i zniżaniem awaryjnym. Liczby A320:
//! przelot na FL370, kabina najwyżej ok. 8000 ft (na pułapie FL398), różnica ciśnień do 8,06 psi, zawory
//! bezpieczeństwa przy 8,6 psi, maski wypadają przy kabinie na 14 000 ft, zniżanie awaryjne do FL100.

use glam::Vec3;

use crate::model::a320::pt;
use crate::model::a320_air as air;
use crate::story::{sm, st, stage_at, total, Stage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FusMode {
    Press,
    Decomp,
    Water,
    Cargo,
    Fire,
}

const PRESS: &[Stage] = &[
    st("Upust z silnika", [255, 90, 31], 7.0, "Powietrze do kabiny pochodzi ze sprężarki silnika. Kanały w obudowie zbierają je z jednego z dwóch miejsc: zwykle ze środka sprężarki wysokiego ciśnienia (5. stopień), a gdy silnik pracuje słabo i ciśnienie jest tam za niskie – z jej końca (9. stopień). Takie powietrze ma 200–400 °C. W pylonie przechodzi przez chłodnicę owiewaną zimnym powietrzem z wentylatora i wychodzi z niej mające ok. 200 °C. Dalej rura biegnie wzdłuż przedniej krawędzi skrzydła do kadłuba."),
    st("Pakiety klimatyzacji", [226, 232, 240], 7.0, "Pod kadłubem, w owiewce pod środkową częścią skrzydła, stoją dwa pakiety klimatyzacji – tu widać prawy. Zawór na wejściu dawkuje, ile powietrza wpływa. Gorące powietrze oddaje najpierw ciepło w wymienniku – bloku z cienkimi kanałami, przez które z drugiej strony płynie lodowate powietrze zassane wlotem w spodzie owiewki. Potem trafia do maszyny chłodzącej: sprężarka jeszcze je ściska, a w turbinie gwałtownie się rozpręża i mocno ochładza – jak spray, który robi się zimny, gdy się go używa. Turbina kręci przy tym sprężarką i wentylatorem. Na końcu skraplacz i oddzielacz wyłapują krople wody."),
    st("Mieszalnik i recyrkulacja", [167, 139, 250], 7.0, "Przed środkową częścią skrzydła, pod podłogą, stoi mieszalnik – walec, tu przecięty na pół. Zimne, świeże powietrze z pakietów miesza się w nim z powietrzem z kabiny – mniej więcej 60 na 40. To powietrze zasysają spod podłogi dwa wentylatory recyrkulacji, a wcześniej przechodzi ono przez filtry HEPA – takie jak w szpitalach, zatrzymujące m.in. bakterie i wirusy. Dzięki temu pakiety mogą brać z silników mniej powietrza, a samolot spala mniej paliwa."),
    st("Nawiew i temperatura w strefach", [34, 211, 238], 14.0, "Z mieszalnika powietrze płynie rurami w ścianach kadłuba w górę, do kanałów nad sufitem. A320 ma trzy strefy: kokpit, przód i tył kabiny. Piloci obracają pokrętła COCKPIT, FWD CABIN i AFT CABIN na panelu AIR nad głowami. Tu kokpit dostaje cieplej, a kabina chłodniej – strona COND na ekranie pokazuje, jak strefy dochodzą do nowych nastaw. Pakiety dają powietrze dla najchłodniejszej strefy, a do pozostałych zawory trim – pomarańczowe, przy mieszalniku – dodają odrobinę gorącego powietrza prosto z silnika."),
    st("Kabina", [224, 242, 254], 7.0, "Szczeliny przy suficie wdmuchują powietrze, które opada wzdłuż ścian, płynie obok pasażerów i uchodzi kratkami przy podłodze. Powietrze płynie w poprzek kabiny, a nie wzdłuż niej, więc mniej przenosi się między rzędami. Całe powietrze w kabinie wymienia się co ok. 3 minuty. Jest przy tym bardzo suche – na tej wysokości powietrze prawie nie ma pary wodnej – dlatego w locie warto pić wodę."),
    st("Zawór wylotowy i ciśnienie", [148, 163, 184], 7.0, "Spod podłogi część powietrza wraca do mieszalnika, a reszta płynie do zaworu wylotowego – prostokątnego otworu z dwiema klapkami w prawej burcie, za drzwiami tylnej ładowni. Automat przymyka go albo otwiera. Do kabiny przez cały czas wpływa mniej więcej tyle samo powietrza, więc im bardziej zawór jest przymknięty, tym wyższe ciśnienie w środku. W przelocie na wysokości ok. 11 km w kabinie jest ciśnienie jak na ok. 2300 m."),
    st("Zniżanie i uszy", [56, 189, 248], 7.0, "Samolot schodzi z 11 km, ale kabina musi zejść tylko z ok. 2300 m do wysokości lotniska. Komputer zna ją z planu lotu, a automat powoli otwiera zawór wylotowy tak, by ciśnienie w kabinie rosło łagodnie – o ok. 100 m na minutę. Mimo to w uszach może zatykać: powietrze w uchu środkowym musi się wyrównać przez wąski kanał prowadzący do gardła. Pomaga przełykanie, ziewanie albo żucie gumy, a małym dzieciom – picie."),
    st("Lądowanie i zawory bezpieczeństwa", [34, 197, 94], 7.0, "Po wylądowaniu automat otwiera zawór wylotowy na oścież – kabina nie może być pod ciśnieniem, gdy otwiera się drzwi. Na wypadek awarii automatu w tylnej grodzi są dwa zawory bezpieczeństwa. Otwierają się same, bez prądu i komputera: gdy różnica ciśnień przekroczy 8,6 psi – nieco więcej niż w przelocie – albo gdy na zewnątrz zrobi się wyższe niż w środku, np. przy bardzo szybkim zniżaniu. Dzięki temu kadłub nigdy nie jest obciążony bardziej, niż go zbudowano."),
];

const DECOMP: &[Stage] = &[
    st("Przelot na 11,3 km", [34, 197, 94], 5.0, "Samolot leci wysoko, a w kabinie ciśnienie jest jak na wysokości ok. 2300 m. Wszystko jest normalnie."),
    st("Dekompresja", [239, 68, 68], 7.0, "Kabina nagle traci szczelność. Powietrze ucieka w ułamku sekundy, gwałtownie się ochładza, a para wodna zamienia się w mgłę. Robi się zimno, w uszach trzaska."),
    st("Maski tlenowe", [250, 204, 21], 7.0, "Gdy ciśnienie w kabinie spada do takiego, jak na ok. 4,3 km (14 000 stóp), klapki paneli nad fotelami same się otwierają i wypadają maski – po cztery na trzy fotele. Pociągnięcie maski uruchamia generator tlenu na ok. 13 minut. Najpierw maska dla siebie, potem dla dziecka."),
    st("Zniżanie awaryjne", [245, 158, 11], 32.0, "Piloci zakładają maski i od razu sprowadzają samolot na ok. 3 km, gdzie da się normalnie oddychać: na panelu autopilota ustawiają 10 000 stóp i kurs w bok od drogi lotniczej, silniki schodzą na bieg jałowy, wysuwają się hamulce aerodynamiczne, a prędkość rośnie do największej dopuszczalnej. Samolot opada ok. 2 km na minutę. Najpierw widać początek zniżania w prawdziwym tempie, potem przebieg przeskakuje o ok. 4 minuty – do chwili, gdy samolot wyrównuje lot."),
    st("Bezpieczna wysokość", [56, 189, 248], 8.0, "Samolot leci na ok. 3 km. Można oddychać bez masek, a załoga kieruje się na najbliższe lotnisko."),
];

const WATER: &[Stage] = &[
    st("Napełnianie na ziemi", [96, 165, 250], 9.0, "Przed lotem pod samolot podjeżdża wóz z wodą pitną. Mechanik otwiera klapkę panelu w spodzie kadłuba za skrzydłem i podłącza wąż. Woda płynie rurą aż do zbiornika z przodu – walca na ok. 200 litrów pod podłogą, tuż za przednią ładownią. Wcześniej personel wybiera na panelu przy drzwiach, ile wody zatankować: na krótki lot mniej, bo każdy litr to dodatkowy ciężar i więcej spalonego paliwa. Gdy zbiornik ma tyle, ile trzeba, zawór sam się zamyka."),
    st("Sprężone powietrze zamiast pompy", [165, 180, 252], 8.0, "W instalacji nie ma pompy wody. Do górnej części zbiornika wpływa sprężone powietrze – w locie z upustu silników, a na ziemi z małej sprężarki obok zbiornika. Powietrze naciska na wodę i wypycha ją do rur – jak w syfonie do wody gazowanej. W zbiorniku jest wtedy ok. 1,7 bara. Czujnik na górze mierzy, ile zostało wody."),
    st("Rury pod podłogą", [56, 189, 248], 8.0, "Samolot startuje. Pod podłogą kabiny, przy prawej burcie, biegną obok siebie trzy rury: niebieska z wodą pitną, szara z wodą z umywalek i brązowa – ścieki. Woda pitna płynie od zbiornika do przodu, do kuchni i toalety przy kokpicie, i do tyłu – do toalet i kuchni na końcu kabiny. Rura jest owinięta otuliną, a w zimnych miejscach także taśmą grzewczą – w locie za burtą jest ok. −56 °C, a w rurze nie może zamarznąć woda."),
    st("Kuchnie i umywalki", [34, 211, 238], 8.0, "Przy każdej kuchni i toalecie od rury odchodzi odgałęzienie w górę, przez podłogę. Na każdym jest żółta dźwignia zaworu: gdy coś cieknie, personel zamyka wodę tylko w tym jednym miejscu. W kuchni woda trafia do ekspresów do kawy i warników, a w toalecie – do umywalki. Mały podgrzewacz pod umywalką grzeje wodę do ok. 50 °C, więc nie da się poparzyć, a kran sam się zamyka po kilku sekundach."),
    st("Szara woda i maszty", [148, 163, 184], 8.0, "Woda z umywalek i zlewów w kuchniach – tzw. szara woda – nie wraca do zbiornika. Spływa rurą do jednego z dwóch masztów odpływowych – małych płetw pod kadłubem: przedni zbiera ją z przodu kabiny, tylny – z tyłu. W locie wypycha ją różnica ciśnień, na ziemi spływa sama. Maszty są podgrzewane prądem, więc woda nie zamarza w nich mimo mrozu – wylatuje i rozpyla się w powietrzu w drobną mgiełkę."),
    st("Spłukanie toalety", [161, 98, 7], 9.0, "Pasażer naciska przycisk. Najpierw zawór pryska na misę odrobinę wody – ok. 0,2 litra (w domu 6–9 litrów). Potem na kilka sekund otwiera się zawór pod muszlą. Rura ścieków ma w środku dużo niższe ciśnienie niż kabina, więc zawartość zostaje gwałtownie zassana – stąd głośny syk. Z toalety przy kokpicie ścieki pędzą rurą pod podłogą przez cały samolot do zbiornika ścieków (ok. 170 litrów) z tyłu, za ładownią na bagaż luzem."),
    st("Skąd podciśnienie", [120, 113, 108], 9.0, "Zbiornik ścieków jest połączony rurą z powietrzem za burtą. Wysoko ciśnienie na zewnątrz jest kilka razy niższe niż w kabinie i to ono zasysa ścieki – bez żadnej pompy. Separator na górze zbiornika oddziela powietrze od ścieków i wypuszcza za burtę samo powietrze. Przy zniżaniu różnica ciśnień maleje, więc poniżej ok. 16 000 stóp (ok. 5 km) i na ziemi włącza się generator podciśnienia – dmuchawa, która sama wysysa powietrze ze zbiornika."),
    st("Opróżnianie po locie", [87, 83, 78], 9.0, "Ścieki nigdy nie są wyrzucane w powietrzu. Po lądowaniu pod tył samolotu podjeżdża wóz do toalet. Mechanik podłącza gruby wąż do panelu w spodzie kadłuba i otwiera zawór spustowy – zbiornik opróżnia się do wozu. Potem przez drugie złącze wpuszcza wodę, która płucze zbiornik od środka, a na koniec dolewa trochę płynu dezynfekującego. Gdy zbiornik się zapełni, toalety przestają działać – dlatego załoga widzi, ile miejsca zostało."),
    st("Mróz na postoju", [203, 213, 225], 7.0, "Gdy samolot ma stać na mrozie bez ogrzewania, np. przez noc, wodę trzeba spuścić – zamarznięta rozsadziłaby rury i zbiornik. Mechanik otwiera zawór spustu w panelu obsługi wody i woda wypływa z rur i zbiornika. Rano samolot napełnia się od nowa."),
];

const CARGO: &[Stage] = &[
    st("Drzwi ładowni", [56, 189, 248], 5.0, "Przednia i tylna ładownia mają w prawym boku kadłuba duże drzwi, otwierane do góry przez siłownik hydrauliczny. Obsługuje je pracownik z panelu przy drzwiach – samolot nie potrzebuje do tego pracujących silników. Do drzwi podjeżdżają podnośniki, a za nimi wózki z kontenerami."),
    st("Kontenery LD3-45", [167, 139, 250], 5.0, "A320 to jedyny samolot tej wielkości, do którego bagaż można wkładać w kontenerach. Są to niskie kontenery LD3-45 – mają tylko ok. 1,1 m wysokości, a górne narożniki są ścięte pod zaokrąglony kadłub. Kontener zsuwa się z wózka na pomost podnośnika, a nożyce unoszą pomost do progu drzwi."),
    st("Ładownia przednia", [245, 158, 11], 12.5, "Kontener przejeżdża przez drzwi, a potem jedzie po rolkach w podłodze ładowni na swoje miejsce, gdzie blokują go zaczepy. Ładownię zapełnia się od miejsc najdalszych od drzwi – na końcu to przy samych drzwiach. W przedniej ładowni mieszczą się trzy kontenery."),
    st("Ładownia tylna i bagaż luzem", [34, 197, 94], 16.0, "Tylna ładownia, za wnęką podwozia, mieści cztery kontenery – tu ładowanie jest przyspieszone. Za nią jest jeszcze mała ładownia na bagaż luzem, z osobnymi drzwiami. Tu walizki układa się ręcznie, np. wózki dziecięce i bagaż spóźnionych pasażerów. Każdy kontener ma swoje miejsce w planie załadunku – obsługa sprawdza jego numer, zanim go zablokuje."),
    st("Środek ciężkości", [239, 68, 68], 7.0, "Drzwi się zamykają i ryglują, a pomosty zjeżdżają w dół. Od tego, jak ciężar rozłożył się między przodem a tyłem, zależy środek ciężkości samolotu – gdyby był za daleko z przodu albo z tyłu, samolotem trudno byłoby sterować. Dlatego przed odlotem piloci dostają dokument z rozkładem ładunku i na jego podstawie ustawiają trymer."),
];

const FIRE: &[Stage] = &[
    st("Zarzewie", [249, 115, 22], 8.0, "Samolot jest w przelocie. W jednym z kontenerów w przedniej ładowni zaczyna się tlić bagaż – np. uszkodzona bateria litowa w walizce. Ładownia jest zamknięta i nikt do niej nie zajrzy, a samolotem nie da się zjechać na pobocze. Dlatego ładownia ma własną ochronę: czujniki dymu, ognioodporne ściany i instalację gaśniczą."),
    st("Wykrycie dymu", [239, 68, 68], 8.0, "W stropie ładowni wiszą czujniki dymu – zawsze dwa obok siebie, na dwóch osobnych obwodach. W środku każdego świeci światełko: dym je rozprasza i czujnik to wyczuwa. Alarm zapala się dopiero wtedy, gdy dym wyczują oba czujniki z pary – jeden mógłby się pomylić, np. przez kurz albo mgłę."),
    st("Alarm w kokpicie", [220, 38, 38], 8.0, "W kokpicie rozlega się dzwonek, migają czerwone lampki, a ekran ECAM pokazuje komunikat SMOKE FWD CARGO SMOKE z listą czynności. Gdy ładownia ma wentylację, jej zawory same się zamykają, a piloci wyłączają wentylatory kabiny, żeby dym nie trafił do pasażerów. W kabinie nikt niczego nie widzi ani nie czuje – o pożarze wiedzą tylko piloci."),
    st("Wyrzut gazu", [226, 232, 240], 9.0, "Pilot podnosi osłonę i wciska przycisk DISCH. Ładunek pirotechniczny w głowicy butli przebija membranę i w kilkadziesiąt sekund gaz gaśniczy – halon – wylatuje przez dyszę w stropie przedniej ładowni. W ładowni robi się ok. 5–6% gazu: tyle wystarczy, żeby przerwać spalanie, a dla ludzi to stężenie nie jest groźne. A320 ma jedną butlę na obie ładownie – druga głowica kieruje ją do tylnej, gdzie są dwie dysze."),
    st("Gaz trzyma pożar", [165, 180, 252], 8.0, "Gaz powoli ucieka przez nieszczelności, a tlący się bagaż mógłby znów się zapalić. Ładownia jest jednak szczelna i ognioodporna, a gazu wystarcza na mniej więcej godzinę – przez ten czas jego stężenie nie spada poniżej ok. 3%. Butla jest już pusta, więc drugiego pożaru nie byłoby czym gasić."),
    st("Do najbliższego lotniska", [34, 197, 94], 8.0, "Gaz dusi pożar, ale go całkiem nie gasi. Na ekranie świeci LAND ASAP – wylądować jak najszybciej. Piloci od razu zmieniają kurs na najbliższe odpowiednie lotnisko i zaczynają zniżanie. A320 lata zwykle nad lądem, więc lotnisko jest najczęściej w zasięgu kilkunastu–kilkudziesięciu minut."),
    st("Lądowanie i straż", [250, 204, 21], 8.0, "Po lądowaniu samolot zatrzymuje się na drodze kołowania, a przy nim czeka straż pożarna. Strażacy najpierw sprawdzają kamerą termowizyjną, jak gorąca jest burta przy ładowni. Drzwi ładowni otwierają dopiero gotowi do gaszenia – świeże powietrze mogłoby na nowo rozpalić żar."),
];

pub fn stages(m: FusMode) -> &'static [Stage] {
    match m {
        FusMode::Press => PRESS,
        FusMode::Decomp => DECOMP,
        FusMode::Water => WATER,
        FusMode::Cargo => CARGO,
        FusMode::Fire => FIRE,
    }
}

/// Chwila na dolot kamery przed pierwszym etapem; przebieg gra raz, potem „Jeszcze raz” w pasku.
pub const LEAD: f32 = 0.6;

/// Czas przebiegu dla czasu laboratorium `t`.
pub fn clock(m: FusMode, t: f32) -> f32 {
    (t - LEAD).clamp(0.0, total(stages(m)) + 0.5)
}
pub fn done(m: FusMode, t: f32) -> bool {
    t - LEAD > total(stages(m))
}

/// Bieżący etap.
pub fn stage_now(m: FusMode, t: f32) -> i32 {
    let s = stages(m);
    stage_at(s, clock(m, t)).clamp(0, s.len() as i32 - 1)
}

/// Lustro na prawą burtę (instalacja w `a320_air` – po lewej, pokazujemy prawą).
pub fn right(v: Vec3) -> Vec3 {
    Vec3::new(v.x, v.y, -v.z)
}
pub fn right_path(p: Vec<Vec3>) -> Vec<Vec3> {
    p.into_iter().map(right).collect()
}

/// Ujęcie etapu: oko, cel, z wnętrza kabiny (dekompresja – z przejścia, bez przekroju).
pub fn view(m: FusMode, i: usize) -> (Vec3, Vec3, bool) {
    let v = |e: Vec3, t: Vec3, inside: bool| (e, t, inside);
    match m {
        FusMode::Water => {
            use crate::model::a320_hold as h;
            let tk = h::water_tank();
            let ws = h::waste_tank();
            match i {
                0 => v(h::water_panel() + Vec3::new(2.2, -0.6, -4.2), h::water_panel() + Vec3::new(-0.4, 0.5, 0.0), false),
                1 => v(tk + Vec3::new(0.9, 0.55, 2.6), tk + Vec3::new(0.15, 0.0, -0.4), false),
                2 => v(pt(17.0, 4.6, 6.5), pt(17.0, 3.3, -1.3), false),
                3 => v(h::lav() + Vec3::new(-1.9, 0.2, 3.4), h::lav() + Vec3::new(0.2, -0.6, -0.3), false),
                4 => v(pt(27.0, 1.6, -5.2), pt(28.8, 2.7, -0.5), false),
                5 => v(pt(26.6, 3.5, 3.6), ws + Vec3::new(0.2, 0.4, -0.6), false),
                6 => v(ws + Vec3::new(1.8, 0.4, 2.6), ws + Vec3::new(0.3, 0.1, -0.4), false),
                7 => v(h::waste_panel() + Vec3::new(1.6, -0.7, -3.6), h::waste_panel() + Vec3::new(-0.4, 0.5, 0.0), false),
                _ => v(pt(21.0, 1.2, -7.5), pt(25.0, 2.4, -0.5), false),
            }
        }
        FusMode::Cargo => {
            use crate::model::a320_skin::CARGO as C;
            let (f, a) = (C[0].0, C[1].0);
            match i {
                0 => v(pt(f + 6.5, 2.4, -10.0), pt(f, 2.0, -2.8), false),
                1 => v(pt(f + 4.2, 2.1, -9.6), pt(f, 1.3, -4.4), false),
                2 => v(pt(9.6, 3.95, 4.3), pt(9.2, 2.35, -1.3), false),
                3 => v(pt(a - 0.9, 3.95, 4.5), pt(a - 1.2, 2.35, -1.3), false),
                _ => v(pt(17.0, 3.5, -26.0), pt(17.0, 2.6, 0.0), false),
            }
        }
        FusMode::Fire => {
            use crate::model::a320_hold as h;
            match i {
                0 | 6 => v(pt(10.9, 3.0, 3.2), pt(9.3, 2.65, -0.3), false),
                1 => v(pt(11.2, 2.85, 2.9), pt(9.3, 3.3, -0.2), false),
                2 => v(pt(4.0, 6.0, 12.0), pt(9.0, 3.2, 0.0), false),
                3 => v(h::bottle() + Vec3::new(1.5, 0.5, 3.6), h::bottle() + Vec3::new(-1.1, 0.35, -0.2), false),
                4 => v(pt(9.4, 3.15, 4.3), pt(9.4, 2.7, -0.6), false),
                _ => v(pt(2.0, 14.0, -34.0), pt(16.0, 3.5, 0.0), false),
            }
        }
        FusMode::Decomp => {
            // na stojąco w przejściu przed wyjściami nad skrzydłem, twarzą do tyłu: fotele i panele nad nimi
            v(pt(11.4, 5.15, 0.05), pt(15.6, 4.55, -0.95), true)
        }
        FusMode::Press => {
            let e = right(crate::model::a320::engine_inlet());
            let mx = air::mixer();
            let (o, n) = air::outflow();
            let (sv, _) = air::safety_valves()[0];
            match i {
                0 => v(e + Vec3::new(-2.8, 2.4, -6.0), e + Vec3::new(2.4, 0.6, 1.2), false),
                1 => v(right(air::acm()) + Vec3::new(1.3, -0.12, 3.3), right(air::acm()) + Vec3::new(-0.3, 0.02, 0.1), false),
                2 => v(mx + Vec3::new(1.1, 0.55, 2.4), mx + Vec3::new(-0.15, -0.05, -0.35), false),
                3 => v(pt(15.0, 8.5, 21.0), pt(14.0, 4.2, -0.5), false),
                4 => v(pt(19.0, 5.6, 4.8), pt(17.6, 4.6, -0.9), false),
                5 => v(o + n * 3.6 + Vec3::new(2.4, -1.0, 0.0), o, false),
                6 => v(pt(26.0, 12.0, -30.0), pt(19.0, 3.5, 0.0), false),
                _ => v(sv + Vec3::new(2.0, 0.6, 2.2), sv + Vec3::new(-0.3, -0.1, -0.1), false),
            }
        }
    }
}

/* ------------------------------------------------------------------ atmosfera i lot */

/// Wysokość przelotu, wysokość kabiny w przelocie (ft) i wysokość lotniska. A320: kabina najwyżej 8000 ft
/// na pułapie FL398; przy programie liniowym na FL370 wypada ok. 7440 ft – różnica ciśnień ok. 7,9 psi.
pub const CRZ: f32 = 37000.0;
pub const CAB_CRZ: f32 = 8000.0 * CRZ / 39800.0;
pub const FIELD: f32 = 300.0;
/// Wysokość, na którą zniża się po dekompresji (FL100).
pub const SAFE: f32 = 10000.0;
/// Największa prędkość przyrządowa i Mach A320 (VMO / MMO), Mach przelotowy.
const VMO: f32 = 350.0;
const MMO: f32 = 0.82;
const M_CRZ: f32 = 0.78;
/// Największa dopuszczalna różnica ciśnień i otwarcie zaworów bezpieczeństwa (psi).
pub const DP_MAX: f32 = 8.06;
pub const DP_SAFETY: f32 = 8.6;

fn p_isa(h: f32) -> f32 {
    14.696 * (1.0 - 6.8756e-6 * h).max(0.0).powf(5.2559)
}

/// Prędkość przyrządowa (kt) przy liczbie Macha `m` na wysokości `h` (ft).
pub fn cas_of_mach(m: f32, h: f32) -> f32 {
    let p = p_isa(h) / 14.696;
    let qc = p * ((1.0 + 0.2 * m * m).powf(3.5) - 1.0);
    661.47 * (5.0 * ((qc + 1.0).powf(1.0 / 3.5) - 1.0)).max(0.0).sqrt()
}
/// Liczba Macha przy prędkości przyrządowej `v` (kt) na wysokości `h` (ft).
pub fn mach_of_cas(v: f32, h: f32) -> f32 {
    let qc = (1.0 + 0.2 * (v / 661.47).powi(2)).powf(3.5) - 1.0;
    let p = p_isa(h) / 14.696;
    (5.0 * ((qc / p + 1.0).powf(1.0 / 3.5) - 1.0)).max(0.0).sqrt()
}
fn mach_shown(v: f32, h: f32) -> Option<f32> {
    let m = mach_of_cas(v, h);
    (m >= 0.5).then_some(m)
}

/// Wysokość kabiny przy wysokości lotu `h` (ft).
fn cab_of(h: f32) -> f32 {
    FIELD + (CAB_CRZ - FIELD) * ((h - FIELD) / (CRZ - FIELD)).clamp(0.0, 1.0)
}
/// Różnica ciśnień kabina – zewnątrz (psi) przy zwykłym programie kabiny.
pub fn cabin_dp(h: f32) -> f32 {
    (p_isa(cab_of(h)) - p_isa(h)).max(0.0)
}

/* ------------------------------------------------------------------ ciśnienie i klimatyzacja */

#[derive(Clone, Copy, Debug, Default)]
pub struct Press {
    pub alt: f32,
    pub cab: f32,
    pub dp: f32,
    pub cab_vs: f32,
    pub valve: f32,
    pub ias: f32,
    pub mach: Option<f32>,
    pub vs: f32,
    pub pitch: f32,
    pub ground: bool,
}

pub fn press_total() -> f32 {
    total(PRESS)
}

/// Lot pokazowy: wznoszenie przez pierwsze 3/8, przelot, zniżanie przez ostatnie 3/8, przyziemienie na końcu.
pub fn press(t: f32) -> Press {
    let total = press_total();
    let (c0, c1, td) = (total * 0.375, total * 0.625, total * 0.94);
    let t = t.clamp(0.0, total);
    let alt = if t < c0 {
        FIELD + (CRZ - FIELD) * sm(t / c0)
    } else if t < c1 {
        CRZ
    } else {
        FIELD + (CRZ - FIELD) * (1.0 - sm((t - c1) / (td - c1)))
    };
    let k = (alt - FIELD) / (CRZ - FIELD);
    let ratio = (CAB_CRZ - FIELD) / (CRZ - FIELD);
    let ground = t >= td;
    let agl = alt - FIELD;
    let cruise = cas_of_mach(M_CRZ, CRZ);
    let sched = |h: f32| if h < 10000.0 { 250.0 } else { 300f32.min(cas_of_mach(M_CRZ, h)) };
    let (ias, vs, pitch) = if t < c0 {
        let ias = if agl < 1500.0 { 150.0 + 100.0 * (agl / 1500.0) } else { sched(alt) };
        let vs = (3000.0 - 2000.0 * k) * ((CRZ - alt) / 1500.0).clamp(0.0, 1.0);
        (ias, vs, 14.0 - 11.0 * k.sqrt())
    } else if t < c1 {
        (cruise, 0.0, 2.5)
    } else if !ground {
        if agl > 3000.0 {
            let vs = if alt > 10000.0 { -2300.0 } else { -1500.0 };
            (sched(alt), vs * ((CRZ - alt) / 1500.0).clamp(0.3, 1.0), -1.0)
        } else {
            (135.0 + 115.0 * ((agl - 1000.0) / 2000.0).clamp(0.0, 1.0), -700.0 * (agl / 60.0).clamp(0.2, 1.0), 2.5)
        }
    } else {
        ((135.0 * (1.0 - (t - td) / 2.5)).max(0.0), 0.0, 0.0)
    };
    let cab_vs = if ground { 0.0 } else { (vs * ratio / 10.0).round() * 10.0 };
    // na ziemi zawór otwarty na oścież, w locie przymknięty (najbardziej w przelocie); sterownik ciągle nim
    // lekko porusza
    let a = 0.14 + 0.04 * (t * 0.9).sin() + 0.45 * (1.0 - k).powi(2);
    let gnd = (1.0 - sm(t / 1.2)).max(sm((t - td) / 1.5));
    let valve = a + (1.0 - a) * gnd;
    Press { alt, cab: cab_of(alt), dp: cabin_dp(alt), cab_vs, valve, ias, mach: mach_shown(ias, alt), vs, pitch, ground }
}

/// Temperatura (°C) nastawiona pokrętłem w położeniu `k` (−1 COLD – 1 HOT): 18–30 °C.
pub fn temp_of_knob(k: f32) -> f32 {
    24.0 + 6.0 * k.clamp(-1.0, 1.0)
}
fn knob_of_temp(c: f32) -> f32 {
    (c - 24.0) / 6.0
}

/// Temperatury trzech stref (kokpit, przód kabiny, tył kabiny): nastawy pokręteł, temperatura w strefie,
/// powietrze wdmuchiwane (po dodaniu gorącego powietrza trim), otwarcie zaworów trim, za mieszalnikiem.
#[derive(Clone, Copy, Debug)]
pub struct Temps {
    pub knob: [f32; 3],
    pub sel: [f32; 3],
    pub actual: [f32; 3],
    pub duct: [f32; 3],
    pub trim: [f32; 3],
    pub mixer: f32,
    pub since: f32,
}

/// Na początku etapu o strefach pilot podnosi temperaturę w kokpicie z 22 do 25 °C i obniża w kabinie
/// z 23,5 do 21 °C. Strefy dochodzą do nastaw w kilka sekund (naprawdę w kilka minut).
pub fn temps(t: f32) -> Temps {
    let set = crate::story::start(PRESS, 3) + 0.4;
    let since = t - set;
    let changed = since >= 0.0;
    let (ck0, ck1, cb0, cb1) = (22.0f32, 25.0f32, 23.5f32, 21.0f32);
    let sel = if changed { [ck1, cb1, cb1] } else { [ck0, cb0, cb0] };
    // strefy różnią się trochę (słońce, liczba osób) – automat wyrównuje je do nastawy
    let off = [0.0f32, -0.3, 0.4];
    let k = if changed { 1.0 - (-since / 2.5).exp() } else { 0.0 };
    let from = [ck0, cb0 + off[1], cb0 + off[2]];
    let actual: [f32; 3] = std::array::from_fn(|i| from[i] + (sel[i] - from[i]) * k);
    let need: [f32; 3] = std::array::from_fn(|i| sel[i] - 6.0 + 4.0 * (sel[i] - actual[i]));
    let mixer = need.iter().cloned().fold(f32::MAX, f32::min).clamp(6.0, 16.0);
    let duct: [f32; 3] = std::array::from_fn(|i| need[i].clamp(mixer, 45.0));
    let trim: [f32; 3] = std::array::from_fn(|i| ((duct[i] - mixer) / 25.0).clamp(0.0, 1.0));
    Temps { knob: sel.map(knob_of_temp), sel, actual, duct, trim, mixer, since }
}

/* ------------------------------------------------------------------ dekompresja */

#[derive(Clone, Copy, Debug, Default)]
pub struct Decomp {
    pub alt: f32,
    pub cab: f32,
    pub dp: f32,
    pub fog: f32,
    pub masks: f32,
    pub cab_vs: f32,
    pub ias: f32,
    pub mach: Option<f32>,
    pub vs: f32,
    pub pitch: f32,
    pub bank: f32,
    pub alt_sel: f32,
    pub spoilers: f32,
    pub idle: bool,
    /// Napis „ok. 4 minuty później” w chwili przeskoku (0–1).
    pub cut: f32,
}

/// Początek zniżania awaryjnego i chwila przeskoku w czasie (s od początku przebiegu).
pub const DES0: f32 = 19.0;
pub const CUT: f32 = 33.0;
/// Ile minut pomija przeskok (od ok. 36 000 ft do ok. 11 100 ft przy ok. 6000 ft/min).
pub const CUT_MIN: f32 = 4.1;

pub fn decomp(t: f32) -> Decomp {
    let (rup, tau) = (5.0f32, 0.8f32);
    let vmax = 6000.0f32;
    let tr = 10.0;
    let ramp_int = |x: f32| if x <= 1.0 { x * x * x - 0.5 * x * x * x * x } else { 0.5 + (x - 1.0) };
    let cruise_ias = cas_of_mach(M_CRZ, CRZ);
    let fast = |h: f32| (VMO - 10.0).min(cas_of_mach(MMO - 0.02, h));
    let (lead, tc) = (700.0f32, 6.2f32);
    let (alt, vs, ias, pitch, bank, spoilers);
    if t < DES0 {
        alt = CRZ;
        vs = 0.0;
        ias = cruise_ias;
        pitch = 2.5;
        bank = 0.0;
        spoilers = 0.0;
    } else if t < CUT {
        let u = t - DES0;
        let x = u / tr;
        alt = CRZ - vmax / 60.0 * tr * ramp_int(x);
        vs = -vmax * sm(x);
        ias = cruise_ias + (fast(alt) - cruise_ias) * sm(u / 14.0);
        pitch = 2.5 - 7.5 * sm(x);
        bank = -25.0 * sm((u - 1.0) / 3.0);
        spoilers = sm((u - 1.0) / 1.5);
    } else {
        let u = t - CUT;
        let pre = 4.0;
        if u < pre {
            alt = SAFE + lead + vmax / 60.0 * (pre - u);
            vs = -vmax;
        } else {
            let e = (-(u - pre) / tc).exp();
            alt = SAFE + lead * e;
            vs = -lead / tc * 60.0 * e;
        }
        ias = fast(SAFE);
        pitch = 3.0 + vs / vmax * 8.0;
        bank = 0.0;
        spoilers = 1.0 - sm((u - pre - 1.0) / 3.0);
    }
    let u = t - rup;
    let cab = if u < 0.0 { CAB_CRZ } else { CAB_CRZ + (alt - CAB_CRZ) * (1.0 - (-u / tau).exp()) };
    let dp = (p_isa(cab) - p_isa(alt)).max(0.0);
    let fog = if u < 0.0 { 0.0 } else { sm(u / 0.3) * (1.0 - sm((u - 3.0) / 4.0)) };
    let d_mask = rup + tau * (1.0 / (1.0 - (14000.0 - CAB_CRZ) / (CRZ - CAB_CRZ))).ln() + 0.3;
    let masks = if t < d_mask { 0.0 } else { ((t - d_mask) / 1.4).clamp(0.0, 1.0) };
    let cab_vs = if u < 0.0 { 0.0 } else if u < 4.0 * tau { (CRZ - CAB_CRZ) / tau * (-u / tau).exp() * 60.0 } else { vs };
    let alt_sel = if t < DES0 - 1.5 { CRZ } else { SAFE };
    let cut = if t >= CUT { 1.0 - sm((t - CUT - 2.5) / 1.0) } else { 0.0 };
    Decomp {
        alt,
        cab,
        dp,
        fog,
        masks,
        cab_vs: cab_vs.clamp(-9999.0, 9999.0),
        ias,
        mach: mach_shown(ias, alt),
        vs,
        pitch,
        bank,
        alt_sel,
        spoilers,
        idle: t > DES0 && t < CUT + 18.0,
        cut,
    }
}

/// Czas użytecznej świadomości bez tlenu (s) na wysokości kabiny (ft).
pub fn tuc(cab: f32) -> Option<f32> {
    let tab = [(15000.0f32, 1800.0f32), (18000.0, 1500.0), (22000.0, 420.0), (25000.0, 240.0), (28000.0, 150.0), (30000.0, 90.0), (35000.0, 45.0), (40000.0, 18.0), (43000.0, 12.0)];
    if cab < tab[0].0 {
        return None;
    }
    for i in 1..tab.len() {
        if cab <= tab[i].0 {
            let (a, ta) = tab[i - 1];
            let (b, tb) = tab[i];
            return Some(ta + (tb - ta) * (cab - a) / (b - a));
        }
    }
    Some(12.0)
}

/* ------------------------------------------------------------------ woda i ścieki */

fn smooth(x: f32) -> f32 {
    let u = x.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Stan instalacji wody i ścieków: wysokość lotu i różnica ciśnień, ilość wody i ścieków (0–1), źródło
/// powietrza w zbiorniku wody, generator podciśnienia, grzałki masztów, temperatura za burtą, spłukanie.
#[derive(Clone, Copy, Debug, Default)]
pub struct Water {
    pub alt: f32,
    pub dp: f32,
    pub ground: bool,
    pub water: f32,
    pub waste: f32,
    pub air_bar: f32,
    /// Powietrze w zbiorniku: ze sprężarki (na ziemi) albo z upustu silników.
    pub compressor: bool,
    pub vac_gen: bool,
    pub mast_hot: bool,
    pub oat: f32,
    /// Spłukanie: 0 – brak, 1 – płukanie misy, 2 – zawór otwarty (ssanie), z postępem 0–1.
    pub flush: (u8, f32),
    pub flushes: u32,
}

pub const VAC_GEN_FT: f32 = 16000.0;
pub const WATER_L: f32 = 200.0;
pub const WASTE_L: f32 = 170.0;

pub fn water(t: f32) -> Water {
    let s = WATER;
    let st = |i: usize| crate::story::start(s, i);
    let stage = stage_at(s, t).max(0) as usize;
    let (c0, c1) = (st(2), st(3));
    let (d0, d1) = (st(6), st(7));
    let alt = if t < c0 || t >= d1 { 0.0 } else if t < c1 { CRZ * smooth((t - c0) / (c1 - c0)) } else if t < d0 { CRZ } else { CRZ * (1.0 - smooth((t - d0) / (d1 - d0))) };
    let ground = alt < 1.0;
    let dp = if ground { 0.0 } else { cabin_dp(alt) };
    let water = if t < st(1) { 0.3 + 0.7 * smooth((t - 1.0) / (s[0].dur - 2.0)) } else if t < st(8) { 1.0 - 0.55 * ((t - st(2)) / (st(7) - st(2))).clamp(0.0, 1.0) } else { 0.45 * (1.0 - smooth((t - st(8) - 1.0) / 4.5)) };
    let fl = st(5) + 2.0;
    let waste = if t < st(7) { 0.04 + 0.6 * ((t - st(2)) / (st(7) - st(2))).clamp(0.0, 1.0) + if t > fl + 2.0 { 0.01 } else { 0.0 } } else { 0.65 * (1.0 - smooth((t - st(7) - 1.5) / 4.5)) + 0.03 * smooth((t - st(7) - 6.5) / 1.5) };
    let flush = if t >= fl && t < fl + 1.0 { (1, t - fl) } else if t >= fl + 1.0 && t < fl + 4.0 { (2, (t - fl - 1.0) / 3.0) } else { (0, 0.0) };
    let flushes = (((t - st(2)) / (st(7) - st(2))).clamp(0.0, 1.0) * 186.0) as u32 + u32::from(t > fl);
    let oat = 15.0 - 1.98 * alt.min(36089.0) / 1000.0;
    Water {
        alt,
        dp,
        ground,
        water,
        waste,
        air_bar: if stage == 8 { 1.7 * (1.0 - smooth((t - st(8)) / 2.0)) } else { 1.7 },
        compressor: ground && stage != 8,
        vac_gen: alt < VAC_GEN_FT && stage != 8,
        mast_hot: stage != 8,
        oat: if ground { if stage == 8 { -12.0 } else { 15.0 } } else { oat },
        flush,
        flushes,
    }
}

/* ------------------------------------------------------------------ załadunek */

/// Stan załadunku w chwili: otwarcie drzwi ładowni i ułożenie kontenerów, przednia ładownia od etapu 1,
/// tylna od etapu 3 (przyspieszona), bagaż luzem pod koniec etapu 3.
pub fn cargo(t: f32) -> (f32, crate::model::a320_hold::Loading) {
    use crate::model::a320_hold as h;
    let s = CARGO;
    let st = |i: usize| crate::story::start(s, i);
    let door = smooth((t - 0.5) / 3.5) * (1.0 - smooth((t - st(4) - 0.5) / 3.0));
    let tf = t - st(1);
    let k = h::hold_time(1) / (s[3].dur - 1.6);
    let ta = (t - st(3)) * k;
    (door, h::loading(tf, ta, t > st(4) - 1.2))
}

/* ------------------------------------------------------------------ pożar ładowni */

/// Stan ochrony ładowni: żar (0–1) i dym (0–1), czujniki z pary, które wyczuły dym (0–2), alarm, gaz w butli
/// (0–1), stężenie gazu w ładowni (%), wysokość lotu, minuty do lądowania i zapasu gazu.
#[derive(Clone, Copy, Debug, Default)]
pub struct Fire {
    pub glow: f32,
    pub smoke: f32,
    pub det: u8,
    pub alarm: bool,
    pub bottle: f32,
    pub agent: f32,
    pub alt: f32,
    pub to_land: f32,
    pub reserve: f32,
    pub ground: bool,
    pub cab_fans: bool,
}

pub const FIRE_RESERVE_MIN: f32 = 60.0;
pub const FIRE_DIVERT_MIN: f32 = 25.0;

pub fn fire(t: f32) -> Fire {
    let s = FIRE;
    let st = |i: usize| crate::story::start(s, i);
    let dis = st(3) + 1.5;
    let glow = if t < dis { smooth(t / 2.0) } else { (1.0 - smooth((t - dis) / 3.0)).max(if t > st(6) { 0.3 } else { 0.08 }) };
    let smoke = if t < st(3) { smooth(t / 6.0) } else { (1.0 - smooth((t - dis) / 6.0)) * 0.9 + 0.1 * (1.0 - smooth((t - st(5)) / 6.0)) };
    let det = if t < st(1) + 1.5 { 0 } else if t < st(1) + 4.0 { 1 } else { 2 };
    let bottle = 1.0 - smooth((t - dis) / 2.5);
    let end = st(6) + 4.0;
    // stężenie gazu: szybki wyrzut, potem powoli spada, w skróconym czasie do ok. 3,4%
    let agent = if t < dis { 0.0 } else if t < dis + 1.5 { 5.8 * smooth((t - dis) / 1.5) } else { 5.8 - 2.4 * ((t - dis - 1.5) / (end - dis - 1.5)).clamp(0.0, 1.0).sqrt() };
    let d0 = st(5);
    let alt = if t < d0 { CRZ } else if t < end { CRZ * (1.0 - smooth((t - d0) / (end - d0))) } else { 0.0 };
    let to_land = if t < st(2) { FIRE_DIVERT_MIN } else { FIRE_DIVERT_MIN * (1.0 - ((t - st(2)) / (end - st(2))).clamp(0.0, 1.0)) };
    let used = if t < dis { 0.0 } else { (FIRE_DIVERT_MIN - to_land) + 2.0 };
    Fire {
        glow,
        smoke: smoke.clamp(0.0, 1.0),
        det,
        alarm: det >= 2,
        bottle: bottle.clamp(0.0, 1.0),
        agent,
        alt,
        to_land,
        reserve: if t < dis { FIRE_RESERVE_MIN } else { FIRE_RESERVE_MIN - used },
        ground: alt < 1.0,
        cab_fans: t < st(2) + 2.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cabin_pressure_within_limits() {
        // w przelocie różnica ciśnień poniżej dopuszczalnej, kabina poniżej 8000 ft
        let p = press(press_total() * 0.5);
        assert!(p.dp > 7.5 && p.dp < DP_MAX, "{}", p.dp);
        assert!(p.cab < 8000.0);
        // na ziemi zawór otwarty
        assert!(press(press_total()).valve > 0.95);
    }

    #[test]
    fn water_and_waste_cycle() {
        let st = |i: usize| crate::story::start(WATER, i);
        assert!(water(st(1)).water > 0.95, "napełniony po etapie 1");
        let w = water(st(5) + 3.0);
        assert!(!w.ground && w.flush.0 == 2 && !w.vac_gen, "w przelocie ssie różnica ciśnień");
        assert!(water(st(6) + 7.0).vac_gen, "przy zniżaniu generator");
        assert!(water(st(8) - 0.5).waste < 0.1 && water(st(8) + 7.0).water < 0.02);
    }

    #[test]
    fn cargo_loaded_and_doors_closed() {
        let (d, l) = cargo(total(CARGO) + 0.4);
        assert!(d < 0.02 && l.bulk);
        assert!(l.cans.iter().all(|c| c.is_some_and(|v| v.length() < 1e-3)), "{:?}", l.cans);
        assert!(l.deck.iter().all(|&y| (y - crate::model::a320_hold::DECK_LOW).abs() < 0.01));
        let (d, _) = cargo(crate::story::start(CARGO, 1));
        assert!(d > 0.95, "drzwi otwarte przed pierwszym kontenerem");
    }

    #[test]
    fn fire_agent_holds_above_three_percent() {
        let st = |i: usize| crate::story::start(FIRE, i);
        assert!(!fire(st(1)).alarm && fire(st(2)).alarm);
        for k in 0..40 {
            let t = st(4) + k as f32 * (total(FIRE) - st(4)) / 40.0;
            let f = fire(t);
            assert!(f.agent > 3.0 && f.agent < 6.0, "{t}: {}", f.agent);
            assert!(f.reserve > f.to_land, "gazu musi starczyć do lądowania");
        }
    }

    #[test]
    fn decompression_drops_masks() {
        let d = decomp(10.0);
        assert!(d.masks > 0.9 && d.cab > 14000.0);
        assert!(decomp(2.0).masks == 0.0);
        // po przeskoku samolot dochodzi do FL100
        assert!((decomp(CUT + 25.0).alt - SAFE).abs() < 100.0);
    }
}
