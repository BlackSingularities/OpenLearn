# Źródła i licencje materiałów zewnętrznych

Model Airbusa A320 jest budowany w kodzie programu (`src/model/a320.rs`) z równań i liczb; źródła liczb są
dopisywane tutaj razem z kolejnymi podzespołami. Gotowe siatki i tekstury z modeli innych autorów są wymienione
niżej z autorem i licencją.

- **Kokpit i podwozie A320 (siatki i tekstury)** – model „A320 Cockpit 2”, autor davidmarton1987
  (https://sketchfab.com/davidmarton1987), źródło
  https://sketchfab.com/3d-models/a320-cockpit-2-5fb0c671a91042c1a9d8f2cf3e2df021, licencja Creative Commons
  Uznanie autorstwa 4.0 (CC BY 4.0, http://creativecommons.org/licenses/by/4.0/). Zmiany: z modelu wycięto
  wnętrze kokpitu oraz goleń przednią i główne z kołami (bez kadłuba, kabiny, silników i malowania),
  przeliczono je na układ i skalę programu, tekstury połączono w jeden atlas; sidestick, dźwignie i pedały
  oraz części podwozia (goleń, tłoczysko, nożyce, zastrzał) rozdzielono na ruchome bryły; koła, hamulce, drzwi
  i siłowniki chowania z modelu zastąpiono własnymi (niżej) (`assets/a320_cockpit/`, `assets/a320_gear/`, `src/model/a320_ckmesh.rs`).

- **Detale zewnętrzne A320 (siatki)** – model „Airbus A320-200”, autor Dlourine
  (https://sketchfab.com/fDlruosne), źródło
  https://sketchfab.com/3d-models/airbus-a320-200-02470bf974e645f78f5d9385a333e9e0, licencja Creative Commons
  Uznanie autorstwa 4.0 (CC BY 4.0, http://creativecommons.org/licenses/by/4.0/). Użyte części: pylony silników,
  owiewki prowadnic klap, anteny i kopuły łączności, wycieraczki, sondy ciśnienia, paski odgromowe owiewki
  radaru, płetwy na gondolach i odprowadzacze ładunków. Zmiany: części przeliczono na układ i skalę programu,
  dosunięto do własnego poszycia, uproszczono ich siatki i nadano im kolory programu (`assets/a320_outer/`,
  `src/model/a320_outer.rs`). Z pomiarów tego modelu pochodzą też przekroje czubka nosa (do 0,75 m) i narożniki
  okien kokpitu (`src/model/a320.rs`, `src/model/a320_skin.rs`). Reszta kadłuba, skrzydła i usterzenie nie
  pochodzą z tego modelu.

- **Płatowiec (kadłub, owiewka skrzydła, skrzydło, usterzenie, położenie gondoli i podwozia)** – wymiary zmierzone
  przekrojami we własnych modelach SketchUp autora programu (narzędzie `tools/skp/skp.py` czyta pliki `.skp`
  i zapisuje trójkąty do pomiarów; do programu trafiają wyłącznie tabele liczb) oraz ogólnodostępne wymiary
  z dokumentacji lotniskowej Airbusa (*A320 Aircraft Characteristics – Airport and Maintenance Planning*):
  długość, rozpiętość, wysokość, rozstaw i baza kół.
- **Silnik CFM56-5B** (`src/model/cfm56.rs`) – narysowany od zera; proporcje gondoli, dyszy i drzwi odwracacza zmierzone na
  ogólnodostępnych zdjęciach A320 z boku (Wikimedia Commons, Flickr, YouTube), wygląd osprzętu pod osłonami, wentylatora
  i siłowników drzwi porównany ze zdjęciami z obsługi technicznej (Flickr/Airliners.sk, ELFC, Safran), rozkład stopni –
  z publicznego rysunku przekroju silnika. Zdjęć nie ma w programie; dane silnika (średnica wentylatora 68,3 cala,
  liczba łopat i stopni, obroty wałów, stosunek obejścia, odwracacz z czterema drzwiami) z ogólnodostępnych opisów
  producenta CFM International i dokumentacji lotniskowej Airbusa. Wymiary i położenia drobnych części (w tym osprzętu rdzenia
  i łożysk), przebieg przewodów
  i kąt otwarcia drzwi – przybliżone, poglądowe.
- **Podwozie, drzwi, okna, światła i APU A320** – położenia okien, wyjść nad skrzydłem, okien kokpitu, beaconów
  i golenia z pomiarów własnych modeli autora; wymiary drzwi i luków, rozstaw i baza kół, rozmieszczenie świateł
  zewnętrznych i położenie APU (Honeywell 131-9A) z dokumentacji lotniskowej Airbusa i ogólnodostępnych opisów
  producentów. Wszystko zbudowane w kodzie z tych liczb, bez gotowych siatek.
- **Kabina i ładownie A320** – podłoga, rzędy foteli, schowki, kuchnie i toalety z pomiarów wnętrza we własnym
  modelu autora; kontenery LD3-45 i ładownie z dokumentacji Airbusa. Zbudowane w kodzie, bez gotowych siatek.
- **Wyposażenie kabiny A320** (`src/model/a320_cabfit.rs`) – narysowane od zera: fotele, schowki, panele nad fotelami,
  sufit, okna, wyjścia nad skrzydłem, kuchnie i toalety. Wygląd porównany ze zdjęciami kabin A320 z Wikimedia Commons
  (m.in. Lufthansa D-AIQK i D-AIUR, AirSial, Thai AirAsia, easyJet G-EZRV i kuchnia GB Airways G-TTOI). Zdjęć nie ma
  w programie. Wymiary drobnych części i układ kuchni są przybliżone, poglądowe.
- **Detale kabiny i stanowiska załogi A320** (`src/model/a320_cabcrew.rs`, `a320_cabfit.rs`) – narysowane od zera:
  składane siedzenia załogi, panel kabiny ze słuchawką, zasłony, oparcia z siatką i zatrzaskiem stolika, kontenery
  i dzbanki w kuchni, tabliczki. Wygląd porównany ze zdjęciami z Wikimedia Commons (m.in. stanowisko załogi easyJet,
  drzwi A319 i A320, kabiny IndiGo, Air Arabia, Finnair OH-LXK i Austrian OE-LXD). Zdjęć nie ma w programie. Przybliżone
  są obraz na panelu kabiny, napisy i numery kontenerów, temperatura na piecu oraz szerokość przedniego siedzenia
  załogi: w prawdziwym samolocie jest podwójne, tu mieści się pojedyncze.
- **Okna pasażerskie A320** (`src/model/a320_window.rs`) – narysowane od zera: kuta rama z nitami, szyby, uszczelka,
  ramka w wykładzinie i roleta. Układ szyb i otworek według magazynu Airbus „Safety first” i opisu firmy NORDAM, która
  robi te okna; wygląd porównany ze zdjęciami z Wikimedia Commons (okna A321 Lufthansy, kabina na lotnisku Schönefeld,
  rama okna VMD, okna B747-8 bez wykładziny). Zdjęć nie ma w programie. Grubości szyb i uszczelki, liczba nitów
  i zakrętek oraz kształt ramki są przybliżone.
- **Obraz ekranów kokpitu A320** – PFD, ND, E/WD, SD, ISIS, MCDU, zegar i radia rysowane w kodzie od zera (także pismo),
  według ogólnodostępnych opisów kokpitu Airbusa; kładzione na szybki ekranów modelu kokpitu (wyżej). Zdjęcia
  prawdziwych ekranów służyły tylko do porównania układu i barw – żadnego nie ma w programie.
- **Radar pogodowy i nos A320 pod owiewką** – antena, napęd, falowód, gródź, anteny ILS i podpórki zbudowane w kodzie
  (`src/model/a320_radar.rs`). Zdjęcia otwartych nosów A320 z obsługi technicznej służyły tylko do porównania układu –
  żadnego nie ma w programie; wielkości drobnych części są przybliżone. Obrys nosa z boku zmierzony na dwóch bocznych
  zdjęciach A320 (aircraftrecognitionguide.com, alamy.com).
- **Dźwignie ciągu i dźwignia klap A320** – bryły zbudowane w kodzie (`src/model/a320_cockpit.rs`), bez gotowej siatki.
- **Skrzydło, usterzenie i systemy A320** – położenia klap, zakresy wychyleń sterów i parametry systemów
  (hydraulika 3000 psi, sieć 115 V/400 Hz i 28 V, zbiorniki paliwa, upust powietrza) według ogólnodostępnych opisów
  Airbusa A320; strony dolnego ekranu ECAM (HYD, ELEC, FUEL, BLEED) rysowane w kodzie od zera, uproszczone.
- **Warianty rodziny A320** – długości kadłubów A318, A319 i A321, liczba wyjść, wysokość statecznika A318
  i rodzaje silników z dokumentacji lotniskowej Airbusa. Kadłub wydłużany albo skracany o całe ramy (0,538 m),
  więc A318 ma w modelu ok. 31,7 m zamiast 31,4 m. Silniki V2500, LEAP-1A i PW1100G to przeskalowana gondola
  CFM56 (pokazują różnicę proporcji, nie szczegóły); sharklety zbudowane w kodzie według zdjęć i opisów Airbusa.
- **Kadłub, radar pogodowy i rejestratory A320** – rozstaw wręg, podłoga i gródź tylna z pomiarów własnego modelu
  autora; skrzynia centropłatu z obrysu skrzydła (dźwigary na 15% i 60% cięciwy nasady – przybliżenie); radar
  (antena ok. 0,66 m), regały awioniki i rejestratory FDR i CVR – położenia i wielkości przybliżone według
  ogólnodostępnych opisów Airbusa i producentów; dane rejestratorów (25 h zapisu, próby 3400 g, 1100 °C, 6000 m,
  lokalizator 37,5 kHz przez 90 dni) z wymagań EASA i ICAO. Obraz radaru na ND rysowany w kodzie, uproszczony.
- **Cykl lotu A320** – lotnisko (pas 3 km, droga równoległa, płyta ze stanowiskiem) i holownik zbudowane w kodzie,
  bez wzorca konkretnego lotniska. Ruch przybliżony: rozbieg ok. 2,3 m/s², rotacja przy ok. 145 węzłach (3°/s),
  ścieżka podejścia 3°, hamowanie ok. 2 m/s²; czas kołowania i przelotu skrócony. Wartości ogólne (przelot ok.
  830 km/h na 10–12 km, ok. 2,5 t paliwa na godzinę, postój 30–45 min) z ogólnodostępnych materiałów Airbusa.
- **Laboratoria skrzydła A320** – przeniesione z wersji webowej i modelu A350, przeliczone dla A320: powierzchnia
  122,6 m², rozpiętość 34,1 m, MTOW 78 t, MLW 66 t (dane Airbusa). Opływ profilu z teorii przepływu potencjalnego
  (przybliżenie), profile porównawcze NACA z ogólnodostępnych wzorów. Wychylenia klap (do 35°), slotów (27°)
  i spoilerów, rozkład siły nośnej, wiry brzegowe i opór indukowany (e ≈ 0,8) – wartości przybliżone; kategoria
  turbulencji i odstępy z przepisów ICAO.
- **Laboratoria usterzenia A320** – przeniesione z wersji webowej i modelu A350. SCA liczona z obrysu skrzydła
  modelu (ok. 4,6 m; według Airbusa 4,29 m), punkt neutralny i równowaga momentów – model uproszczony. Masy
  A320ceo (MTOW 78 t, MZFW 62,5 t), 180 miejsc, ładownie (ok. 3,4 t i 4,5 t) i zbiorniki (skrzydła 2 × ok. 6,2 t,
  centralny ok. 6,5 t) według ogólnodostępnych danych Airbusa; obwiednia środka ciężkości, masa pustego samolotu
  i trymer do startu – przybliżone. Fugoida ze wzorów Lanchestera.
- **Laboratoria podwozia i świateł A320** – przeniesione z wersji webowej i modelu A350. Skok amortyzatora
  głównego (ok. 47 cm), rozstaw osi (12,6 m) i kół głównych (7,6 m), skręt kół przednich tillerem (75°), cztery
  hamowane koła główne i ustawienia autobrake LO/MED (ok. 1,7 i 3 m/s²) według ogólnodostępnych danych Airbusa;
  ciśnienia gazu, nagrzewanie tarcz i szerokość potrzebna do zawrócenia – model uproszczony (zapas 3 m od
  krawędzi jak dla samolotów kodu C). Światła lotniska (krawędzie, oś, próg, podejście, PAPI, drogi kołowania)
  według ogólnych zasad ICAO, rozmieszczenie poglądowe.
- **Światła zewnętrzne A320** – rozmieszczenie, przełączniki, moc reflektorów (600 i 400 W), zapalanie reflektora
  lądowania po wysunięciu i rytm beaconu (ok. 55 błysków na minutę) według ogólnodostępnych opisów oświetlenia
  A320; wygląd porównany ze zdjęciami z Wikimedia Commons (klosz w krawędzi natarcia końcówki skrzydła, cztery
  lampy na goleni, reflektor między kadłubem a zastrzałem podwozia, lampa pod wylotem APU). Zdjęcia nie są częścią
  programu. Wymiary lamp, wnętrza kloszy, mechanizm i wnęka reflektora lądowania oraz odstęp podwójnych błysków
  stroboskopów – przybliżone.
- **Laboratoria drzwi A320** – przebiegi etapami przeniesione z wersji webowej. Drzwi typu C 0,81 × 1,85 m, próg
  ok. 3,4 m nad płytą, otwieranie (uniesienie, wysunięcie, obrót do przodu na ramieniu), uzbrajanie zjeżdżalni
  (drążek w uchwytach podłogi), lampki SLIDE ARMED i CABIN PRESSURE, wyjścia nad skrzydłem z klapą odskakującą
  do góry i próba ewakuacji w 90 s według ogólnodostępnych opisów Airbusa i przepisów (CS-25). Kształt i wymiary
  zjeżdżalni, czasy napełniania i rytm ewakuacji (ok. 1 osoba na sekundę przez drzwi) – przybliżone; różnica
  ciśnień 0,55 bara i powierzchnia drzwi ok. 1,5 m² – wartości zaokrąglone. Wnętrze drzwi (dźwignie, pojemnik
  zjeżdżalni) – poglądowe.
- **Laboratoria APU A320** – symulacja i model APU przeniesione z wersji A350 (ta sama rodzina Honeywell) i dopasowane
  do 131-9A: prądnica 90 kVA, wlot z klapą na prawej burcie stożka, ściana ogniowa, butla gaśnicza i pętle czujników
  pożaru. Przebieg rozruchu (zapłon ok. 7%, odłączenie rozrusznika ok. 55%, AVAIL), chłodzenie po upuście, samoczynne
  wyłączenia i procedura APU FIRE według ogólnodostępnych opisów Airbusa i Honeywella. Wymiary części, ciśnienia
  i temperatury w stacjach, zużycie paliwa i krzywe obrotów i EGT – przybliżone, poglądowe.
- **Klimatyzacja, ciśnienie i dekompresja A320** – układ według ogólnodostępnych opisów Airbusa: upust z 5. i 9.
  stopnia sprężarki, chłodnica w pylonie, dwa pakiety w owiewce pod centropłatem, mieszalnik z recyrkulacją przez
  filtry HEPA, trzy strefy temperatury z zaworami trim, jeden zawór wylotowy z dwiema klapkami na prawej burcie
  za tylną ładownią, dwa zawory bezpieczeństwa (8,6 psi) w tylnej grodzi, strony ECAM BLEED, COND i CAB PRESS
  (uproszczone), maski pasażerów wypadające przy kabinie na ok. 14 000 ft, cztery na trzy fotele. Wymiary
  i położenia przewodów, temperatury, prawo sterowania ciśnieniem i przebieg zniżania awaryjnego – przybliżone,
  poglądowe.
- **Woda, załadunek i pożar ładowni A320** – według ogólnodostępnych opisów Airbusa: zbiornik wody pitnej ok. 200 l
  za przednią ładownią, ciśnienie w zbiorniku z upustu silników albo ze sprężarki, zbiornik ścieków ok. 170 l
  z tyłu, toalety próżniowe z generatorem podciśnienia poniżej 16 000 ft, dwa podgrzewane maszty odpływowe,
  kontenery LD3-45 (przednia ładownia 3, tylna 4) i ładownia luzem, jedna butla z halonem na obie ładownie
  (jedna dysza z przodu, dwie z tyłu), czujniki dymu w parach. Położenia rur, zbiorników, paneli i butli,
  podnośniki i wózki, środek ciężkości i stężenia gazu – przybliżone, poglądowe.
- **Laboratoria radaru pogodowego A320** – model pogody przeniesiony z modułu radaru A350 (komórki opadów
  w dBZ, wiązka ok. 3,5°, krzywizna Ziemi, odbicia od ziemi, turbulencje w trybie WX+T do 40 NM); ostrzeganie
  o uskoku wiatru (PWS) poniżej 1500 ft według ogólnodostępnych opisów Airbusa: W/S AHEAD bursztynowe i czerwone,
  WINDSHEAR z czujników samolotu. Burze, mikroburst, przyspieszony czas podejścia i skala miniatury – poglądowe.
- **Laboratoria rejestratorów lotu A320** – przebiegi przeniesione z modułu „Czarne skrzynki” A350: budowa
  rejestratora (moduł pamięci z pancerzem, izolacją i blokiem parafiny, nadajnik podwodny 37,5 kHz przez 90 dni),
  próby wytrzymałości według ogólnodostępnych wymagań dla rejestratorów (3400 g, 227 kg z 3 m, 22 kN, 1100 °C
  przez 60 min, 6000 m), nadajnik ELT 406 MHz z systemem COSPAS-SARSAT. Położenie ELT, stół, wymiary części
  i przebieg poszukiwań – przybliżone, poglądowe.
- **Laboratoria elektryki A320** – przebiegi przeniesione z modułu „Elektryka” A350 i przerobione na sieć A320
  według ogólnodostępnych opisów samolotu: po jednym generatorze IDG 90 kVA na silnik (115/200 V, 400 Hz),
  generator APU, zasilanie z płyty 90 kVA przez gniazdo za przednim podwoziem, dwa akumulatory 28 V, prostowniki
  TR 1, TR 2 i ESS TR, szyny AC 1/2, AC ESS, DC 1/2, DC ESS i DC BAT, pierwszeństwo źródeł (generator silnika,
  zasilanie z płyty, APU), odcinanie kuchni przy jednym generatorze, przetwornica statyczna oraz RAT napędzająca
  niebieski układ hydrauliczny i generator awaryjny ok. 5 kVA. Strona ELEC, położenie RAT i generatora
  awaryjnego, wymiary RAT i wózka GPU, obciążenia i czasy przełączeń – przybliżone, poglądowe.
- **Skrzydło A320 i jego wnętrze** (`src/model/a320_wing.rs`) – narysowane od zera; kształt i kolory porównane
  z ogólnodostępnymi zdjęciami hal montażu, otwartych skrzydeł i wnęk pod spoilerami (Getty Images, SmartCockpit,
  Aeropeep, The Points Guy, Abbott Aerospace, Boldmethod). Zdjęć nie ma w programie. 27 żeber i 12 prowadnic
  slotów według rysunku; wymiary otworów, przebieg rur i przewodów, siłowniki, przekładnie i pompy –
  przybliżone, poglądowe.
- **Klapy A320 i ich napęd** (`src/model/a320_flaps.rs`) – narysowane od zera; układ belki, szyny, wózka, korby
  i dźwigni owiewki według schematu przekroju prowadnicy i zdjęć zdjętych owiewek z Wikimedia Commons (zdjęć nie ma
  w programie). Wspólny napęd hydrauliczny, wały, przekładnie przy prowadnicach, łącznik klap i hamulce na końcach
  wałów według publicznych opisów. Kąty dla silników CFM56: klapy 0/0/10/15/20/35°, sloty 0/18/18/22/22/27°.
  Ruch wynika z geometrii mechanizmu; wymiary części, przebieg wału i opadanie owiewek – przybliżone.
- **APU A320 i jego komora** (`src/model/a320_apu.rs`) – narysowane od zera; układ i kolory porównane
  z ogólnodostępnymi zdjęciami Honeywell 131-9A i otwartej komory A320 (Honeywell Aerospace, Salvex, Bizjournals,
  LinkedIn). Zdjęć nie ma w programie. Dwustopniowa turbina według strony Honeywell, kanał wlotowy i maszt
  odwadniający na prawych drzwiach według materiałów szkoleniowych; wymiary i przebieg przewodów – przybliżone.
- **Stery A320 i ich napęd** (`src/model/a320_ctrl.rs`) – narysowane od zera; wygląd siłowników, wnęk i śruby trymera porównany
  z ogólnodostępnymi zdjęciami z obsługi technicznej (zdjęć nie ma w programie). Liczba siłowników według publicznych opisów A320,
  a ich wymiary i dokładne położenia są przybliżone.
- **Koła, hamulce, wnęki i drzwi podwozia A320** (`src/model/a320_wheel.rs`, `src/model/a320_gearbay.rs`,
  `src/model/a320_gear.rs`) – narysowane od zera; układ i wygląd porównane z ogólnodostępnymi zdjęciami goleni
  i otwartych drzwi samolotów rodziny A320 (Wikimedia Commons). Zdjęć nie ma w programie. Rozmiary opon
  (46×17R20 i 30×8,8R15) według tabeli Goodyear, położenie goleni i drzwi według dokumentacji lotniskowej Airbusa;
  siłowniki i kąty otwarcia – przybliżone, poglądowe.
- **Wyposażenie wnęk podwozia A320** (`src/model/a320_bayfit.rs`) – narysowane od zera: zbiornik, akumulator,
  zawory, zespół PTU, rury z obejmami i wiązki przewodów. Wygląd porównany ze zdjęciami wnęki w artykule
  „Automated Piping in an Airbus A320 Landing Gear Bay Using Graph-Based Design Languages”, Aerospace 2022, 9(3),
  140 (MDPI, CC BY 4.0). Zdjęć nie ma w programie. Układ i liczba części są przybliżone, poglądowe.
Materiały referencyjne wcześniejszego modelu A350 opisuje ten plik w wersji z tagiem `a350-final`.

## Pismo i ikony

- Ikony: [Phosphor Icons](https://phosphoricons.com) (MIT), przez bibliotekę `egui-phosphor`.
- Pismo: Segoe UI z systemu Windows (nie jest dołączone do programu).
