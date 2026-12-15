//! Elementy modułów samolotu: podpisy wszystkich części modułu na jego stronie głównej (zakładka „0”).
//! Każdy element ma nazwę, krótki opis (panel po kliknięciu) i miejsce na wspólnym modelu samolotu.

use glam::Vec3;

use crate::lesson::Element;
use crate::model::a350::{self as m, fus_pt, fus_sec, PAX_DOORS, TAIL_X, W_TIP};

fn el(name: &'static str, desc: &'static str, at: Vec3) -> Element {
    Element { name, desc, at }
}

pub fn wing() -> Vec<Element> {
    // punkt nad (dy > 0) albo pod (dy < 0) poszyciem lewego skrzydła: r – rozpiętość, s – ułamek cięciwy
    let up = |r: f32, s: f32, dy: f32| m::wing_pt(r, s, true) + Vec3::new(0.0, dy, 0.0);
    let lo = |r: f32, s: f32, dy: f32| m::wing_pt(r, s, false) + Vec3::new(0.0, dy, 0.0);
    vec![
        el("dźwigary", "Dwie główne belki biegnące wzdłuż całego skrzydła – przednia i tylna. To one dźwigają ciężar samolotu: w locie skrzydło wygina się w górę, a jego koniec unosi się o kilka metrów. Razem z poszyciem i żebrami tworzą sztywną skrzynię – keson, serce skrzydła.", up(13.5, 0.15, 0.3)),
        el("żebra", "Poprzeczne ścianki co ok. 70 cm. Nadają skrzydłu kształt, usztywniają poszycie i dzielą zbiornik na komory, żeby paliwo nie chlupotało gwałtownie przy manewrach. Mają otwory na przewody i na przepływ paliwa.", up(9.0, 0.38, 0.3)),
        el("podłużnice", "Długie, wąskie listwy przyklejone od środka do poszycia. Nie pozwalają mu się pofałdować. W locie górne poszycie jest ściskane, a dolne rozciągane – bez listew cienka „skóra” wygięłaby się jak zgnieciona kartka.", up(12.2, 0.46, -0.1)),
        el("paliwo w kesonie", "Skrzydło samo jest zbiornikiem: jego szczelne poszycie, belki i żebra tworzą ściany zbiornika, bez osobnego „baku” w środku. W skrzydłach i środkowej części mieści się ok. 159 000 litrów paliwa. Paliwo w skrzydłach je odciąża – jego ciężar ciągnie w dół, a siła nośna w górę.", up(6.0, 0.35, -0.05)),
        el("poszycie", "Zewnętrzna „skóra” skrzydła z kompozytu węglowego – przy kadłubie ma kilkanaście milimetrów grubości. Razem ze szkieletem przenosi obciążenia i tworzy szczelne ściany zbiornika paliwa. Kawałek górnego poszycia zdjęliśmy, żeby zajrzeć do środka.", up(21.0, 0.35, 0.1)),
        el("nosek opuszczany", "Część przedniej krawędzi skrzydła przy kadłubie, która przy starcie i lądowaniu pochyla się w dół. Skrzydło staje się bardziej wygięte i lepiej niesie przy małej prędkości. Nie otwiera przy tym szczeliny, więc nie zaburza powietrza wpadającego do silnika.", up(6.4, 0.04, 0.2)),
        el("sloty", "Ruchome części przedniej krawędzi skrzydła. Przy starcie i lądowaniu wysuwają się na łukowych szynach do przodu i w dół, otwierając wąską szczelinę. Szybki strumień powietrza spod skrzydła przepływa nią na górę i pomaga mu „przylegać” do skrzydła. Dzięki temu samolot może lecieć wolniej i nie traci siły nośnej.", up(22.0, 0.05, 0.2)),
        el("klapy", "Duże ruchome części tylnej krawędzi skrzydła. Obracają się na zawiasach schowanych pod skrzydłem – do tyłu i w dół. Skrzydło robi się większe i bardziej wygięte, więc niesie samolot przy mniejszej prędkości. Przy starcie wysuwają się trochę, przy lądowaniu – najbardziej.", up(16.0, 0.9, 0.2)),
        el("spojlery", "Siedem płyt na górze każdego skrzydła, przed klapami. Podniesione psują przepływ powietrza nad skrzydłem. W locie hamują i pomagają przechylać samolot, a po przyziemieniu „gaszą” siłę nośną – samolot mocno dociska koła do pasa i hamulce działają skuteczniej.", up(19.0, 0.69, 0.2)),
        el("owiewki prowadnic klap", "Opływowe osłony pod skrzydłem, nazywane „kajakami”. Kryją zawiasy i mechanizmy, na których obracają się klapy. Tylna część owiewki odchyla się razem z klapą.", lo(13.5, 1.0, -0.6)),
        el("lotki", "Ruchome części tylnej krawędzi, bliżej końca skrzydła. Na obu skrzydłach wychylają się w przeciwne strony: jedno skrzydło unosi się mocniej, drugie słabiej – i samolot się przechyla, np. do zakrętu. Na każdym skrzydle są dwie: wewnętrzna przy starcie i lądowaniu lekko opada razem z klapami.", up(25.6, 0.88, 0.2)),
        el("winglet", "Zagięta w górę końcówka skrzydła. Na końcu skrzydła powietrze „przelewa się” spod spodu na górę i zawija w wir, który hamuje samolot. Winglet osłabia ten wir i daje kilka procent oszczędności paliwa.", m::wing_pt(W_TIP + 3.0, 0.5, true)),
        el("przewód tankowania", "Rura wzdłuż przedniej belki skrzydła. Przy tankowaniu paliwo płynie nią od złącza pod skrzydłem do wszystkich komór zbiornika. Wyloty są skierowane w dół, żeby paliwo wpływało spokojnie i się nie pieniło.", up(12.0, 0.18, -0.1)),
        el("pompy paliwa", "Dwie pompy na dnie zbiornika, blisko silnika. Silniczek elektryczny na wierzchu kręci wirnikiem, który pcha paliwo przewodem do silnika. Są dwie, żeby po awarii jednej silnik dalej dostawał paliwo.", up(8.9, 0.54, -0.15)),
        el("przewód odpowietrzenia", "Cienka rura tuż pod górnym poszyciem. Łączy komory zbiornika z małym zbiornikiem wyrównawczym przy końcu skrzydła, a ten – z wlotem pod skrzydłem. Gdy paliwo napływa albo ubywa, powietrze ma którędy uciec lub wejść.", up(15.5, 0.21, -0.05)),
        el("czujniki ilości paliwa", "Pionowe rurki od dna do górnego poszycia. Działają jak elektroniczna miarka: komputer mierzy, jak wysoko sięga w nich paliwo, i z wielu takich pomiarów liczy, ile paliwa jest w zbiorniku – także gdy samolot jest przechylony.", up(11.0, 0.3, -0.1)),
        el("zawory spustowe", "Małe grzybki w spodzie skrzydła, w najniższych miejscach komór. Przed lotem mechanik spuszcza nimi odrobinę paliwa do przezroczystego pojemnika i sprawdza, czy nie ma w nim wody ani zanieczyszczeń – woda jest cięższa od paliwa i zbiera się na dnie.", lo(16.4, 0.57, -0.25)),
        el("punkt pod podnośnik", "Okrągła stopka w spodzie skrzydła. Tu opiera się hydrauliczny podnośnik, gdy samolot trzeba unieść – np. do wymiany kół albo sprawdzenia podwozia. Tylko w takich punktach konstrukcja jest przygotowana na tak duży nacisk.", lo(m::WING_JACK.0, m::WING_JACK.1, -0.35)),
        el("złącze tankowania", "Klapka w spodzie prawego skrzydła. Pod nią są końcówki, do których mechanik podłącza wąż z cysterny albo z instalacji pod płytą lotniska. Paliwo wpływa pod ciśnieniem, a komputer sam rozdziela je między zbiorniki.", m::refuel_coupler() + Vec3::new(0.0, -0.3, 0.0)),
        el("wyloty odladzania slotów", "Rząd wąskich szczelin pod zewnętrznymi slotami. W chmurach, gdzie na skrzydle mógłby narastać lód, gorące powietrze z silników płynie do środka slotów, ogrzewa ich przednią krawędź i uchodzi tymi szczelinami.", lo(25.0, 0.03, -0.25)),
        el("napisy NO STEP", "Czarne napisy za pasem do chodzenia i dalej wzdłuż skrzydła. Ostrzegają, że tam nie wolno stawać – cienkie poszycie i ruchome spojlery nie są zrobione do chodzenia po nich.", up(13.0, 0.61, 0.1)),
        el("wyładowniki statyczne", "Cienkie pręciki na tylnej krawędzi lotek, końcówki skrzydła i wingletu. W locie samolot elektryzuje się od tarcia o powietrze – pręciki oddają ten ładunek do powietrza, żeby iskrzenie nie zakłócało łączności radiowej.", up(29.9, 0.99, 0.2)),
        el("włazy rewizyjne zbiorników", "Owalne pokrywy w spodzie skrzydła. Gdy zbiornik zostanie opróżniony i przewietrzony, mechanik zdejmuje pokrywę i wchodzi do środka skrzydła, żeby obejrzeć konstrukcję, pompy i czujniki paliwa. Kształt jest owalny, bo w ostrych narożnikach łatwiej zaczynają się pęknięcia.", lo(13.2, 0.37, -0.3)),
        el("wlot odpowietrzenia zbiornika", "Płaski, zagłębiony wlot pod końcem skrzydła. Łączy zbiorniki z powietrzem na zewnątrz, żeby przy tankowaniu, zużywaniu paliwa i zmianie wysokości ciśnienie w nich nie rosło ani nie spadało – tak jak otwór w zakrętce kanistra.", lo(27.3, 0.45, -0.3)),
        el("pas do chodzenia", "Obrysowany obszar na górze skrzydła przy kadłubie. Tylko tu poszycie wytrzyma ciężar człowieka – np. przy przeglądach albo ewakuacji przez wyjście nad skrzydłem. Poza nim widnieje napis NO STEP („nie stawać”).", up(4.0, 0.38, 0.1)),
    ]
}

pub fn tail() -> Vec<Element> {
    vec![
        el("statecznik pionowy", "Stała płetwa – trzyma samolot nosem do kierunku lotu, jak lotka strzały.", m::vtp_pt(5.0, 0.3)),
        el("ster kierunku", "Ruchoma tylna część statecznika pionowego – obraca nos w lewo i w prawo.", m::vtp_pt(6.5, 0.88)),
        el("statecznik poziomy", "Małe skrzydło na ogonie – utrzymuje samolot w równowadze; zmienia kąt, żeby wyważyć samolot.", m::htp_pt(4.5, 0.3)),
        el("ster wysokości", "Ruchoma tylna część statecznika poziomego – podnosi albo opuszcza nos.", m::htp_pt(5.0, 0.88)),
        el("płetwa grzbietowa", "Opływowe przejście grzbietu kadłuba w przednią krawędź statecznika pionowego. Poprawia opływ statecznika, gdy samolot leci mocno bokiem (np. po awarii silnika), i łagodnie przenosi obciążenia ze statecznika na kadłub.", fus_pt(22.5, 0.0, 0.7)),
        el("siłowniki steru kierunku", "Trzy siłowniki hydrauliczne w środku statecznika, przy zawiasach steru (pokazane jak na prześwietleniu). Jednym końcem są przymocowane do statecznika, drugim do steru. Każdy ma inne źródło zasilania, więc ster działa nawet po awarii jednej instalacji.", m::vtp_mid(6.4, 0.6)),
        el("siłowniki sterów wysokości", "Po dwa siłowniki na każdy ster, w środku statecznika poziomego. Mają różne źródła zasilania: gdy jeden zawiedzie, drugi przejmuje pracę, a pierwszy tylko tłumi ruchy steru, żeby nie trzepotał.", m::htp_mid(6.8, 0.6)),
        el("oś obrotu statecznika", "Okucia, na których obraca się statecznik poziomy – jak na zawiasie. Są w środku ogona, przy tylnej belce statecznika. Przednią krawędź statecznika podnosi i opuszcza śruba.", m::ths_pivot() + Vec3::new(0.0, 0.0, 1.2)),
        el("śruba trymera statecznika", "Długa śruba z nakrętką przymocowaną do przedniej belki statecznika. Kręcą nią silniki przez przekładnię na dole: obrót śruby podnosi albo opuszcza przednią krawędź statecznika. Gdy napęd stanie, statecznik zostaje tam, gdzie był.", m::ths_jack() - Vec3::new(0.0, 0.9, 0.0)),
        el("wyładowniki statyczne", "Cienkie pręciki na tylnych krawędziach sterów (i skrzydeł). W locie samolot elektryzuje się od tarcia o powietrze, krople i kryształki lodu. Pręciki oddają ten ładunek do powietrza po trochu i z dala od anten, żeby iskrzenie nie zakłócało łączności radiowej.", m::vtp_mid(10.0, 1.0) + Vec3::new(0.25, 0.0, 0.0)),
    ]
}

pub fn gear() -> Vec<Element> {
    use crate::model::gear::{MX, MZ, NX, TAXI_LAMP, WY};
    let wy = WY;
    vec![
        el("goleń z amortyzatorem", "Główna kolumna podwozia, przymocowana przegubem do konstrukcji skrzydła. W środku jest amortyzator: cylinder z olejem i sprężonym azotem. Goleń dźwiga cały ciężar samolotu na postoju i przyjmuje uderzenie przy lądowaniu.", Vec3::new(MX, -3.0, MZ + 0.22)),
        el("tłoczysko", "Błyszcząca, gładka rura, która wsuwa się w cylinder amortyzatora. Gładka powierzchnia pozwala uszczelkom szczelnie trzymać gaz i olej. W powietrzu tłoczysko jest wysunięte, a na postoju w dużej części schowane – po tym, ile go widać, mechanik ocenia, czy amortyzator jest dobrze napełniony.", Vec3::new(MX + 0.15, -4.7, MZ + 0.1)),
        el("nożyce", "Dwa ramiona połączone przegubem z przodu goleni. Łączą cylinder z tłoczyskiem tak, żeby tłoczysko mogło się wsuwać i wysuwać, ale nie obracać – inaczej koła mogłyby się skręcić względem goleni.", Vec3::new(MX - 0.75, -4.45, MZ)),
        el("zastrzał boczny z zamkiem", "Dwa składane ramiona – przednie i tylne – podpierają goleń od strony kadłuba. Po wypuszczeniu podwozia prostują się, więc goleń nie może się złożyć pod ciężarem samolotu. Przy chowaniu ramiona składają się „w kolanie”.", Vec3::new(MX + 0.2, -3.0, 3.75)),
        el("zastrzał blokujący", "Przy każdym zastrzale bocznym jest mniejsze składane ramię – zamek. Wyprostowane trzyma kolano zastrzału, a dwie sprężyny dociskają je, nawet gdy zabraknie ciśnienia. Mały siłownik zamka łamie je przy chowaniu, dopiero wtedy zastrzał może się złożyć.", Vec3::new(MX - 0.35, -3.3, MZ - 0.5)),
        el("bolce z flagami", "Na postoju mechanicy wkładają w kolana zamków stalowe bolce, a na tłoczyska siłowników drzwi przedniej wnęki – kołnierze. Nic wtedy nie złoży podwozia ani nie zamknie drzwi, nawet przypadkiem włączona hydraulika. Każdy bolec ma czerwoną flagę z napisem REMOVE BEFORE FLIGHT, żeby nikt nie zapomniał go wyjąć przed lotem.", Vec3::new(MX - 0.4, -3.75, MZ - 0.45)),
        el("wózek", "Belka z trzema osiami i sześcioma kołami – w A350-1000, cięższym od A350-900, który ma po cztery koła na goleni. Więcej kół rozkłada ciężar na większą powierzchnię, więc samolot nie niszczy nawierzchni. Wózek może się kołysać na końcu tłoczyska, żeby wszystkie koła stały na nierównym podłożu.", Vec3::new(MX - 0.75, wy + 0.25, MZ)),
        el("siłownik chowania", "Duży siłownik hydrauliczny między konstrukcją skrzydła a górą goleni. Przy chowaniu obraca goleń do środka kadłuba, przy wypuszczaniu ją hamuje – goleń opada głównie pod własnym ciężarem. Na postoju i w locie nie przenosi obciążeń: trzymają je zamki.", Vec3::new(MX - 0.3, -2.45, MZ + 0.2)),
        el("siłownik ustawiający wózek", "Siłownik hydrauliczny między goleń a wózkiem. W powietrzu trzyma wózek pochylony, żeby przy lądowaniu koła dotykały pasa po kolei, a przed schowaniem ustawia go tak, by sześć kół zmieściło się we wnęce.", Vec3::new(MX + 0.8, -4.6, MZ)),
        el("tylna oś skrętna", "Tylna oś każdego wózka może się lekko skręcać – w przeciwną stronę niż koło przednie, podobnie jak w niektórych autobusach przegubowych. W ciasnych zakrętach opony mniej się ścierają, a koła nie szorują bokiem po płycie. Steruje nią automatycznie ten sam układ, co kołem przednim.", Vec3::new(MX + crate::model::gear::AXLE, wy + 0.3, MZ + 0.95)),
        el("przewody hydrauliczne", "Sztywne rurki i elastyczne węże biegnące wzdłuż goleni i belki wózka. Doprowadzają płyn pod ciśnieniem do hamulców każdego koła i do siłowników. Na złączach ruchomych są węże, które wyginają się przy pracy amortyzatora i przy chowaniu.", Vec3::new(MX + 0.42, -4.6, MZ + 0.3)),
        el("drzwi wnęk podwozia", "Wnęki podwozia głównego są w owiewce pod kadłubem. Duże drzwi otwierają się tylko na czas chowania i wypuszczania, a potem zamykają – wnęka zostaje zakryta i nie zwiększa oporu. Osłona przymocowana do goleni zamyka szczelinę w spodzie skrzydła.", Vec3::new(MX, crate::model::a350::belly_y(MX, 1.4) - 0.05, 1.4)),
        el("hamulce węglowe", "W każdym z dwunastu kół głównych jest pakiet tarcz z kompozytu węglowego: na przemian tarcze obracające się z kołem i nieruchome. Hydrauliczne tłoczki ściskają je przy hamowaniu. Węgiel jest lekki i znosi bardzo wysoką temperaturę – po hamowaniu tarcze nagrzewają się do kilkuset stopni. Na obudowie są dwa trzpienie zużycia: im mniej wystają, tym cieńsze tarcze – mechanik sprawdza to okiem przy obchodzie. Czujnik temperatury każdego hamulca wysyła odczyt do kokpitu.", Vec3::new(MX - crate::model::gear::AXLE, wy, MZ + 0.36)),
        el("opony", "Koła główne A350-1000 mają opony radialne o średnicy ok. 1,27 m (rozmiar 50×20R22), przednie – ok. 1,05 m. Pompuje się je azotem, a nie powietrzem – azot nie podtrzymuje ognia i nie zawiera wilgoci; ciśnienie jest kilka razy wyższe niż w samochodzie. Bieżnik ma tylko rowki wzdłuż obwodu, które odprowadzają wodę spod opony. W feldze są bezpieczniki: gdy hamulce za mocno ją nagrzeją, wypuszczają gaz, zanim opona mogłaby pęknąć.", Vec3::new(MX - crate::model::gear::AXLE, wy + 0.5, MZ + 0.9)),
        el("felga i czujnik ciśnienia", "Felga składa się z dwóch połówek skręconych wieńcem śrub – inaczej nie dałoby się założyć sztywnej opony. Na tarczy jest zawór do pompowania z kapturkiem, zawór nadmiarowy i czujnik ciśnienia: piloci widzą ciśnienie w każdej oponie na ekranie, bez wychodzenia z kokpitu.", Vec3::new(MX, wy + 0.2, MZ + 1.0)),
        el("zamek górny", "Po schowaniu goleni rolka na jej tylnej stronie wchodzi w hak zamka w konstrukcji nad wnęką. Zamek trzyma podwozie w locie bez ciśnienia w siłowniku. Przy wypuszczaniu otwiera go mały siłownik, a gdyby zawiodła hydraulika – układ awaryjny; goleń opada wtedy pod własnym ciężarem.", Vec3::new(MX + 0.4, -3.2, MZ)),
        el("zawór napełniania amortyzatora", "Mały zawór na cylindrze goleni, z kapturkiem. Przez niego mechanik sprawdza i uzupełnia azot w amortyzatorze. Obok jest tabliczka z wykresem: ile tłoczyska powinno być widać przy danym ciśnieniu.", Vec3::new(MX + 0.06, -2.4, MZ + 0.3)),
        el("podwozie przednie", "Przednia goleń z dwoma kołami, pod kokpitem. Ma własny amortyzator, a przed nią są dwa zastrzały: górny w kształcie litery A i dolny, który po wypuszczeniu prostuje się i blokuje zamkiem ze sprężynami. Chowa się do przodu – gdyby zawiodła hydraulika, pęd powietrza pomaga ją wypuścić. Koła przednie nie mają hamulców.", Vec3::new(NX, -5.0, 0.55)),
        el("sterowanie kołem przednim", "Siłowniki hydrauliczne obracają dolną część przedniej goleni razem z kołami. Na ziemi pilot skręca małą kierownicą przy bocznym oknie – nawet o ok. 70° – a pedałami w czasie rozbiegu, o kilka stopni. Gdy samolot jest holowany, sterowanie się odłącza, żeby ciągnik mógł swobodnie obracać kołem.", Vec3::new(NX + 0.25, -4.1, 0.25)),
        el("panele serwisowe", "Po bokach przedniej goleni są dwa małe panele dla obsługi naziemnej: gniazdo słuchawek do rozmowy z kokpitem, przycisk wezwania pilotów, wyłącznik awaryjny APU i przełącznik odłączający sterowanie kołem przy holowaniu.", Vec3::new(NX + 0.1, -3.9, 0.3)),
        el("reflektory kołowania i startu", "Na goleni przedniej są reflektory, które świecą do przodu podczas kołowania i startu, oraz reflektory oświetlające zjazd z drogi startowej na boki. Są przymocowane do goleni, więc chowają się razem z nią.", TAXI_LAMP),
    ]
}

pub fn doors() -> Vec<Element> {
    let mut v: Vec<Element> = ["drzwi 1L", "drzwi 2L", "drzwi 3L", "drzwi 4L"]
        .iter()
        .zip(PAX_DOORS)
        .map(|(n, x)| el(n, "Drzwi pasażerskie z własną zjeżdżalnią ewakuacyjną.", fus_pt(x, 1.42, 0.05)))
        .collect();
    v.push(el("luk ładunkowy", "Duże drzwi dolnego pokładu – przez nie ładuje się kontenery.", fus_pt(crate::cy::CARGO_X[0], 2.15, 0.05)));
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
        el("beacon", "Czerwone migające światła: na grzbiecie między drzwiami 1 a 2 i pod brzuchem, na owiewce centropłata – włączone, gdy pracują silniki.", m::beacons()[0].0 + Vec3::Y * 0.2),
        el("reflektory lądowania", "Silne reflektory u nasady skrzydeł – oświetlają pas przy lądowaniu.", m::wing_pt(4.2, 0.02, false)),
        el("reflektory na goleni przedniej", "Pięć reflektorów na goleni przedniej: pośrodku reflektor kołowania (szeroka wiązka przed samolotem), nad nim dwa startowe (wąskie, daleko sięgające) i po bokach dwa reflektory zjazdu z pasa, świecące ukośnie w boki zakrętu. Chowają się razem z podwoziem.", crate::model::gear::TAXI_LAMP),
        el("reflektory skrzydła i silnika", "Na obu burtach przed skrzydłem: wyższy reflektor oświetla krawędź natarcia skrzydła, niższy – wlot silnika. Załoga sprawdza nimi nocą, czy osadza się lód.", m::scan_lamps()[0].0 + Vec3::Z * 0.3),
        el("światła logo", "Na górze statecznika poziomego przy kadłubie – świecą w górę na statecznik pionowy z logo linii lotniczej.", m::logo_lamp().0 + Vec3::Y * 0.3),
        el("lampy kamer kołowania", "Na spodzie kadłuba przy podwoziu przednim i na owiewce przed wnękami głównymi. Oświetlają koła, żeby kamery kołowania pokazywały pilotom podwozie także nocą.", m::cam_lamps()[0].0),
        el("oświetlenie ładowni", "Przy drzwiach obu ładowni: lampa pod sufitem oświetla wnętrze, a reflektor nad drzwiami – płytę przy drzwiach, gdzie podjeżdża podnośnik z kontenerami.", m::cargo_lamps()[1].0),
        el("lampy wnęk podwozia", "Kopułki w suficie wnęk podwozia. Mechanik zapala je przy obchodzie samolotu nocą, żeby obejrzeć podwozie i przewody.", m::well_lamps()[0].0),
    ]
}

pub fn apu() -> Vec<Element> {
    use crate::model::apu::{self as ap, AY};
    let (yc, _, _) = fus_sec(TAIL_X);
    let mid = |x: (f32, f32)| (x.0 + x.1) / 2.0;
    vec![
        el("APU", "Mała turbina gazowa w ogonie (Honeywell HGT1700, ok. 1700 KM) – daje prąd i sprężone powietrze, gdy silniki stoją.", fus_pt(34.6, 0.9, 0.05)),
        el("ściana ogniowa", "Ognioodporna przegroda oddzielająca przedział APU od reszty kadłuba. Wszystkie przewody przechodzą przez nią w szczelnych przepustach.", fus_pt(crate::model::cabin::APU_FW_X, 1.2, -0.3)),
        el("rozrusznik-prądnica", "Na postoju kręci wirnikiem przy rozruchu (zasilany z akumulatorów), a potem pracuje jako prądnica i zasila samolot.", ap::gen_center() + Vec3::new(0.0, 0.22, 0.12)),
        el("skrzynka napędów", "Przekładnia zmniejszająca obroty wirnika dla prądnicy, pomp paliwa i oleju. Pod nią misa olejowa z filtrem i wziernikiem.", Vec3::new(mid(ap::X_GB), AY - 0.3, 0.22)),
        el("moduł paliwowy", "Pompa i dozownik paliwa sterowane przez komputer APU – podają paliwo do wtryskiwaczy komory spalania.", Vec3::new(mid(ap::X_GB), AY - 0.05, 0.36)),
        el("chłodnica oleju", "Olej oddaje ciepło powietrzu, które zasysa strumień spalin w eżektorze – APU nie potrzebuje osobnego wentylatora.", Vec3::new(mid(ap::X_GB), AY + 0.42, 0.0)),
        el("sprężarka obciążeniowa", "Osobny wirnik, który ściska powietrze dla samolotu. Łopatki kierownicy wlotowej ustawiają, ile powietrza bierze.", Vec3::new(mid(ap::X_LC), AY + 0.3, 0.3)),
        el("wlot powietrza APU", "Klapa na spodzie stożka ogonowego, z lewej strony – otwiera się, gdy APU pracuje. Kanał prowadzi powietrze do komory wlotowej.", ap::flap_mid() + Vec3::new(0.0, -0.05, 0.05)),
        el("sprężarka napędowa", "Dwa wirniki promieniowe ściskają powietrze do spalania ok. 4 razy.", Vec3::new(mid(ap::X_PC), AY + 0.36, 0.2)),
        el("komora spalania", "Pierścieniowa, z wtryskiwaczami na kolektorze paliwa i dwiema świecami zapłonowymi zasilanymi ze wzbudnicy.", Vec3::new(mid(ap::X_CB), AY + 0.3, 0.32)),
        el("turbina", "Trzy stopnie łopatek kręcone przez spaliny napędzają oba wirniki sprężarek i prądnicę. Za nią wieniec czujników temperatury spalin (EGT).", Vec3::new(mid(ap::X_TB), AY + 0.28, 0.12)),
        el("tłumik", "Wygłusza hałas spalin. Przed nim eżektor – szczelina, przez którą strumień spalin zasysa powietrze chłodzące olej i przedział.", Vec3::new(mid(ap::X_MUF), AY + 0.3, 0.1)),
        el("zawór upustowy APU", "Otwiera i zamyka dopływ sprężonego powietrza do samolotu (przycisk APU BLEED). Nadmiar powietrza zawór przeciwpompażowy zrzuca do wylotu.", ap::VALVE + Vec3::new(0.0, 0.12, 0.05)),
        el("butla gaśnicza APU", "Stoi przed ścianą ogniową. Przy pożarze wypuszcza środek gaśniczy przewodem do dyszy w przedziale APU. Pożar wykrywają pętle czujników wokół APU.", ap::BOTTLE + Vec3::new(0.0, 0.1, 0.1)),
        el("wylot spalin APU", "Otwór na samym końcu kadłuba – tędy uchodzą spaliny APU.", Vec3::new(TAIL_X, yc, 0.0)),
    ]
}
