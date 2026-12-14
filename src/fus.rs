//! Kadłub od środka: przebiegi zakładek modułu „Kadłub i kabina” – droga powietrza klimatyzacji, dekompresja,
//! woda i toalety, załadunek ładowni i pożar w ładowni (etapy, ujęcia kamery, przewody z kierunkiem).

use glam::Vec3;

use crate::cy::CARGO_X;
use crate::model::a350;
use crate::model::cabin::{WASTE_X, WATER_X};
use crate::story::{st, Stage};

const D: [f32; 4] = a350::PAX_DOORS;
/// Butle gaśnicze ładowni: pod podłogą tuż za ładownią przednią, przed centropłatem.
pub const FIRE_BOTTLES_X: f32 = -7.0;
/// Butle gaśnicze stoją obok siebie po prawej stronie (od kamery): butla 1 bliżej burty.
pub const FIRE_BOTTLES_Z: [f32; 2] = [-1.25, -0.7];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FusMode {
    Press,
    Decomp,
    Water,
    Cargo,
    Fire,
}

pub fn stages(m: FusMode) -> &'static [Stage] {
    match m {
        FusMode::Press => {
            const S: &[Stage] = &[
                st("Upust z silnika", [255, 90, 31], 7.0, "Powietrze do kabiny pochodzi ze sprężarki silnika. Pierścieniowe kanały zbierają je z jednego z dwóch miejsc: zwykle ze środka sprężarki (ok. 300 °C), a gdy silnik pracuje słabo i ciśnienie jest tam za niskie – z jej końca (do ok. 500 °C). W pylonie gorące powietrze przechodzi przez chłodnicę owiewaną zimnym powietrzem z wentylatora i ochładza się do ok. 200 °C. Dalej rura biegnie wzdłuż przedniej krawędzi skrzydła do kadłuba."),
                st("Pakiety klimatyzacji", [226, 232, 240], 7.0, "Pod kadłubem, w owiewce między skrzydłami, stoją dwa pakiety klimatyzacji – tu widać lewy. Zawór na wejściu dawkuje, ile powietrza wpływa. Gorące powietrze oddaje najpierw ciepło w wymiennikach – blokach z cienkimi kanałami, przez które z drugiej strony płynie lodowate powietrze zassane wlotem w spodzie owiewki. Potem trafia do maszyny chłodzącej: sprężarka jeszcze je ściska, a w turbinie gwałtownie się rozpręża i mocno ochładza – jak spray, który robi się zimny, gdy się go używa. Turbina kręci przy tym sprężarką i wentylatorem. Na końcu oddzielacz wyłapuje krople wody."),
                st("Mieszalnik i recyrkulacja", [167, 139, 250], 7.0, "Przed centropłatem stoi mieszalnik – duży walec, tu przecięty na pół. Zimne, świeże powietrze z pakietów miesza się w nim mniej więcej pół na pół z powietrzem z kabiny. To powietrze zasysa spod podłogi wentylator recyrkulacji, a wcześniej przechodzi ono przez filtry HEPA – takie jak w szpitalach, zatrzymujące m.in. bakterie i wirusy. Dzięki temu pakiety mogą brać z silników mniej powietrza, a samolot spala mniej paliwa."),
                st("Nawiew i temperatura w strefach", [34, 211, 238], 14.0, "Z mieszalnika powietrze płynie rurami w bokach kadłuba w górę, do głównego kanału nad sufitem. Kokpit i kabina mają osobne nastawy: piloci obracają pokrętła COCKPIT i CABIN na panelu AIR nad głowami, a temperaturę w każdej strefie kabiny załoga może jeszcze poprawić z panelu przy drzwiach. Tu kokpit dostaje cieplej, a kabina chłodniej – strona COND na ekranie ECAM pokazuje, jak strefy dochodzą do nowych nastaw. Pakiety dają powietrze dla najchłodniejszej strefy, a do pozostałych zawory – pomarańczowe, nad sufitem – dodają odrobinę gorącego powietrza prosto z silnika (tzw. trim)."),
                st("Kabina", [224, 242, 254], 7.0, "Nawiewy nad schowkami wdmuchują powietrze, które opada wzdłuż ścian, płynie obok pasażerów i uchodzi kratkami przy podłodze. Powietrze płynie w poprzek kabiny, a nie wzdłuż niej, więc mniej przenosi się między rzędami. Całe powietrze w kabinie wymienia się co 2–3 minuty. Jest przy tym bardzo suche – na tej wysokości powietrze prawie nie ma pary wodnej – dlatego w długim locie warto pić wodę."),
                st("Zawór wylotowy i ciśnienie", [148, 163, 184], 7.0, "Spod podłogi część powietrza wraca do mieszalnika, a reszta płynie do zaworu wylotowego w spodzie kadłuba za skrzydłem. Automat przymyka go albo otwiera. Do kabiny przez cały czas wpływa mniej więcej tyle samo powietrza, więc im bardziej zawór jest przymknięty, tym wyższe ciśnienie w środku. W przelocie na wysokości ok. 12 km w kabinie jest ciśnienie jak na ok. 1800 m."),
                st("Zniżanie i uszy", [56, 189, 248], 7.0, "Samolot schodzi z 12 km, ale kabina musi zejść tylko z ok. 1800 m do wysokości lotniska. Piloci wpisują ją do komputera, a automat powoli otwiera zawór wylotowy tak, by ciśnienie w kabinie rosło łagodnie – o ok. 100 m na minutę. Mimo to w uszach może zatykać: powietrze w uchu środkowym musi się wyrównać przez wąski kanał prowadzący do gardła. Pomaga przełykanie, ziewanie albo żucie gumy, a małym dzieciom – picie."),
                st("Lądowanie i zawory bezpieczeństwa", [34, 197, 94], 7.0, "Po wylądowaniu automat otwiera zawór wylotowy na oścież – kabina nie może być pod ciśnieniem, gdy otwiera się drzwi. Na wypadek awarii automatu w tylnej grodzi są zawory bezpieczeństwa. Otwierają się same, bez prądu i komputera: gdy różnica ciśnień przekroczy dopuszczalną – nieco większą niż ok. 9,3 psi w przelocie – albo gdy na zewnątrz zrobi się wyższe niż w środku, np. przy bardzo szybkim zniżaniu. Dzięki temu kadłub nigdy nie jest obciążony bardziej, niż go zbudowano."),
            ];
            S
        }
        FusMode::Decomp => {
            const S: &[Stage] = &[
                st("Przelot na 12,5 km", [34, 197, 94], 5.0, "Samolot leci wysoko, a w kabinie ciśnienie jest jak na wysokości ok. 1800 m. Wszystko jest normalnie."),
                st("Dekompresja", [239, 68, 68], 7.0, "Kabina nagle traci szczelność. Powietrze ucieka w ułamku sekundy, gwałtownie się ochładza, a para wodna zamienia się w mgłę. Robi się zimno, w uszach trzaska."),
                st("Maski tlenowe", [250, 204, 21], 7.0, "Gdy ciśnienie w kabinie spada do takiego, jak na ok. 4 km, z paneli nad fotelami same wypadają maski tlenowe. Pociągnięcie maski uruchamia generator tlenu na ok. 12–15 minut. Najpierw maska dla siebie, potem dla dziecka."),
                st("Zniżanie awaryjne", [245, 158, 11], 32.0, "Piloci zakładają maski i od razu sprowadzają samolot na ok. 3 km, gdzie da się normalnie oddychać: na FCU ustawiają 10 000 stóp i kurs 45° w bok od drogi lotniczej, silniki schodzą na bieg jałowy, wysuwają się hamulce aerodynamiczne, a prędkość rośnie do największej dopuszczalnej. Samolot opada ok. 2 km na minutę. Najpierw widać początek zniżania w prawdziwym tempie, potem przebieg przeskakuje o ok. 4 minuty – do chwili, gdy samolot wyrównuje lot."),
                st("Bezpieczna wysokość", [56, 189, 248], 8.0, "Samolot leci na ok. 3 km. Można oddychać bez masek, a załoga kieruje się na najbliższe lotnisko."),
            ];
            S
        }
        FusMode::Water => {
            const S: &[Stage] = &[
                st("Napełnianie na ziemi", [96, 165, 250], 8.0, "Przed lotem pod tylną część samolotu podjeżdża cysterna z wodą pitną i podłącza wąż do panelu w spodzie kadłuba. Woda płynie do dwóch zbiorników pod podłogą (razem ok. 1100 litrów). Na krótkie loty nalewa się mniej – każdy litr to dodatkowy ciężar, a więc więcej spalonego paliwa."),
                st("Zbiorniki pod ciśnieniem", [165, 180, 252], 8.0, "W samolocie nie ma pompy do wody. Nad wodą w zbiornikach jest sprężone powietrze i to ono wypycha wodę do rur – tak jak w syfonie do wody gazowanej. Rury są owinięte izolacją, a miejscami podgrzewane, żeby woda nie zamarzła."),
                st("Do kuchni i umywalek", [56, 189, 248], 8.0, "Główna rura biegnie pod podłogą wzdłuż całej kabiny. Przy każdych drzwiach odchodzą od niej rurki w górę – do kuchni (kawa, herbata, piekarniki) i do umywalek w toaletach."),
                st("Podgrzewacz i szara woda", [245, 158, 11], 8.0, "Pod każdą umywalką mały podgrzewacz daje ciepłą wodę. Zużyta woda z umywalek i zlewów (tzw. szara woda) nie wraca do zbiornika – spływa rurą do masztu pod kadłubem. Maszt jest podgrzewany, więc woda nie zamarza, tylko rozpyla się w powietrzu z dala od samolotu."),
                st("Toaleta podciśnieniowa", [161, 98, 7], 8.0, "Po naciśnięciu przycisku na chwilę otwiera się zawór pod muszlą. Zbiornik ścieków jest połączony z powietrzem na zewnątrz, gdzie w locie ciśnienie jest kilka razy niższe niż w kabinie. Ta różnica zasysa zawartość z prędkością ponad 100 km/h. Spłukanie zużywa tylko ok. 0,2 litra wody."),
                st("Zbiorniki ścieków i obsługa", [120, 113, 108], 8.0, "Ścieki trafiają do zbiorników z tyłu samolotu. Na ziemi i nisko, gdy różnica ciśnień jest za mała, pracuje dodatkowa pompa, która wytwarza podciśnienie. Po locie zbiorniki opróżnia na ziemi specjalny pojazd przez zawór z tyłu kadłuba – nigdy w powietrzu."),
            ];
            S
        }
        FusMode::Cargo => {
            const S: &[Stage] = &[
                st("Drzwi ładowni", [56, 189, 248], 5.0, "Drzwi ładowni w prawym boku kadłuba otwierają się do góry. Przy każdych stoi podnośnik: przedni pomost podjeżdża do progu drzwi i trzyma jego wysokość, a tylna platforma czeka na dole na kontener."),
                st("Kontenery LD3", [167, 139, 250], 6.0, "Bagaż i ładunek jadą w kontenerach LD3, które z jednej strony są ścięte, żeby pasowały do zaokrąglonego kadłuba. Przywozi je mały ciągnik z pociągiem czterech wózków. Kontener zsuwa się z wózka na platformę, a ciągnik podsuwa następny wózek."),
                st("Ładownia przednia", [245, 158, 11], 16.0, "Platforma unosi kontener do progu, kontener przejeżdża przez pomost i drzwi, a potem jedzie po rolkach w podłodze na swoje miejsce, gdzie blokują go zaczepy. Ładownię zapełnia się od jej końca: najpierw miejsca najdalej od drzwi. Gdy pociąg jest pusty, odjeżdża, a podjeżdża następny."),
                st("Ładownia tylna", [34, 197, 94], 14.0, "W tym samym czasie przy drugich drzwiach, za wnęką podwozia, zapełnia się tylna ładownia. Każdy kontener ma swoje miejsce w planie załadunku – obsługa sprawdza numer kontenera, zanim go zablokuje."),
                st("Środek ciężkości", [239, 68, 68], 8.0, "Pomosty zjeżdżają, drzwi się zamykają i ryglują, a ciągniki odjeżdżają z pustymi wózkami. Od tego, jak ciężar rozłoży się między przodem a tyłem, zależy środek ciężkości samolotu – gdyby był za daleko z przodu albo z tyłu, samolotem trudno byłoby sterować."),
            ];
            S
        }
        FusMode::Fire => {
            const S: &[Stage] = &[
                st("Zarzewie", [249, 115, 22], 8.0, "W jednym z kontenerów w przedniej ładowni zaczyna się tlić bagaż – np. uszkodzona bateria w walizce. Ładownia jest zamknięta i nikt jej nie widzi, a w samolocie przy pożarze liczą się minuty. Dlatego ładownie mają własną, samoczynną ochronę."),
                st("Wykrycie dymu", [239, 68, 68], 8.0, "W suficie ładowni są czujniki dymu – wentylatory przepuszczają przez nie próbki powietrza. Gdy dwa niezależne czujniki wyczują dym, w kokpicie zapala się czerwona lampka alarmu, rozlega się dzwonek, a ekran ECAM pokazuje komunikat o dymie w ładowni i listę czynności."),
                st("Odcięcie wentylacji", [148, 163, 184], 8.0, "Zawory odcinają wentylację ładowni, a wentylator i ogrzewanie się wyłączają. Ładownia staje się szczelna: ogień nie dostaje świeżego tlenu, a dym nie przedostaje się do kabiny. Ściany ładowni są ognioodporne i wytrzymują płomień."),
                st("Wyładowanie gaśnicze", [226, 232, 240], 8.0, "Pilot naciska przycisk i pierwsza butla w ułamku sekundy wyrzuca gaz gaśniczy przez dysze w suficie. Gaz wypełnia całą ładownię i przerywa spalanie. W takim stężeniu nie szkodzi ludziom i nie zostawia osadu."),
                st("Utrzymanie stężenia", [165, 180, 252], 8.0, "Gaz powoli ucieka z ładowni, a tlący się bagaż mógłby znowu się zapalić. Dlatego druga butla dopuszcza gaz małym strumieniem przez wiele godzin. Od tego zapasu zależy, jak daleko od lotniska samolot może latać, np. nad oceanem."),
                st("Lądowanie na najbliższym lotnisku", [34, 197, 94], 8.0, "Gaz tłumi pożar, ale go całkiem nie gasi. Dlatego załoga od razu leci na najbliższe odpowiednie lotnisko. Po lądowaniu ładownię otwiera dopiero straż pożarna z kamerą termowizyjną – świeże powietrze mogłoby na nowo rozpalić ogień."),
            ];
            S
        }
    }
}

pub fn views(m: FusMode) -> Vec<(Vec3, Vec3)> {
    let v = |a: [f32; 3], b: [f32; 3]| (Vec3::from_array(a), Vec3::from_array(b));
    let e = a350::engine_origin();
    match m {
        FusMode::Press => {
            let (sv, _) = a350::aircon::safety_valves()[0];
            let (ov, _, _, _, _) = a350::aircon::outflow();
            vec![
                // lewy silnik w przekroju, od strony końcówki skrzydła: sprężarka, kanały upustu, pylon z chłodnicą
                // i dalej (na prześwietleniu) rura wzdłuż krawędzi natarcia do kadłuba
                (e + Vec3::new(-4.5, 2.6, 11.0), e + Vec3::new(0.6, 1.0, -0.8)),
                v([-8.8, -4.2, -3.6], [-4.6, -3.5, 0.9]),
                v([-8.3, -1.85, -3.4], [-6.95, -2.3, 0.7]),
                v([-15.0, 15.0, -24.0], [-6.0, -1.2, 3.0]),
                v([-4.0, 3.0, -12.0], [-6.0, 0.0, 1.5]),
                (ov + Vec3::new(-3.6, -1.6, -3.4), ov + Vec3::new(0.6, 0.7, 0.9)),
                v([4.0, 3.5, -13.0], [8.0, -0.6, 1.0]),
                (sv + Vec3::new(3.2, -0.2, -2.8), sv + Vec3::new(-0.3, -0.3, 0.2)),
            ]
        }
        FusMode::Decomp => vec![],
        FusMode::Water => vec![
            v([WATER_X - 4.0, -6.8, -6.5], [WATER_X + 0.4, -2.4, -0.3]),
            v([WATER_X - 4.0, -0.9, -5.2], [WATER_X, -1.8, 0.1]),
            // rura pod podłogą wzdłuż kabiny – z boku, z wysokości ładowni, pod podłogę
            v([-2.0, -1.9, -24.0], [-2.0, -1.2, 0.6]),
            // umywalka za drzwiami 2 i rura szarej wody do masztu pod kadłubem
            v([-14.0, -0.6, -10.5], [-16.0, -2.0, 0.8]),
            // toaleta przy drzwiach 3 i rura ścieków pod podłogą do zbiorników z tyłu
            v([13.5, 0.2, -19.0], [12.0, -1.2, 0.6]),
            v([WASTE_X - 3.5, -5.2, -6.5], [WASTE_X + 0.3, -2.2, 0.3]),
        ],
        FusMode::Cargo => vec![
            // drzwi i podnośniki – z zewnątrz, od prawej burty
            v([CARGO_X[0] + 7.0, -0.6, -15.0], [CARGO_X[0] + 0.5, -2.6, -4.5]),
            // pociąg wózków dojeżdża do podnośnika
            v([CARGO_X[0] + 15.0, 3.5, -28.0], [CARGO_X[0] + 1.0, -3.6, -8.0]),
            // od środka ładowni: kontenery wjeżdżają przez drzwi
            v([CARGO_X[0] + 5.2, 0.0, 16.0], [CARGO_X[0] + 1.2, -2.4, 0.0]),
            v([CARGO_X[1] + 1.4, 0.0, 16.0], [CARGO_X[1] - 2.6, -2.4, 0.0]),
            v([-6.0, 6.0, 48.0], [-4.0, -2.4, 0.0]),
        ],
        FusMode::Fire => vec![
            // tlący się kontener stoi w bliższym rzędzie (prawa burta)
            v([-13.2, -1.7, -5.8], [-16.7, -2.3, -1.4]),
            v([-13.6, -1.1, -5.4], [-17.0, -1.7, -1.6]),
            v([-18.5, -0.3, -6.8], [-16.0, -1.9, -0.8]),
            v([-2.5, -0.6, -6.5], [-9.5, -2.2, -0.6]),
            v([-14.0, -0.9, -5.8], [-17.0, -2.1, -1.2]),
            v([-32.0, 8.0, -30.0], [-8.0, -1.0, 0.0]),
        ],
    }
}

/// Przewody etapu: (etap, punkty, kolor).
pub fn flows(m: FusMode) -> Vec<(usize, Vec<Vec3>, [u8; 3])> {
    let e = a350::engine_origin();
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let mut out = Vec::new();
    match m {
        FusMode::Press => {
            use a350::aircon::{DUCT_Y, FAN, HEPA, MIXER, PACK_VALVE, PACK_Z, TRIM_Y, TRIM_Z, ZONES_X};
            let mx = MIXER;
            // 0: upust – z silnika, wzdłuż krawędzi natarcia, do zaworu pakietu
            out.push((0, vec![e + v(0.3, 0.6, 0.0), e + v(0.6, 1.4, 0.0), e + v(0.6, 2.2, 0.0), v(-4.6, -1.35, 6.0), v(-5.2, -1.6, 3.0), v(-6.9, -2.95, 1.6), PACK_VALVE], [255, 90, 31]));
            // 1: powietrze chłodzące (wlot – wymiennik – wylot) i powietrze pakietu (wymiennik – maszyna – oddzielacz)
            out.push((1, vec![v(-6.6, -4.7, 0.95), v(-6.6, -3.95, 0.95), v(-6.6, -3.45, 1.3), v(-6.0, -3.45, 1.48), v(-4.7, -3.8, 1.48), v(-3.7, -4.5, 1.48)], [125, 199, 255]));
            out.push((1, vec![PACK_VALVE, v(-7.1, -3.4, PACK_Z), v(-6.6, -3.55, 0.95), v(-5.95, -3.55, 0.95), v(-4.75, -3.55, 0.95), v(-4.45, -3.55, 0.62), v(-4.45, -3.15, 0.62)], [226, 232, 240]));
            // 2: z pakietu pod centropłatem do mieszalnika; z kabiny przez filtr i wentylator do mieszalnika
            out.push((2, vec![v(-4.45, -3.15, 0.62), v(-5.2, -3.08, 0.4), v(-6.6, -3.08, 0.12), v(mx.x, -3.08, 0.05), v(mx.x, -2.5, 0.05)], [56, 189, 248]));
            out.push((2, vec![v(-7.3, -0.98, 2.25), v(-7.05, -1.45, 1.55), HEPA, FAN, v(mx.x, -2.45, 0.05)], [167, 139, 250]));
            // 3: pion z mieszalnika do kanału nad sufitem i kanał wzdłuż kabiny; gorące powietrze trim do stref
            let top = v(mx.x - 0.1, DUCT_Y, 0.02);
            out.push((3, vec![v(mx.x, -2.0, 0.05), v(mx.x - 0.1, -1.3, 2.3), v(mx.x - 0.1, 1.2, 2.45), v(mx.x - 0.1, DUCT_Y + 0.05, 1.0), top], [34, 211, 238]));
            out.push((3, vec![top, v(-27.0, DUCT_Y, 0.02)], [34, 211, 238]));
            out.push((3, vec![top, v(22.0, DUCT_Y, 0.02)], [34, 211, 238]));
            let t0 = v(-7.2, TRIM_Y, TRIM_Z);
            out.push((3, vec![v(PACK_VALVE.x, -3.05, PACK_Z), v(-7.2, -2.7, 1.5), v(-7.2, -1.3, 2.35), v(-7.2, 1.25, 2.55), t0], [251, 146, 60]));
            out.push((3, vec![t0, v(ZONES_X[0], TRIM_Y, TRIM_Z)], [251, 146, 60]));
            out.push((3, vec![t0, v(ZONES_X[2], TRIM_Y, TRIM_Z)], [251, 146, 60]));
            for x in a350::aircon::grilles_x() {
                // obie burty: nawiew nad schowkami, opadanie wzdłuż okien, kratki wywiewne przy podłodze
                for s in [1.0f32, -1.0] {
                    out.push((4, vec![v(x, 1.7, 2.2 * s), v(x, 0.6, 2.45 * s), v(x, -0.7, 2.4 * s), v(x, -0.98, 2.25 * s)], [224, 242, 254]));
                }
            }
            let (ov, on, _, _, _) = a350::aircon::outflow();
            out.push((5, vec![v(-2.0, -1.4, 2.2), v(8.0, -1.5, 2.0), v(15.0, -2.4, 1.0), ov - on * 0.5, ov + on * 0.4], [148, 163, 184]));
        }
        FusMode::Water => {
            let w = WATER_X;
            let port = crate::cy::belly_port(w + 0.8);
            out.push((0, vec![v(port.x, port.y - 0.4, 0.6), v(port.x, port.y, 0.6), v(w + 0.6, -1.75, 0.3)], [96, 165, 250]));
            out.push((1, vec![v(w - 0.6, -1.75, -0.55), v(w + 0.6, -1.75, -0.55), v(w + 0.6, -1.75, 0.55), v(w - 0.6, -1.75, 0.55)], [165, 180, 252]));
            out.push((2, vec![v(w - 0.75, -1.3, 0.8), v(D[0] + 1.0, -1.3, 0.8)], [56, 189, 248]));
            for d in D {
                out.push((2, vec![v(d - 1.1, -1.3, 0.8), v(d - 1.1, -0.2, 1.2)], [56, 189, 248]));
            }
            // szara woda z umywalki za drzwiami 2 do przedniego masztu odpływowego
            let mast = -19.5 - a350::PF;
            out.push((3, vec![v(D[1] + 1.35, -0.4, 1.2), v(D[1] + 1.0, -1.4, 0.8), v(mast + 0.3, -1.4, 0.6), v(mast, -3.6, 0.6), v(mast, -4.3, 0.6)], [245, 158, 11]));
            out.push((4, vec![v(D[2] - 1.5, -0.2, 1.1), v(D[2] - 1.5, -1.5, 0.6), v(WASTE_X - 2.0, -1.5, 0.4), v(WASTE_X - 0.5, -1.85, 0.4)], [161, 98, 7]));
            let lav = crate::cy::belly_port(WASTE_X + 0.7);
            out.push((5, vec![v(WASTE_X, -2.2, 0.0), v(lav.x, lav.y + 0.2, -0.3), v(lav.x, lav.y - 0.5, -0.6)], [120, 113, 108]));
            // odpowietrzenie zbiorników ścieków za burtę – to przez nie w locie działa podciśnienie
            let vent = crate::cy::belly_port(WASTE_X + 2.6);
            out.push((5, vec![v(WASTE_X + 0.4, -1.3, 0.6), v(WASTE_X + 1.6, -1.6, 0.9), v(vent.x, vent.y + 0.3, 0.6), v(vent.x, vent.y - 0.3, 0.6)], [203, 213, 225]));
        }
        FusMode::Fire => {
            let [z1, z2] = FIRE_BOTTLES_Z;
            out.push((3, vec![v(FIRE_BOTTLES_X, -2.15, z1), v(FIRE_BOTTLES_X - 0.4, -1.35, z1), v(-26.0, -1.35, -1.6)], [226, 232, 240]));
            out.push((4, vec![v(FIRE_BOTTLES_X, -2.15, z2), v(FIRE_BOTTLES_X - 0.4, -1.4, z2), v(-26.0, -1.4, -1.2)], [165, 180, 252]));
        }
        FusMode::Decomp | FusMode::Cargo => {}
    }
    out
}

fn smooth(x: f32) -> f32 {
    let u = x.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Prędkość przyrządowa (kt) przy liczbie Macha `m` na wysokości `h` (ft) – atmosfera wzorcowa.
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

/// Mach pokazywany na PFD (Airbus pokazuje go od M 0,50).
fn mach_shown(v: f32, h: f32) -> Option<f32> {
    let m = mach_of_cas(v, h);
    (m >= 0.5).then_some(m)
}

/// Dekompresja w chwili `t`: wysokość lotu i kabiny (ft), ΔP (psi), mgła 0–1, maski 0–1, V/S kabiny,
/// a do ekranów kokpitu – prędkości, prędkość pionowa samolotu, położenie, nastawa wysokości na FCU i tryby.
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
    pub hdg: f32,
    pub alt_sel: f32,
    pub spd_sel: f32,
    pub spoilers: f32,
    pub fma: [&'static str; 5],
    /// Kurs wybrany na FCU i kurs drogi lotniczej (°), prędkość wybrana ręcznie.
    pub hdg_sel: f32,
    pub course: f32,
    pub spd_selected: bool,
    /// Napis „ok. 4 minuty później” w chwili przeskoku (0–1).
    pub cut: f32,
    /// Położenie względem drogi lotniczej (NM: w prawo, do przodu).
    pub pos: (f32, f32),
}

fn p_isa(h: f32) -> f32 {
    14.696 * (1.0 - 6.8756e-6 * h).max(0.0).powf(5.2559)
}

/// Wysokość przelotu (ft), wysokość kabiny w przelocie (ft) i wysokość lotniska docelowego (ft).
/// Airbus podaje dla A350 kabinę najwyżej ok. 6000 ft (na pułapie 43 100 ft); przy programie liniowym
/// względem wysokości lotu na FL410 wypada ok. 5700 ft – różnica ciśnień ok. 9,3 psi.
pub const CRZ: f32 = 41000.0;
pub const CAB_CRZ: f32 = 6000.0 * CRZ / 43100.0;
pub const FIELD: f32 = 300.0;
/// Wysokość, na którą zniża się po dekompresji (FL100 – da się oddychać bez masek).
pub const SAFE: f32 = 10000.0;
/// Największa prędkość przyrządowa i Mach A350 (VMO / MMO).
const VMO: f32 = 340.0;
const MMO: f32 = 0.89;
const AP: &str = "AP1\n1FD2\nA/THR";

/// Początek zniżania awaryjnego i chwila przeskoku w czasie (s od początku przebiegu).
pub const DES0: f32 = 19.0;
pub const CUT: f32 = 33.0;
/// Ile minut pomija przeskok (od ok. 39 700 ft do ok. 11 150 ft przy ok. 6800 ft/min).
pub const CUT_MIN: f32 = 4.2;

pub fn decomp(t: f32) -> Decomp {
    let (rup, tau) = (5.0f32, 0.8f32);
    let course = 270.0;
    // Zniżanie w prawdziwym tempie: najpierw jego początek (ok. 14 s), potem przeskok o ok. 4 minuty – do
    // chwili, gdy samolot dochodzi do 10 000 ft i wyrównuje lot (ALT*, potem ALT). Wskazania ruszają się
    // więc tak, jak w kokpicie, a nie przyspieszone.
    let vmax = 6800.0f32;
    let tr = 10.0; // narastanie prędkości pionowej (hamulce aerodynamiczne, nos w dół)
    let ramp_int = |x: f32| if x <= 1.0 { x * x * x - 0.5 * x * x * x * x } else { 0.5 + (x - 1.0) };
    let cruise_ias = cas_of_mach(0.85, CRZ);
    let fast = |h: f32| (VMO - 10.0).min(cas_of_mach(MMO - 0.02, h));
    let (lead, tc) = (700.0f32, 6.2f32); // wyrównanie: od 700 ft nad celem prędkość pionowa maleje wykładniczo
    let (alt, vs, ias, pitch, bank, hdg, fma, spoilers);
    if t < DES0 {
        alt = CRZ;
        vs = 0.0;
        ias = cruise_ias;
        pitch = 2.3;
        bank = 0.0;
        hdg = course;
        fma = ["MACH", "ALT CRZ", "NAV", "", AP];
        spoilers = 0.0;
    } else if t < CUT {
        let u = t - DES0;
        let x = u / tr;
        alt = CRZ - vmax / 60.0 * tr * ramp_int(x);
        vs = -vmax * smooth(x);
        ias = cruise_ias + (fast(alt) - cruise_ias) * smooth(u / 14.0);
        pitch = 2.3 - 7.8 * smooth(x);
        // skręt o 45° w lewo z drogi lotniczej: przechylenie 25°, ok. 1,1°/s
        bank = -25.0 * smooth((u - 1.0) / 3.0);
        hdg = course - 1.1 * (u - 2.5).max(0.0);
        fma = ["THR IDLE", "OP DES", "HDG", "", AP];
        spoilers = smooth((u - 1.0) / 1.5);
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
        pitch = 2.8 + vs / vmax * 8.0;
        bank = 0.0;
        hdg = course - 45.0;
        fma = if u < pre { ["THR IDLE", "OP DES", "HDG", "", AP] } else if alt - SAFE > 25.0 { ["SPEED", "ALT*", "HDG", "", AP] } else { ["SPEED", "ALT", "HDG", "", AP] };
        spoilers = 1.0 - smooth((u - pre - 1.0) / 3.0);
    }
    let u = t - rup;
    let cab = if u < 0.0 { CAB_CRZ } else { CAB_CRZ + (alt - CAB_CRZ) * (1.0 - (-u / tau).exp()) };
    let dp = (p_isa(cab) - p_isa(alt)).max(0.0);
    // mgła gęstnieje w ułamku sekundy, trzyma się ok. 3 s i rzednie przez kolejne 4 s
    let fog = if u < 0.0 { 0.0 } else { smooth(u / 0.3) * (1.0 - smooth((u - 3.0) / 4.0)) };
    let d_mask = rup + tau * (1.0 / (1.0 - (14000.0 - CAB_CRZ) / (CRZ - CAB_CRZ))).ln() + 0.3;
    let masks = if t < d_mask { 0.0 } else { ((t - d_mask) / 1.4).clamp(0.0, 1.0) };
    let cab_vs = if u < 0.0 { 0.0 } else if u < 4.0 * tau { (CRZ - CAB_CRZ) / tau * (-u / tau).exp() * 60.0 } else { vs };
    let alt_sel = if t < DES0 - 1.5 { CRZ } else { SAFE };
    let cut = if t >= CUT { 1.0 - smooth((t - CUT - 2.5) / 1.0) } else { 0.0 };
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
        hdg,
        alt_sel,
        spd_sel: if t < DES0 { cruise_ias } else { fast(alt) },
        spoilers,
        fma,
        hdg_sel: if t < DES0 { course } else { course - 45.0 },
        course,
        spd_selected: t >= DES0,
        cut,
        // po przeskoku samolot jest ok. 20 NM w lewo od drogi lotniczej (4 min kursem 45° w bok, ok. 7 NM/min)
        pos: if t < CUT { (0.0, 0.0) } else { (-20.0, 21.0) },
    }
}

/// Ciśnienie w kabinie w locie pokazowym: wysokość lotu i kabiny (ft), ΔP (psi), V/S kabiny (ft/min),
/// otwarcie zaworu wylotowego 0–1, a do ekranów kokpitu – prędkość, prędkość pionowa samolotu, nastawa
/// wysokości na FCU i tryby autopilota (wartości jak w prawdziwym locie, czas skrócony).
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
    pub alt_sel: f32,
    pub spd_sel: f32,
    pub ground: bool,
    pub fma: [&'static str; 5],
}

/// Wysokość kabiny przy wysokości lotu `h` (ft): od lotniska do ok. 5700 ft w przelocie.
fn cab_of(h: f32) -> f32 {
    FIELD + (CAB_CRZ - FIELD) * ((h - FIELD) / (CRZ - FIELD)).clamp(0.0, 1.0)
}

/// Różnica ciśnień kabina – zewnątrz (psi) na wysokości lotu `h` (ft), przy zwykłym programie kabiny.
pub fn cabin_dp(h: f32) -> f32 {
    (p_isa(cab_of(h)) - p_isa(h)).max(0.0)
}

/// Temperatura (°C) nastawiona pokrętłem na panelu AIR w położeniu `k` (−1 COLD – 1 HOT): 18–30 °C.
pub fn temp_of_knob(k: f32) -> f32 {
    24.0 + 6.0 * k.clamp(-1.0, 1.0)
}
fn knob_of_temp(c: f32) -> f32 {
    (c - 24.0) / 6.0
}

/// Temperatury w zakładce o ciśnieniu: nastawy pokręteł, temperatury w kokpicie i trzech strefach kabiny,
/// powietrze wdmuchiwane do każdej strefy (po dodaniu gorącego powietrza trim), otwarcie zaworów trim
/// i temperatura za mieszalnikiem. `since` – sekundy od przestawienia pokręteł (ujemne – jeszcze nie).
#[derive(Clone, Copy, Debug)]
pub struct Temps {
    pub knob_ckpt: f32,
    pub knob_cab: f32,
    pub sel: [f32; 4],
    pub actual: [f32; 4],
    pub duct: [f32; 4],
    pub trim: [f32; 4],
    pub mixer: f32,
    pub since: f32,
}

/// Temperatury w chwili `t`: na początku etapu „Nawiew i temperatura w strefach” pilot podnosi temperaturę
/// w kokpicie z 22 do 25 °C i obniża w kabinie z 23,5 do 21 °C. Strefy dochodzą do nastaw w kilka sekund
/// (naprawdę w kilka minut). Kolejność: kokpit, przód, środek, tył kabiny.
pub fn temps(t: f32) -> Temps {
    let s3: f32 = stages(FusMode::Press).iter().take(3).map(|s| s.dur).sum();
    let set = s3 + 0.4;
    let since = if t < 0.0 { -1.0 } else { t - set };
    let (ck0, ck1, cb0, cb1) = (22.0f32, 25.0f32, 23.5f32, 21.0f32);
    let changed = since >= 0.0;
    let (sck, scb) = if changed { (ck1, cb1) } else { (ck0, cb0) };
    // strefy kabiny różnią się trochę od siebie (słońce, liczba osób) – automat wyrównuje je do nastawy
    let off = [0.0f32, -0.3, 0.4, 0.1];
    let sel = [sck, scb + off[1] * 0.3, scb, scb + off[3] * 0.3];
    let k = if changed { 1.0 - (-since / 2.5).exp() } else { 0.0 };
    let from = [ck0, cb0 + off[1], cb0 + off[2], cb0 + off[3]];
    let to = [ck1, sel[1], sel[2], sel[3]];
    let actual: [f32; 4] = std::array::from_fn(|i| if changed { from[i] + (to[i] - from[i]) * k } else { from[i] });
    // za mieszalnikiem: tyle, ile potrzebuje najchłodniejsza strefa (pakiety chłodzą mocniej, gdy kabina ma się ochłodzić)
    let need: [f32; 4] = std::array::from_fn(|i| sel[i] - 6.0 + 4.0 * (sel[i] - actual[i]));
    let mixer = need.iter().cloned().fold(f32::MAX, f32::min).clamp(6.0, 16.0);
    let duct: [f32; 4] = std::array::from_fn(|i| need[i].clamp(mixer, 45.0));
    let trim: [f32; 4] = std::array::from_fn(|i| ((duct[i] - mixer) / 25.0).clamp(0.0, 1.0));
    Temps { knob_ckpt: knob_of_temp(sck), knob_cab: knob_of_temp(scb), sel, actual, duct, trim, mixer, since }
}

/// Długość lotu pokazowego zakładki o ciśnieniu (s) – tyle, ile trwają jej etapy.
pub fn press_total() -> f32 {
    stages(FusMode::Press).iter().map(|s| s.dur).sum()
}

/// Lot pokazowy: wznoszenie przez pierwsze 3/8, przelot, zniżanie przez ostatnie 3/8 (`t` < 0 – przelot).
pub fn press(t: f32) -> Press {
    let total = press_total();
    let (c0, c1, td) = (total * 0.375, total * 0.625, total * 0.94);
    let t = if t < 0.0 { total * 0.5 } else { t.min(total) };
    let alt = if t < c0 {
        FIELD + (CRZ - FIELD) * smooth(t / c0)
    } else if t < c1 {
        CRZ
    } else {
        // przyziemienie chwilę przed końcem – na ziemi zawór otwiera się na oścież
        FIELD + (CRZ - FIELD) * (1.0 - smooth((t - c1) / (td - c1)))
    };
    let k = (alt - FIELD) / (CRZ - FIELD);
    let cab = cab_of(alt);
    let ratio = (CAB_CRZ - FIELD) / (CRZ - FIELD);
    let ground = t >= td;
    let agl = alt - FIELD;
    // prędkości i prędkość pionowa jak w prawdziwym locie: wznoszenie 250 kt do FL100, potem 300 kt
    // i M 0,85; przelot M 0,85; zniżanie odwrotnie, podejście 140 kt
    let cruise = cas_of_mach(0.85, CRZ);
    let sched = |h: f32| if h < 10000.0 { 250.0 } else { 300f32.min(cas_of_mach(0.85, h)) };
    let (ias, vs, pitch, fma, alt_sel) = if t < c0 {
        let ias = if agl < 1500.0 { 160.0 + 90.0 * (agl / 1500.0) } else { sched(alt) };
        let vs = (3300.0 - 2200.0 * k) * ((CRZ - alt) / 1500.0).clamp(0.0, 1.0);
        (ias, vs, 15.0 - 11.0 * k.sqrt(), ["THR CLB", "CLB", "NAV", "", AP], CRZ)
    } else if t < c1 {
        (cruise, 0.0, 2.3, ["MACH", "ALT CRZ", "NAV", "", AP], CRZ)
    } else if !ground {
        if agl > 3000.0 {
            let vs = if alt > 10000.0 { -2300.0 } else { -1500.0 };
            (sched(alt), vs * ((CRZ - alt) / 1500.0).clamp(0.3, 1.0), -1.5, ["THR IDLE", "DES", "NAV", "", AP], 3000.0 + FIELD)
        } else {
            (140.0 + 110.0 * ((agl - 1000.0) / 2000.0).clamp(0.0, 1.0), -720.0 * (agl / 60.0).clamp(0.2, 1.0), 2.5, ["SPEED", "G/S", "LOC", "", AP], 5000.0)
        }
    } else {
        ((140.0 * (1.0 - (t - td) / 2.5)).max(0.0), 0.0, 0.0, ["", "", "", "", "1FD2"], 5000.0)
    };
    // kabina wznosi się i zniża w tym samym rytmie co samolot, tylko wolniej (ok. 1/7 jego prędkości)
    let cab_vs = if ground { 0.0 } else { (vs * ratio / 10.0).round() * 10.0 };
    // na ziemi zawór otwarty na oścież, w locie przymknięty (najbardziej w przelocie) – sterownik ciągle nim
    // lekko porusza; po przyziemieniu otwiera się do końca
    let air = 0.16 + 0.05 * (t * 0.9).sin() + 0.45 * (1.0 - k).powi(2);
    let gnd = (1.0 - smooth(t / 1.2)).max(smooth((t - td) / 1.5));
    let valve = air + (1.0 - air) * gnd;
    Press { alt, cab, dp: cabin_dp(alt), cab_vs, valve, ias, mach: mach_shown(ias, alt), vs, pitch, alt_sel, spd_sel: ias, ground, fma }
}

/// Stężenie gazu gaśniczego w ładowni (%) w chwili `t` zakładki o pożarze: wyrzut z pierwszej butli
/// na początku etapu 4, potem gaz ucieka, a druga butla trzyma stężenie powyżej 3%.
pub fn agent(t: f32) -> f32 {
    let s = stages(FusMode::Fire);
    let dis: f32 = s.iter().take(3).map(|s| s.dur).sum::<f32>() + 0.3;
    let meter: f32 = s.iter().take(4).map(|s| s.dur).sum();
    if t < dis {
        return 0.0;
    }
    let u = t - dis;
    if u < 1.2 {
        return 5.8 * smooth(u / 1.2);
    }
    let fall = 5.8 - (u - 1.2) * 0.32;
    if t < meter {
        fall.max(2.6)
    } else {
        // dozowanie: stężenie łagodnie wraca nad 3,5% i tak zostaje
        let m = smooth((t - meter) / 3.0);
        fall.max(2.6) * (1.0 - m) + (3.6 + 0.15 * ((t - meter) * 0.8).sin()) * m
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

/// Załadunek: chwila `t` zakładki (−1 – przed startem) → czas załadunku w scenie obsługi naziemnej
/// (`cy::cargo_door`, `cy::can_pose`). Otwarcie drzwi i pierwszy kontener w prawdziwym tempie, właściwy
/// załadunek obu ładowni naraz przyspieszony, na końcu zamknięcie drzwi i odjazd ciągników.
pub fn cargo_t(t: f32) -> f32 {
    if t < 0.0 {
        return 0.0;
    }
    let d: Vec<f32> = stages(FusMode::Cargo).iter().map(|s| s.dur).collect();
    let (s1, s2) = (d[0], d[0] + d[1]);
    let s4 = s2 + d[2] + d[3];
    let (c1, c2, c4) = (crate::cy::CARGO_T0, crate::cy::CARGO_T0 + d[1], crate::cy::cargo_end());
    if t < s1 {
        c1 * t / s1
    } else if t < s2 {
        c1 + (t - s1)
    } else if t < s4 {
        c2 + (c4 - c2) * (t - s2) / (s4 - s2)
    } else {
        c4 + (t - s4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decompression_drops_masks() {
        let d = decomp(10.0);
        assert!(d.masks > 0.9 && d.cab > 14000.0);
        assert!(decomp(2.0).masks == 0.0);
    }
}
