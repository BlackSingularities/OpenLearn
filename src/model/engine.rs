//! Turbowentylator dużego samolotu pasażerskiego budowany z parametrów: obrysy z tablic przekroju
//! (jednostki „tablicowe”: x wzdłuż osi, r – promień, 100 j. ≈ 0,9 m przy wentylatorze 3 m), wieńce
//! łopatek, komora spalania, wały, łożyska, osprzęt, pylon i wycinek skrzydła. Wersja wojskowa
//! (smukły silnik z dopalaczem) ma osobną budowę.
//!
//! Układ sceny silnika: oś silnika wzdłuż x (wlot z przodu, x < 0), y – w górę, z – w stronę kamery
//! (ćwiartka y > 0, z > 0 jest wycinana w przekroju).

use glam::{Mat4, Vec3};

mod interior;
mod accessories;
mod reverser;
pub(crate) mod flow;
pub(crate) use interior::supports;

use crate::geom::{lerp_table, lin, smooth, Mat, MeshBuilder, Piece, F_FLAME, F_SKIN, F_SOLID};

/* ------------------------------------------------------------------ części */

/// Zespół silnika (numer części w siatce – podświetlanie, klikanie, podpisy).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EPart {
    Inlet = 1,
    Fan,
    Bypass,
    Lpc,
    Hpc,
    Comb,
    Hpt,
    Lpt,
    Nozzle,
    Shafts,
    Acc,
    Pylon,
    Wing,
    Ab,
}

impl EPart {
    pub const ALL: [EPart; 14] = [EPart::Inlet, EPart::Fan, EPart::Bypass, EPart::Lpc, EPart::Hpc, EPart::Comb, EPart::Hpt, EPart::Lpt, EPart::Nozzle, EPart::Shafts, EPart::Acc, EPart::Pylon, EPart::Wing, EPart::Ab];
    pub fn from_id(id: u32) -> Option<EPart> {
        Self::ALL.into_iter().find(|p| *p as u32 == id)
    }
    pub fn id(self) -> u32 {
        self as u32
    }
    pub fn name(self) -> &'static str {
        match self {
            EPart::Inlet => "wlot",
            EPart::Fan => "wentylator",
            EPart::Bypass => "kanał obejściowy i gondola",
            EPart::Lpc => "sprężarka pośrednia (IP)",
            EPart::Hpc => "sprężarka WP",
            EPart::Comb => "komora spalania",
            EPart::Hpt => "turbina WP",
            EPart::Lpt => "turbina NP",
            EPart::Nozzle => "dysza",
            EPart::Shafts => "wały N1, N2 i N3",
            EPart::Acc => "osprzęt i skrzynka napędów",
            EPart::Pylon => "pylon",
            EPart::Wing => "skrzydło (wycinek)",
            EPart::Ab => "dopalacz",
        }
    }
    pub fn desc(self) -> &'static str {
        match self {
            EPart::Inlet => "Przednia część osłony silnika. Gładko prowadzi powietrze do wentylatora i spowalnia je. W locie powietrze samo „wbija się” we wlot z dużą prędkością, więc ściska się już tutaj, zanim dotrze do wentylatora. Grube, zaokrąglone brzegi pozwalają mu wpływać gładko nawet przy bocznym wietrze, a w chmurach podgrzewa je gorące powietrze z silnika, żeby nie osadzał się lód.",
            EPart::Fan => "Wielkie łopaty z przodu silnika zasysają całe powietrze. Ok. 90% omija środek silnika i daje większość ciągu – reszta wpada do środka, do sprężarek. Trent XWB ma 22 puste w środku łopaty z tytanu, a ich końce pędzą niemal z prędkością dźwięku. Nieruchome kierownice tuż za wentylatorem prostują zakręcony strumień.",
            EPart::Bypass => "Kanał wokół środka silnika. Płynie nim chłodne powietrze z wentylatora, które nie bierze udziału w spalaniu, a na końcu wylatuje z dużą prędkością do tyłu i pcha samolot. Gondola od środka ma panele w kształcie plastra miodu, które pochłaniają hałas; jej tylna część przesuwa się, gdy działa odwracacz ciągu.",
            EPart::Lpc => "Sprężarka pośredniego ciśnienia (IP): w Trencie XWB osiem stopni tuż za wentylatorem, na osobnym wale, napędzana przez dwustopniową turbinę pośrednią. Wstępnie ściska powietrze, zanim trafi ono do sprężarki wysokiego ciśnienia. Za nią są zawory upustowe, które przy małych obrotach wypuszczają nadmiar powietrza do kanału obejściowego.",
            EPart::Hpc => "Sprężarka wysokiego ciśnienia: w Trencie XWB sześć stopni, które kręcą się najszybciej w całym silniku. Razem z wentylatorem i sprężarką pośrednią ściska powietrze ok. 50 razy mocniej niż na wlocie – przy tym rozgrzewa się ono do ok. 600 °C. Pierwsze rzędy kierownic są przestawne (VSV), a z pierścieniowych kolektorów silnik oddaje sprężone powietrze samolotowi.",
            EPart::Comb => "Tu paliwo spala się w ściśniętym powietrzu. Temperatura skacze do 1500–1700 °C – więcej, niż wytrzymałby metal łopatek turbiny bez chłodzenia. Pierścieniowa płomieniówka ma tysiące otworów: część powietrza wpada przez nie, studzi spaliny i tworzy chłodną warstwę przy ściankach. Dookoła siedzi kilkanaście wtryskiwaczy i dwie świece zapłonowe.",
            EPart::Hpt => "Turbina wysokiego ciśnienia (w Trencie XWB jednostopniowa): pierwsza za komorą spalania, w najgorętszym miejscu silnika. Gorące gazy kręcą nią, a ona napędza sprężarkę WP. Jej łopatki są chłodzone powietrzem od środka i pokryte ceramiczną warstwą, która chroni je przed żarem.",
            EPart::Lpt => "Turbina pośrednia (dwa stopnie, napędza sprężarkę IP) i turbina niskiego ciśnienia (w Trencie XWB sześć stopni). Odbiera gazom resztę energii i przez wał biegnący środkiem silnika napędza wentylator z przodu. Za nią tylna rama trzyma tylne łożysko i tylne mocowanie silnika.",
            EPart::Nozzle => "Wylot gorących spalin. Zwęża się, więc gazy przyspieszają i wylatują szybko do tyłu. Stożek w środku razem z osłoną tworzy zwężający się wylot i wygładza strumień.",
            EPart::Shafts => "Trent XWB ma trzy wały, jeden w drugim. Najcieńszy (N1) łączy sześciostopniową turbinę NP z wentylatorem, środkowy (N2) – turbinę pośrednią ze sprężarką pośrednią, a najkrótszy i najgrubszy (N3) – turbinę WP ze sprężarką WP. Kręcą się niezależnie, z różną prędkością, w łożyskach kulkowych i wałeczkowych smarowanych olejem.",
            EPart::Acc => "Urządzenia napędzane przez silnik przez wałek i skrzynkę kół zębatych: rozrusznik, generator prądu, pompy paliwa, oleju i hydrauliki oraz regulator paliwa. Obok – zbiornik i filtr oleju, filtr paliwa i wymiennik ciepła. Na obudowie wentylatora siedzi komputer silnika (FADEC).",
            EPart::Pylon => "Pylon silnika przenosi jego ciąg i ciężar na skrzydło, a w środku prowadzi przewody paliwa, powietrza upustowego, hydrauliki i elektryki. Silnik wisi na dwóch mocowaniach – przednim na ramie wentylatora i tylnym na tylnej ramie turbiny. Mocowania są zaprojektowane tak, by w razie awarii silnik odpadł, nie rozrywając skrzydła.",
            EPart::Wing => "Kawałek skrzydła nad silnikiem. Jego „kręgosłup” to szczelna skrzynia z dwóch głównych belek, poprzecznych żeber i poszycia – a zarazem zbiornik paliwa. Silnik wisi na pylonie przykręconym do tych belek.",
            EPart::Ab => "Przedłużona rura wylotowa, w której do spalin wtryskuje się dodatkowe paliwo i spala je drugi raz. Stabilizatory płomienia utrzymują w niej ogień, a dysza o zmiennym przekroju dopasowuje się do gorętszych gazów. Daje dużo więcej ciągu, ale zużywa bardzo dużo paliwa – mają go samoloty wojskowe.",
        }
    }
    /// Kolor zespołu na podpisach.
    pub fn color(self) -> [u8; 3] {
        match self {
            EPart::Inlet => [125, 211, 252],
            EPart::Fan => [56, 189, 248],
            EPart::Bypass => [96, 165, 250],
            EPart::Lpc => [163, 230, 53],
            EPart::Hpc => [250, 204, 21],
            EPart::Comb => [251, 146, 60],
            EPart::Hpt => [248, 113, 113],
            EPart::Lpt => [192, 132, 252],
            EPart::Nozzle => [244, 114, 182],
            EPart::Shafts => [125, 211, 252],
            EPart::Acc => [203, 213, 225],
            EPart::Pylon => [226, 232, 240],
            EPart::Wing => [226, 232, 240],
            EPart::Ab => [251, 146, 60],
        }
    }
}


/// Elementy osprzętu (drugi poziom szczegółów) – osobne numery części do klikania i podpisów.
pub struct SubPart {
    pub id: u32,
    pub name: &'static str,
    pub desc: &'static str,
}

pub const SUBS: &[SubPart] = &[
    SubPart { id: 40, name: "skrzynka napędów (AGB)", desc: "Łukowa obudowa z rzędem kół zębatych. Każde koło kręci się z inną prędkością, dopasowaną do urządzenia, które napędza: generatora, pomp czy rozrusznika." },
    SubPart { id: 41, name: "rozrusznik pneumatyczny (ATS)", desc: "Mała turbinka kręcona sprężonym powietrzem z APU, z drugiego silnika albo z wózka na lotnisku. Przy rozruchu obraca skrzynkę napędów, a przez nią środek silnika. Gdy silnik ruszy, sprzęgło odłącza rozrusznik." },
    SubPart { id: 42, name: "generatory (VFG)", desc: "Każdy silnik A350 napędza dwa generatory prądu przemiennego. Częstotliwość prądu zmienia się wraz z prędkością obrotową napędu." },
    SubPart { id: 43, name: "pompy hydrauliczne (EDP)", desc: "Pompa napędzana przez silnik. Wytwarza wysokie ciśnienie w płynie hydraulicznym (ok. 350 barów), który porusza sterami, klapami, podwoziem i hamulcami." },
    SubPart { id: 44, name: "prądnica sterownika (PMA)", desc: "Mała prądnica z magnesami. Gdy silnik pracuje, zasila jego komputer – niezależnie od instalacji elektrycznej samolotu, żeby silnik działał nawet przy awarii prądu." },
    SubPart { id: 45, name: "pompa olejowa", desc: "Pompa oleju. Jedna część tłoczy olej do łożysk i kół zębatych, a kilka innych odsysa go z powrotem do zbiornika. W korku spustowym jest magnes, który łapie metalowe opiłki – ich obecność zdradza zużywające się łożysko na długo przed awarią." },
    SubPart { id: 46, name: "zbiornik oleju", desc: "Zbiornik na ok. 20–30 litrów oleju. Przez okienko mechanik od razu widzi jego poziom – sprawdza go zaraz po wyłączeniu silnika, zanim olej spłynie z łożysk. Silnik zużywa zwykle tylko ok. 0,1–0,3 litra oleju na godzinę." },
    SubPart { id: 47, name: "filtr oleju", desc: "Wyłapuje zanieczyszczenia, zanim olej trafi do łożysk. Gdy filtr się zapycha, wyskakuje czerwony wskaźnik, a piloci dostają ostrzeżenie na ekranie. Wtedy zawór przepuszcza olej obok filtra – lepszy brudny olej niż żaden." },
    SubPart { id: 48, name: "wymiennik ciepła paliwo–olej (FCOC)", desc: "Gorący olej z łożysk oddaje ciepło zimnemu paliwu, które i tak płynie do spalania. Olej się chłodzi, a paliwo ogrzewa – dzięki temu kryształki lodu w paliwie nie zatkają filtra, a ciepło się nie marnuje." },
    SubPart { id: 49, name: "filtr paliwa", desc: "Filtr paliwa. Tak jak filtr oleju ma wskaźnik zapchania (piloci dostają ostrzeżenie na ekranie) i zawór, który w razie potrzeby przepuszcza paliwo obok filtra." },
    SubPart { id: 50, name: "pompa paliwa i regulator (HMU)", desc: "Pompa podnosi ciśnienie paliwa, a regulator odmierza je dokładnie tak, jak każe komputer silnika. Ten sam zespół porusza też ruchomymi łopatkami i zaworami sprężarki." },
    SubPart { id: 51, name: "sterownik silnika (EEC / FADEC)", desc: "Komputer silnika – to on naprawdę steruje silnikiem. Pilot przesuwa dźwignię ciągu, a komputer odczytuje obroty, temperatury i ciśnienia i dawkuje tyle paliwa, ile trzeba. Steruje też rozruchem, zapłonem i odwracaczem ciągu. Ma dwa niezależne „mózgi”, które się nawzajem sprawdzają." },
    SubPart { id: 52, name: "wiązki elektryczne", desc: "Wiązki przewodów łączą komputer silnika z czujnikami i urządzeniami. Każdy z dwóch „mózgów” komputera ma własne, osobno poprowadzone przewody, więc jedno uszkodzenie nie odetnie obu." },
    SubPart { id: 53, name: "wał promieniowy", desc: "Koło zębate na wale WP kręci wałek, który biegnie na zewnątrz, w poprzek kanału powietrza, do skrzynki napędów. Przy rozruchu działa to w drugą stronę – rozrusznik kręci przez wałek środkiem silnika." },
    SubPart { id: 54, name: "przewód powietrza rozruchowego", desc: "Rura doprowadzająca sprężone powietrze z pylonu do rozrusznika. W locie tą samą instalacją płynie w drugą stronę powietrze z silnika do samolotu – np. do klimatyzacji." },
    SubPart { id: 55, name: "zawór rozrusznika (SAV)", desc: "Zawór, który otwiera dopływ powietrza do rozrusznika na początku rozruchu i zamyka go, gdy silnik rozpędzi się do ok. połowy obrotów." },
    SubPart { id: 56, name: "wzbudnica zapłonu", desc: "Zamienia prąd z samolotu na impulsy o napięciu kilkunastu tysięcy woltów dla dwóch świec zapłonowych – jak cewka zapłonowa w samochodzie." },
    SubPart { id: 57, name: "mocowanie przednie", desc: "Przednie zawieszenie silnika: masywne ucho na obudowie pośredniej (tuż za wentylatorem), przykręcone sworzniami do pylonu. Trzyma ciężar przodu silnika i przenosi siły z boku i z góry na dół." },
    SubPart { id: 58, name: "mocowanie tylne i cięgna ciągu", desc: "Tylne zawieszenie na tylnej ramie turbiny i dwa długie pręty – cięgna ciągu. To przez nie siła pchająca silnika trafia do pylonu i skrzydła. Wszystkie mocowania są zdublowane: gdy jedno pęknie, drugie dalej trzyma silnik." },
    SubPart { id: 59, name: "kierownice przestawne (VSV)", desc: "Pierwsze rzędy nieruchomych łopatek sprężarki można obracać. Robią to pierścienie wokół obudowy, połączone dźwigienkami z każdą łopatką, a pierścienie przesuwa siłownik sterowany przez komputer silnika. Przy małych obrotach łopatki się przymykają, żeby powietrze nie „zerwało się” z łopatek." },
    SubPart { id: 60, name: "zawory upustowe i przewód upustu", desc: "Zawory na kolektorach sprężarki. Przy rozruchu i małych obrotach wypuszczają nadmiar powietrza, żeby sprężarka pracowała spokojnie. Gruby przewód upustu zabiera sprężone, gorące powietrze do samolotu – do klimatyzacji, odladzania i rozruchu drugiego silnika." },
    SubPart { id: 61, name: "wylot chłodnicy upustu (prekooler)", desc: "W pylonie siedzi chłodnica: powietrze z upustu ma nawet 400–500 °C, więc studzi się je chłodnym powietrzem z wentylatora, zanim popłynie do skrzydła. Ogrzane powietrze chłodzące wylatuje kratką z boku pylonu." },
    SubPart { id: 62, name: "kolektor paliwa", desc: "Pierścieniowa rura wokół komory spalania. Rozdziela paliwo z regulatora do wszystkich 20 wtryskiwaczy krótkimi przewodami – tak, by każdy dostał tyle samo i płomień palił się równo dookoła." },
    SubPart { id: 63, name: "czujniki temperatury spalin (TGT)", desc: "Wieniec sond (termopar) wsuniętych w strumień spalin za turbiną WP. Mierzą temperaturę gazów – najważniejszą liczbę przy rozruchu. Za wysoka temperatura oznacza, że silnik się przegrzewa, więc komputer i piloci pilnują jej cały czas." },
    SubPart { id: 64, name: "czujniki obrotów i drgań", desc: "Czujnik obrotów wentylatora liczy przelatujące obok niego zęby koła na wale, a czujnik drgań na obudowie wyczuwa nawet małe niewyważenie. Komputer pokazuje drgania pilotom – ich wzrost bywa pierwszym znakiem uszkodzenia, np. łopaty trafionej przez ptaka." },
    SubPart { id: 65, name: "odladzanie wlotu", desc: "Rura z rzędem otworków (tzw. piccolo) biegnie dookoła wewnątrz przedniej krawędzi wlotu. W chmurach płynie nią gorące powietrze z silnika i grzeje krawędź od środka, żeby lód nie narastał. Zużyte powietrze uchodzi kratką na dole osłony." },
    SubPart { id: 66, name: "siłowniki odwracacza", desc: "Siłowniki elektryczne między nieruchomą częścią gondoli a ruchomą osłoną. Po wylądowaniu przesuwają osłonę do tyłu i odsłaniają kratki odwracacza. Mają blokady, żeby odwracacz nigdy nie otworzył się sam w locie." },
    SubPart { id: 67, name: "drzwi blokujące kanał", desc: "Płyty na wewnętrznej ściance ruchomej osłony. Gdy osłona jedzie do tyłu, drzwi składają się w kanał obejściowy i zamykają go. Zimne powietrze z wentylatora nie może lecieć do tyłu, więc ucieka przez kratki skośnie do przodu – i hamuje samolot." },
    SubPart { id: 68, name: "zatrzaski i zawiasy pokryw", desc: "Pokrywy wentylatora otwierają się na boki jak skrzydła. Zawiasy są u góry przy pylonie, a zatrzaski z rączkami na dole. Mechanik otwiera je, żeby dostać się do skrzynki napędów i urządzeń." },
    SubPart { id: 69, name: "wykrywanie pożaru", desc: "Rurki czujników ognia biegną wokół obudowy wentylatora i wzdłuż przedziału rdzenia. Gdy w środku zrobi się bardzo gorąco, gaz w rurce się rozpręża i zamyka styk – w kabinie zapala się alarm FIRE, a pilot może odciąć paliwo i wpuścić gaśnicę." },
    SubPart { id: 70, name: "maszt odpływowy", desc: "Mała płetwa pod gondolą. Odprowadza na zewnątrz krople paliwa, oleju i płynu hydraulicznego, które przeciekają przez uszczelki urządzeń – z dala od gorących części. Ślad na maszcie podpowiada mechanikowi, które urządzenie cieknie." },
    SubPart { id: 72, name: "płetwa gondoli", desc: "Cienka płyta na gondoli po stronie kadłuba. Przy dużym kącie natarcia (start, lądowanie) zrywa się z niej wir, który przepływa nad skrzydłem tuż za silnikiem i pomaga powietrzu przylegać do skrzydła – bez niego za gondolą przepływ odrywałby się wcześniej." },
    SubPart { id: 73, name: "drzwiczki serwisowe zbiornika oleju", desc: "Mała klapka w pokrywie wentylatora tuż przy zbiorniku oleju. Mechanik nie musi otwierać całych pokryw – przez nią sprawdza poziom w okienku zbiornika i dolewa olej." },
    SubPart { id: 75, name: "otwory endoskopowe", desc: "Zakorkowane króćce na obudowie sprężarek i turbin. Mechanik wykręca korek i wsuwa przez otwór giętką kamerę (endoskop), żeby obejrzeć łopatki od środka – bez rozbierania silnika." },
    SubPart { id: 76, name: "przewody hydrauliczne", desc: "Dwie rury od pompy hydraulicznej do pylonu: cieńszą płynie do samolotu płyn pod wysokim ciśnieniem, grubszą wraca on do pompy. Na zewnątrz silnika przewody mają zawory odcinające – przy pożarze silnika pilot zamyka je jednym przełącznikiem." },
    SubPart { id: 77, name: "przewód paliwa z pylonu", desc: "Paliwo ze zbiorników w skrzydle spływa przez pylon tym przewodem do pompy i regulatora na skrzynce napędów. W skrzydle, przed pylonem, jest zawór odcinający – zamykany przy pożarze silnika." },
    SubPart { id: 78, name: "przewody odpływowe", desc: "Cienkie rurki od uszczelek wałków urządzeń (generatora, pomp, rozrusznika) do masztu odpływowego. Zbierają krople, które przeciekają przez uszczelki, i wyrzucają je za silnik." },
    SubPart { id: 79, name: "separator oleju", desc: "Wirujący separator oddziela krople oleju od powietrza odprowadzanego z układu smarowania. Odzyskany olej wraca do obiegu." },
    SubPart { id: 71, name: "osłona cieplna pylonu", desc: "Tylna część pylonu wisi tuż nad strumieniem gorących spalin. Od spodu ma blachę z tytanu i stali żaroodpornej, która chroni pylon i skrzydło przed żarem." },
];

/// Węzeł, z którym porusza się podpis części (rozkład silnika).
pub fn label_node(id: u32) -> u32 {
    match EPart::from_id(id) {
        Some(EPart::Inlet) => en::INLET,
        Some(EPart::Fan) => en::FAN_ST,
        Some(EPart::Lpc) => en::LPC_ST,
        Some(EPart::Hpc) => en::HPC_ST,
        Some(EPart::Comb) => en::COMB,
        Some(EPart::Hpt) => en::HPT_ST,
        Some(EPart::Lpt) => en::LPT_ST,
        Some(EPart::Nozzle) => en::NOZZLE,
        Some(EPart::Shafts) => en::STATIC,
        Some(EPart::Ab) => en::AB,
        _ => en::NACELLE,
    }
}

/// Nazwa, opis i kolor części albo elementu osprzętu o danym numerze.
pub fn info(id: u32) -> Option<(&'static str, &'static str, [u8; 3])> {
    if let Some(p) = EPart::from_id(id) {
        return Some((p.name(), p.desc(), p.color()));
    }
    SUBS.iter().find(|s| s.id == id).map(|s| (s.name, s.desc, [203, 213, 225]))
}

/// Węzły sceny silnika (macierze w shaderze).
pub mod en {
    pub const STATIC: u32 = 0;
    pub const INLET: u32 = 1;
    pub const NACELLE: u32 = 2;
    pub const SLEEVE: u32 = 3;
    pub const FAN: u32 = 4;
    pub const FAN_ST: u32 = 5;
    pub const LPC: u32 = 6;
    pub const LPC_ST: u32 = 7;
    pub const HPC: u32 = 8;
    pub const HPC_ST: u32 = 9;
    pub const COMB: u32 = 10;
    pub const HPT: u32 = 11;
    pub const HPT_ST: u32 = 12;
    pub const LPT: u32 = 13;
    pub const LPT_ST: u32 = 14;
    pub const NOZZLE: u32 = 15;
    pub const CASING: u32 = 16;
    pub const SHAFT_LP: u32 = 17;
    pub const SHAFT_HP: u32 = 18;
    pub const IPT: u32 = 19;
    pub const AB: u32 = 20;
    /// Drzwi rewersu drzwiowego (4) i czasze rewersu czaszowego (2).
    pub const DOOR: [u32; 4] = [21, 22, 23, 24];
    pub const BUCKET: [u32; 2] = [25, 26];
    /// Płatki dyszy dopalacza (skalowane promieniowo).
    pub const AB_NOZ: u32 = 27;
    /// Drzwi blokujące kanał obejściowy (rewers kaskadowy) – osiem, każde z własną osią zawiasu.
    pub const BLOCKER: [u32; 8] = [28, 29, 30, 31, 32, 33, 34, 35];
    pub const SHAFT_IP: u32 = 36;
    pub const CAGE_LP: u32 = 37;
    pub const CAGE_IP: u32 = 38;
    pub const CAGE_HP: u32 = 39;
    pub const IPT_ST: u32 = 40;
    pub const COUNT: usize = 41;
}

/// Układ silnika.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Layout {
    /// Turboodrzutowy jednowałowy (bez wentylatora).
    Jet1,
    /// Turbowentylator dwuwałowy.
    Tf2,
    /// Turbowentylator trójwałowy (np. Trent XWB).
    Tf3,
    /// Turbowentylator z przekładnią (GTF).
    Gtf,
    /// Silnik wojskowy z dopalaczem.
    Military,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reverser {
    Cascade,
    Door,
    Bucket,
}

/// Parametry budowy (zmiana któregoś = przebudowa siatki).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineCfg {
    pub layout: Layout,
    /// Średnica wentylatora (m).
    pub fan_d: f32,
    /// Stosunek obejścia (gdy `Some`, kształt gondoli wynika z niego).
    pub bpr: Option<f32>,
    pub hpc_stages: u32,
    pub reverser: Reverser,
    pub wing: bool,
    /// Sam pylon bez wycinka skrzydła (silnik zawieszony na skrzydle samolotu) – sięga głębiej, w skrzydło.
    pub pylon: bool,
    /// Rozkład drugiego stopnia: numer zespołu rozsuwanego na pojedyncze wieńce i elementy (0 – żaden)
    /// i stopień rozsunięcia 0–1 (skokowo – każda zmiana to przebudowa siatki).
    pub spread_part: u32,
    pub spread: f32,
    /// Kolory wirników według wału.
    pub spool_colors: bool,
}

impl Default for EngineCfg {
    fn default() -> Self {
        Self { layout: Layout::Tf3, fan_d: 3.0, bpr: None, hpc_stages: 6, reverser: Reverser::Cascade, wing: true, pylon: false, spread_part: 0, spread: 0.0, spool_colors: false }
    }
}

impl EngineCfg {
    /// Promień końców łopat wentylatora (j. tablicowe).
    pub fn fan_r(&self) -> f32 {
        match (self.layout, self.bpr) {
            (Layout::Jet1, _) => 0.0,
            (Layout::Military, _) => 82.0,
            (_, Some(b)) => (80.0f32.powi(2) + b.max(0.0) * 4484.0 * 0.523).sqrt(),
            _ => 166.0,
        }
    }
    /// Skala j. tablicowych → metry (przy domyślnej średnicy 3 m: 0,9 m na 100 j.).
    pub fn k(&self) -> f32 {
        0.009 * if self.bpr.is_none() && matches!(self.layout, Layout::Tf2 | Layout::Tf3 | Layout::Gtf) { 1.0 } else { 1.0 }
    }
    /// Mnożnik promienia wentylatora i gondoli (suwak średnicy).
    fn fs(&self) -> f32 {
        if self.bpr.is_some() || matches!(self.layout, Layout::Military | Layout::Jet1) { 1.0 } else { self.fan_d / 3.0 }
    }
    pub fn mixed(&self) -> bool {
        matches!(self.layout, Layout::Military) || self.bpr.is_some_and(|b| b < 3.0 && b >= 0.4)
    }
    pub fn geared(&self) -> bool {
        matches!(self.layout, Layout::Gtf) || self.bpr.is_some_and(|b| b > 12.0)
    }
    pub fn has_fan(&self) -> bool {
        !matches!(self.layout, Layout::Jet1) && !self.bpr.is_some_and(|b| b < 0.4)
    }
}

/* ------------------------------------------------------------------ tablice przekroju */

type Tab = &'static [(f32, f32)];
const NAC_OUT: Tab = &[(64.0, 176.0), (78.0, 183.0), (100.0, 189.0), (150.0, 193.0), (220.0, 194.0), (300.0, 190.0), (380.0, 181.0), (450.0, 168.0), (520.0, 152.0), (570.0, 140.0), (600.0, 131.0)];
const NAC_IN: Tab = &[(64.0, 150.0), (82.0, 151.0), (110.0, 157.0), (140.0, 166.0), (175.0, 168.0), (230.0, 161.0), (320.0, 153.0), (420.0, 143.0), (520.0, 135.0), (600.0, 129.0)];
const COWL: Tab = &[(196.0, 80.0), (210.0, 88.0), (270.0, 102.0), (430.0, 103.0), (545.0, 99.0), (600.0, 95.0), (650.0, 90.0), (700.0, 82.0), (740.0, 72.0), (765.0, 64.0)];
pub const CORE_OUT: Tab = &[(196.0, 78.0), (265.0, 76.0), (285.0, 73.0), (440.0, 50.0), (450.0, 66.0), (540.0, 66.0), (550.0, 56.0), (590.0, 58.0), (690.0, 74.0), (740.0, 68.0), (765.0, 61.0)];
pub const CORE_IN: Tab = &[(150.0, 34.0), (196.0, 40.0), (265.0, 44.0), (285.0, 46.0), (440.0, 40.0), (450.0, 30.0), (540.0, 30.0), (550.0, 36.0), (690.0, 34.0), (760.0, 30.0), (820.0, 0.0)];
const PLUG: Tab = &[(690.0, 40.0), (740.0, 44.0), (765.0, 46.0), (800.0, 44.0), (840.0, 37.0), (880.0, 26.0), (915.0, 12.0), (945.0, 0.0)];
const SPINNER: Tab = &[(78.0, 0.0), (100.0, 20.0), (130.0, 30.0), (150.0, 34.0), (165.0, 36.0)];

/// Zakresy zespołów wzdłuż osi (j. tablicowe).
pub const SPAN_LPC: (f32, f32) = (205.0, 265.0);
pub const SPAN_HPC: (f32, f32) = (285.0, 440.0);
pub const SPAN_COMB: (f32, f32) = (450.0, 540.0);
pub const SPAN_HPT: (f32, f32) = (548.0, 585.0);
pub const SPAN_LPT: (f32, f32) = (595.0, 685.0);

/// Środek osi silnika wzdłuż x (j. tablicowe) – leży w początku układu sceny.
pub const X_MID: f32 = 480.0;
/// Drzwi blokujące rewersu kaskadowego: od zawiasu do tylnej krawędzi (j. tablicowe).
const BLOCK_X: (f32, f32) = (382.0, 428.0);

/* ------------------------------------------------------------------ materiały */

const PAINT: Mat = Mat::new(0xe9ecef, 0.72).finish(crate::geom::Finish::Paint);
const LINER: Mat = Mat::new(0x3a3f46, 0.12).finish(crate::geom::Finish::Composite);
const LIP: Mat = Mat::metal(0xd6dadf, 0.85).finish(crate::geom::Finish::Brushed);
const DUCT: Mat = Mat::metal(0x5a626c, 0.5);
const CASE: Mat = Mat::new(0x7d8590, 0.5);
const DARK: Mat = Mat::metal(0x5a626c, 0.55);
const TITAN: Mat = Mat::metal(0xb4bcc5, 0.75).finish(crate::geom::Finish::Brushed);
const COMPOSITE: Mat = Mat::new(0x1f242b, 0.9).finish(crate::geom::Finish::Composite);
const BRIGHT: Mat = Mat::new(0xc9ced6, 0.8);
const STATOR: Mat = Mat::metal(0x7c8590, 0.6);
const STEEL: Mat = Mat::metal(0x9aa2ac, 0.66);
const COMBUSTOR: Mat = Mat::metal(0x7d5f48, 0.5);
const TURBINE: Mat = Mat::metal(0x8f8577, 0.62);
const TBC: Mat = Mat::new(0xb9a98f, 0.45);
const NOZZLE: Mat = Mat::metal(0x5a626c, 0.55);
const COPPER: Mat = Mat::metal(0xb87333, 0.6);
const SPIN: Mat = Mat::new(0x23272d, 0.95);
const NGV_HP: Mat = Mat::new(0xb3a48c, 0.45);
const NGV_LP: Mat = Mat::metal(0x857b6e, 0.55);
const DISK: Mat = Mat::metal(0x6d747d, 0.6);
const TRF: Mat = Mat::metal(0x8a9099, 0.55);
const NOZZLE_LIP: Mat = Mat::metal(0x9c958c, 0.6).finish(crate::geom::Finish::Brushed);
const HOT: Mat = Mat::metal(0x6a5546, 0.45);

fn spool_mat(spool: u8) -> Mat {
    match spool {
        0 => Mat::new(0x38bdf8, 0.5),
        1 => Mat::new(0x4ade80, 0.5),
        _ => Mat::new(0xf87171, 0.5),
    }
}

/* ------------------------------------------------------------------ budowa */

/// Zbudowany silnik: siatka, punkty podpisów i dane do ruchu.
pub struct Engine {
    pub cfg: EngineCfg,
    pub mesh: MeshBuilder,
    /// Podpisy: zespół i punkt w scenie (w ćwiartce przekroju).
    pub labels: Vec<(u32, Vec3)>,
    /// Podpisy elementów osprzętu (zakładka osprzętu).
    pub sub_labels: Vec<(u32, Vec3)>,
    /// Promień wentylatora w metrach (do skali kamery).
    pub fan_r_m: f32,
}

/// Przelicznik współrzędnych przekroju na scenę.
#[derive(Clone, Copy)]
pub struct Frame {
    pub k: f32,
}

impl Frame {
    pub fn x(&self, x: f32) -> f32 {
        (x - X_MID) * self.k
    }
    pub fn r(&self, r: f32) -> f32 {
        r * self.k
    }
    /// Punkt (x, r) pod kątem θ (0 – góra, π/2 – w stronę kamery).
    pub fn p(&self, x: f32, r: f32, th: f32) -> Vec3 {
        Vec3::new(self.x(x), self.r(r) * th.cos(), self.r(r) * th.sin())
    }
}

fn rev(f: &Frame, prof: &[(f32, f32)], seg: usize) -> Piece {
    let pr: Vec<(f32, f32)> = prof.iter().map(|&(x, r)| (f.x(x), f.r(r))).collect();
    Piece::revolve(&pr, seg, Vec3::ZERO)
}

/// Przekroje jednej łopatki w układzie lokalnym (j. tablicowe): (osiowo, promień, obwodowo) dla wierszy
/// wzdłuż promienia; każdy wiersz to obwiednia profilu (strona ssąca, potem ciśnieniowa).
#[allow(clippy::too_many_arguments)]
fn blade_rows(r0: f32, r1: f32, c_root: f32, c_tip: f32, st_root: f32, st_tip: f32, camber: f32, thick: f32, sweep: f32, m: usize, n: usize, fan: Option<bool>) -> Vec<Vec<(f32, f32, f32)>> {
    let mut rows = Vec::with_capacity(m + 1);
    for j in 0..=m {
        let u = j as f32 / m as f32;
        let r = r0 + (r1 - r0) * u;
        let (c, st, cam, th, sw, lean) = match fan {
            // łopata wentylatora: szeroka, cięciwa rośnie ku końcowi, profil cienki na końcu, krawędź jak szabla
            Some(_) => {
                let c = c_root + (c_tip - c_root) * u.powf(0.7);
                (c, st_root + (st_tip - st_root) * u.powf(0.9), 0.11 * (1.0 - u) + 0.035, 0.12 * (1.0 - u) + 0.022, -0.08 * c * (std::f32::consts::PI * u).sin() + 0.18 * c * u * u * u, 0.07 * c * u * u)
            }
            None => {
                let c = c_root + (c_tip - c_root) * u;
                (c, st_root + (st_tip - st_root) * u, camber, thick, sweep * u * u * c, 0.0)
            }
        };
        let (s0, s1) = if fan == Some(true) { (-0.5f32, -0.36f32) } else { (-0.5, 0.5) };
        let th = if fan == Some(true) { th * 1.12 } else { th };
        let mut row = Vec::with_capacity(2 * (n + 1));
        for side in 0..2 {
            for i in 0..=n {
                let k = if side == 0 { i } else { n - i };
                let sx = s0 + (s1 - s0) * k as f32 / n as f32;
                let q = (1.0 - 4.0 * sx * sx).max(0.0);
                let yc = cam * c * q;
                let t = th * c * q.sqrt() * if side == 0 { 0.5 } else { -0.5 };
                let (aa, bb) = (sx * c, yc + t);
                row.push((aa * st.cos() - bb * st.sin() + sw, r, aa * st.sin() + bb * st.cos() + lean));
            }
        }
        rows.push(row);
    }
    rows
}

/// Łopatka z przekrojów, ustawiona w miejscu x pod kątem `a` wokół osi.
fn place_blade(f: &Frame, x: f32, a: f32, rows: &[Vec<(f32, f32, f32)>]) -> Piece {
    let (ca, sa) = (a.cos(), a.sin());
    let pts: Vec<Vec<Vec3>> = rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|&(dx, r, dz)| Vec3::new(f.x(x + dx), f.r(r * ca - dz * sa), f.r(r * sa + dz * ca)))
                .collect()
        })
        .collect();
    Piece::loft(&pts, true)
}

/// Pierścień łopatek z prawdziwym profilem (wygięcie, grubość, skręcenie od nasady do końca).
/// `twist` > 0 – wirnik, < 0 – kierownica (odwrotne ustawienie).
fn blade_ring(_f: &Frame, x: f32, r0: f32, r1: f32, c: f32, n: usize, twist: f32, phase: f32) -> Vec<Piece> {
    let f = _f;
    let st = twist.abs().min(1.2);
    let sign = twist.signum();
    let rows = blade_rows(r0, r1, c * 1.15, c * 0.9, sign * st * 0.8, sign * st * 1.1, sign * 0.1, 0.12, 0.0, 4, 6, None);
    (0..n).map(|b| place_blade(f, x, b as f32 / n as f32 * std::f32::consts::TAU + phase, &rows)).collect()
}

/// Wieniec turbiny: łopatki grube i mocno wygięte (strumień skręcany o ok. 100°), kierownice w drugą stronę.
fn turbine_ring(f: &Frame, x: f32, r0: f32, r1: f32, c: f32, n: usize, rotor: bool, phase: f32) -> Vec<Piece> {
    let sign = if rotor { 1.0 } else { -1.0 };
    let rows = blade_rows(r0, r1, c * 1.05, c * 0.95, sign * 0.55, sign * 0.8, sign * 0.24, 0.24, 0.0, 4, 8, None);
    (0..n).map(|b| place_blade(f, x, b as f32 / n as f32 * std::f32::consts::TAU + phase, &rows)).collect()
}

/// Osobne powierzchnie korpusu łopaty i polerowanej krawędzi natarcia.
fn fan_ring(f: &Frame, x: f32, r0: f32, r1: f32, c: f32, n: usize, twist: f32) -> Vec<(Piece, Piece)> {
    let body = blade_rows(r0, r1, c, c * 1.6, twist * 0.45, twist * 1.2, 0.0, 0.0, 0.0, 14, 14, Some(false));
    let sheath = blade_rows(r0, r1, c, c * 1.6, twist * 0.45, twist * 1.2, 0.0, 0.0, 0.0, 14, 4, Some(true));
    (0..n)
        .map(|b| {
            let a = b as f32 / n as f32 * std::f32::consts::TAU;
            // Wygięcie wzdłuż obwodu zachowuje promień końcówek przy skręceniu profilu.
            let surface = |rows: &[Vec<(f32, f32, f32)>]| {
                let rings: Vec<Vec<Vec3>> = rows.iter().map(|row| row.iter().map(|&(dx, r, dz)| {
                    let u = (r - r0) / (r1 - r0);
                    f.p(x + dx, r, a + dz / r + 0.18 * u * u - 0.07 * u)
                }).collect()).collect();
                Piece::loft(&rings, true)
            };
            (surface(&body), surface(&sheath))
        })
        .collect()
}

/// Pełna bryła obrotowa między obrysem zewnętrznym i wewnętrznym (normalne do wnętrza bryły – zaślepka
/// przekroju): wewnętrzna ścianka od tyłu do przodu, zewnętrzna od przodu do tyłu.
fn solid_ring(f: &Frame, outer: &[(f32, f32)], inner: &[(f32, f32)], seg: usize, m_out: Mat, m_in: Mat) -> Piece {
    let mut prof: Vec<(f32, f32, bool)> = inner.iter().rev().map(|&(x, r)| (x, r, true)).collect();
    prof.extend(outer.iter().map(|&(x, r)| (x, r, false)));
    prof.push((inner[inner.len() - 1].0, inner[inner.len() - 1].1, true));
    let rows: Vec<Vec<Vec3>> = prof.iter().map(|&(x, r, _)| (0..seg).map(|k| f.p(x, r, k as f32 / seg as f32 * std::f32::consts::TAU)).collect()).collect();
    let mut p = Piece::loft(&rows, false);
    p.cols = Some(prof.iter().flat_map(|&(_, _, inn)| std::iter::repeat_n(if inn { m_in } else { m_out }, seg)).collect());
    p
}

/// Tarcza wirnika pod wieńcem: obręcz, środnik i piasta.
fn rotor_disk(f: &Frame, x: f32, r_rim: f32, w: f32, bore: f32) -> Piece {
    let hub = bore + 3.0;
    rev(f, &[(x - w * 0.6, bore), (x - w * 0.6, hub), (x - w * 0.15, hub + 1.5), (x - w * 0.15, r_rim - 4.0), (x - w * 0.6, r_rim - 2.0), (x - w * 0.6, r_rim), (x + w * 0.6, r_rim), (x + w * 0.6, r_rim - 2.0), (x + w * 0.15, r_rim - 4.0), (x + w * 0.15, hub + 1.5), (x + w * 0.6, hub), (x + w * 0.6, bore)], 48)
}

/// Płomień wzdłuż `dir` od nasady `base` (kształt łzy jak w dawnej wersji: wąska nasada, pękaty przód, ostry
/// koniec): zewnętrzna powłoka i wewnętrzny rdzeń (połowa promienia, 0,6 długości). `u`, `v` – półosie przekroju
/// (długości mnożone przez `r`), `seed` – przesunięcie animacji (0–0,5). Wygląd liczy shader (`fs_flame`).
fn flame(base: Vec3, dir: Vec3, u: Vec3, v: Vec3, len: f32, r: f32, seed: f32) -> [Piece; 2] {
    let shell = |len: f32, r: f32, core: bool| {
        const SEG: usize = 24;
        const N: usize = 28;
        let rows: Vec<Vec<Vec3>> = (0..=N)
            .map(|i| {
                let t = i as f32 / N as f32;
                let rr = (std::f32::consts::PI * t.powf(0.55)).sin().max(0.0).powf(0.85) * (1.0 - 0.15 * t) + if i == 0 { 0.18 } else { 0.0 };
                let c = base + dir * len * t;
                (0..SEG).map(|j| {
                    let ang = j as f32 / SEG as f32 * std::f32::consts::TAU;
                    c + (u * ang.cos() + v * ang.sin()) * r * rr.max(0.0005)
                }).collect()
            })
            .collect();
        let mut p = Piece::loft(&rows, false);
        let a = (seed.fract() * 0.5 + if core { 0.5 } else { 0.0 }).min(1.0);
        p.cols = Some(
            (0..=N)
                .flat_map(|i| {
                    (0..SEG).map(move |j| {
                        let ang = j as f32 / SEG as f32 * std::f32::consts::TAU;
                        let b = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
                        Mat { rgb: [b(i as f32 / N as f32), b(ang.cos() * 0.5 + 0.5), b(ang.sin() * 0.5 + 0.5)], gloss: a, flags: 0 }
                    })
                })
                .collect(),
        );
        p
    };
    [shell(len, r, false), shell(len * 0.6, r * 0.5, true)]
}

fn node_part(part: EPart, node: u32, flags: u32) -> u32 {
    part.id() | flags | (node << 16)
}

impl Engine {
    pub fn build(cfg: EngineCfg) -> Self {
        if cfg.layout == Layout::Military {
            return Self::build_military(cfg);
        }
        let f = Frame { k: cfg.k() };
        let mut m = MeshBuilder::default();
        let fs = cfg.fs();
        let fan_r = cfg.fan_r() * fs;
        let has_fan = cfg.has_fan();
        let seg = 72;
        let mut labels = Vec::new();
        let mut sub_labels: Vec<(u32, Vec3)> = Vec::new();
        let sp = |p: EPart| if cfg.spread_part == p.id() { cfg.spread } else { 0.0 };
        let th_l = 0.75f32; // kąt podpisów – w ćwiartce przekroju

        if has_fan {
            // gondola: kanał (wewnątrz) → krawędź wlotu → poszycie; przód (wlot), środek (stała), tył (osłona rewersu)
            let scale_r = |t: Tab, x: f32| lerp_table(t, x) * (fan_r / 166.0);
            let long = cfg.mixed();
            let x_end = if long { 765.0 } else { 600.0 };
            let outer = |x: f32| if x <= 600.0 { scale_r(NAC_OUT, x) } else { scale_r(NAC_OUT, 600.0) - (x - 600.0) * 0.25 };
            let inner = |x: f32| if x <= 600.0 { scale_r(NAC_IN, x) } else { scale_r(NAC_IN, 600.0) - (x - 600.0) * 0.27 };
            let ring = |x0: f32, x1: f32, lip: bool| -> (Piece, Vec<bool>) {
                let xs = lin(x0, x1, ((x1 - x0) / 12.0).ceil().max(2.0) as usize);
                let mut prof: Vec<(f32, f32, bool)> = xs.iter().rev().map(|&x| (x, inner(x), true)).collect();
                if lip {
                    let (c, rr) = ((outer(x0) + inner(x0)) / 2.0, (outer(x0) - inner(x0)) / 2.0);
                    for k in 1..12 {
                        let a = -std::f32::consts::FRAC_PI_2 + k as f32 / 12.0 * std::f32::consts::PI;
                        prof.push((x0 - rr * a.cos(), c + rr * a.sin(), true));
                    }
                }
                prof.extend(xs.iter().map(|&x| (x, outer(x), false)));
                if !lip {
                    prof.push((x0, inner(x0), true));
                }
                let rows: Vec<Vec<Vec3>> = prof.iter().map(|&(x, r, _)| (0..seg).map(|k| f.p(x, r, k as f32 / seg as f32 * std::f32::consts::TAU)).collect()).collect();
                let mut p = Piece::loft(&rows, false);
                let nlip = if lip { xs.len() } else { usize::MAX };
                p.cols = Some(prof.iter().enumerate().flat_map(|(i, &(_, _, inn))| std::iter::repeat_n(if lip && i >= nlip && i < nlip + 11 { LIP } else if inn && lip { interior::ACOUSTIC } else if inn { LINER } else { PAINT }, seg)).collect());
                (p, Vec::new())
            };
            let (inlet, _) = ring(64.0, 175.0, true);
            m.add(&inlet, PAINT, node_part(EPart::Inlet, en::INLET, F_SKIN | F_SOLID));
            let (mid, _) = ring(175.0, 366.0, false);
            m.add(&mid, PAINT, node_part(EPart::Bypass, en::NACELLE, F_SKIN | F_SOLID));
            if !long && cfg.reverser == Reverser::Door {
                reverser::doors(&mut m, &f);
            } else {
                let (sleeve, _) = ring(366.0, x_end, false);
                m.add(&sleeve, PAINT, node_part(EPart::Bypass, en::SLEEVE, F_SKIN | F_SOLID));
                if !long && cfg.reverser == Reverser::Cascade {
                    reverser::cascade(&mut m, &f, fan_r / 166.0);
                } else if !long && cfg.reverser == Reverser::Bucket {
                    reverser::buckets(&mut m, &f);
                }
            }
            labels.push((EPart::Inlet.id(), f.p(95.0, outer(95.0) + 22.0, th_l)));
            labels.push((EPart::Bypass.id(), f.p(330.0, outer(330.0) + 20.0, th_l)));
            // wentylator: kołpak, łopaty (jedna jasna – widać obroty), kierownice wylotowe
            let fan_node = en::FAN;
            m.add(&rev(&f, SPINNER, 48), SPIN, node_part(EPart::Fan, fan_node, 0));
            let n_blades = if cfg.fan_d < 2.0 { 36 } else if cfg.fan_d < 2.6 { 24 } else { 22 };
            let fan_mat = if cfg.spool_colors {
                spool_mat(0)
            } else if cfg.layout == Layout::Tf3 {
                Mat::metal(0x69717c, 0.53).finish(crate::geom::Finish::Brushed)
            } else if cfg.fan_d < 2.0 { TITAN } else { COMPOSITE };
            let chord = if n_blades > 24 { 26.0 } else { 38.0 };
            for (i, (body, sheath)) in fan_ring(&f, 158.0, 36.0, fan_r - 2.0, chord, n_blades, 0.95).into_iter().enumerate() {
                m.add(&body, if i == 0 && cfg.layout != Layout::Tf3 { BRIGHT } else { fan_mat }, node_part(EPart::Fan, fan_node, 0));
                m.add(&sheath, TITAN, node_part(EPart::Fan, fan_node, 0));
            }
            interior::intake(&mut m, &f, fan_r, n_blades);
            accessories::vanes(&mut m, &f, 186.0, (84.0, fan_r - 3.0), 6.0, 36, -0.3, Mat::metal(0xaab2bb, 0.5), node_part(EPart::Fan, en::FAN_ST, 0));
            labels.push((EPart::Fan.id(), f.p(158.0, fan_r * 0.7, th_l)));
            // rozwidlenia kanału (góra i dół)
            for a in [0.0f32, std::f32::consts::PI] {
                let pts: Vec<Vec3> = [(200.0, 100.0), (420.0, 104.0), (420.0, inner(420.0)), (200.0, inner(200.0))].iter().map(|&(x, r)| f.p(x, r, a)).collect();
                let flat: Vec<[f32; 2]> = [(200.0, 100.0), (420.0, 104.0), (420.0, inner(420.0)), (200.0, inner(200.0))].iter().map(|&(x, r)| [x, r]).collect();
                let side = Vec3::new(0.0, -a.sin(), a.cos()) * f.r(4.0);
                for s in [-1.0f32, 1.0] {
                    let p = Piece::polygon(&pts.iter().map(|q| *q + side * s).collect::<Vec<_>>(), &flat);
                    m.add(&p, LINER, node_part(EPart::Bypass, en::NACELLE, 0));
                }
            }
            // przekładnia (GTF): pierścień kół zębatych za wentylatorem
            if cfg.geared() {
                m.add(&rev(&f, &[(170.0, 0.0), (170.0, 30.0), (195.0, 30.0), (195.0, 0.0)], 32), COPPER, node_part(EPart::Fan, en::FAN_ST, 0));
                for k in 0..5 {
                    let a = k as f32 / 5.0 * std::f32::consts::TAU;
                    m.add(&Piece::cylinder(f.p(182.0, 20.0, a), Vec3::X, f.r(8.0), f.r(18.0), 16), STEEL, node_part(EPart::Fan, en::FAN_ST, 0));
                }
            }
        }

        // osłona rdzenia (wewnętrzna ścianka kanału obejściowego) i ścianki kanału rdzenia
        // osłona rdzenia razem ze ścianką kanału rdzenia – jedna pełna bryła (w przekroju widać jej grubość)
        let xs = lin(196.0, 765.0, 60);
        let cowl: Vec<(f32, f32)> = xs.iter().map(|&x| (x, lerp_table(COWL, x))).collect();
        let cowl_in: Vec<(f32, f32)> = cowl.iter().map(|&(x, r)| (x, r - 1.6)).collect();
        m.add(&solid_ring(&f, &cowl, &cowl_in, seg, CASE, DARK), CASE, node_part(EPart::Bypass, en::CASING, F_SKIN | F_SOLID));
        // obudowa rdzenia (cienka ścianka kanału gorącego) – między nią a osłoną jest przedział rdzenia
        let core_o: Vec<(f32, f32)> = xs.iter().map(|&x| (x, (lerp_table(CORE_OUT, x) + 2.8).min(lerp_table(COWL, x) - 2.0))).collect();
        let core_i: Vec<(f32, f32)> = xs.iter().map(|&x| (x, lerp_table(CORE_OUT, x) + 1.0)).collect();
        m.add(&solid_ring(&f, &core_o, &core_i, seg, STEEL, DUCT), DUCT, node_part(EPart::Hpc, en::CASING, F_SKIN | F_SOLID));
        m.add(&rev(&f, CORE_IN, 72), DARK, node_part(EPart::Shafts, en::STATIC, F_SKIN));

        // sprężarka NP / pośrednia
        let lp_spool: u8 = if cfg.layout == Layout::Tf3 { 1 } else { 0 };
        let tf3 = cfg.layout == Layout::Tf3;
        let lpc_n = if !has_fan { 0 } else if tf3 { 8 } else { 4 };
        let lpc_span = if tf3 { (203.0, 298.0) } else { SPAN_LPC };
        for i in 0..lpc_n {
            let xs = lpc_span.0 + i as f32 * (lpc_span.1 - lpc_span.0) / lpc_n as f32;
            let x = xs + sp(EPart::Lpc) * (i as f32 - lpc_n as f32 / 2.0) * 12.0;
            let (r0, r1) = (lerp_table(CORE_IN, xs) + 1.0, lerp_table(CORE_OUT, xs) - 1.0);
            let mat = if cfg.spool_colors { spool_mat(lp_spool) } else { TITAN };
            let ch = if tf3 { 5.5 } else { 7.0 };
            m.add(&rotor_disk(&f, x, r0, ch, if tf3 { 11.8 } else { 9.0 }), DISK, node_part(EPart::Lpc, en::LPC, 0));
            interior::stage(&mut m, &f, x, r0, ch, EPart::Lpc, en::LPC);
            for (j, b) in blade_ring(&f, x, r0, r1, ch, 48, 0.8, 0.0).into_iter().enumerate() {
                m.add(&b, if j == 0 { BRIGHT } else { mat }, node_part(EPart::Lpc, en::LPC, 0));
            }
            accessories::vanes(&mut m, &f, x + if tf3 { 6.0 } else { 8.0 }, (r0,r1), if tf3 { 4.0 } else { 5.0 }, 56, -0.6, STATOR, node_part(EPart::Lpc, en::LPC_ST, 0));
        }
        if lpc_n > 0 {
            labels.push((EPart::Lpc.id(), f.p(235.0, 60.0, th_l)));
        }
        // sprężarka WP: stopnie dopasowane do zakresu, łopatki coraz krótsze
        let n = cfg.hpc_stages.max(1) as usize;
        let (x0, x1) = if !has_fan { (200.0, 440.0) } else if tf3 { (305.0, 440.0) } else { SPAN_HPC };
        let pitch = (x1 - x0) / n as f32;
        for i in 0..n {
            let spread = sp(EPart::Hpc) * (i as f32 - n as f32 / 2.0) * 14.0;
            let x = x0 + (i as f32 + 0.25) * pitch + spread;
            let xs = x0 + (i as f32 + 0.25) * pitch;
            let (r0, r1) = (lerp_table(CORE_IN, xs) + 1.0, lerp_table(CORE_OUT, xs) - 1.0);
            let k = i as f32 / n as f32;
            let mat = if cfg.spool_colors { spool_mat(2) } else if k > 0.6 { STEEL } else { TITAN };
            let nb = 50 + (k * 40.0) as usize;
            for (j, b) in blade_ring(&f, x, r0, r1, pitch * 0.38, nb, 0.75, 0.0).into_iter().enumerate() {
                m.add(&b, if j == 0 { BRIGHT } else { mat }, node_part(EPart::Hpc, en::HPC, 0));
            }
            accessories::vanes(&mut m, &f, x + pitch * 0.5, (r0,r1), pitch * 0.3, nb + 10, -0.55, STATOR, node_part(EPart::Hpc, en::HPC_ST, 0));
            interior::stage(&mut m, &f, x, r0, pitch * 0.35, EPart::Hpc, en::HPC);
            m.add(&rotor_disk(&f, x, r0, pitch * 0.35, 22.0), DARK, node_part(EPart::Hpc, en::HPC, 0));
        }
        labels.push((EPart::Hpc.id(), f.p(360.0, 66.0, th_l)));

        // kolektory upustu powietrza na obudowie
        for x in [330.0f32, 395.0] {
            let r = lerp_table(COWL, x) - 3.0;
            m.add(&rev(&f, &[(x - 3.0, r - 2.5), (x - 3.0, r), (x + 3.0, r), (x + 3.0, r - 2.5)], 48), Mat::metal(0x9c6b43, 0.5), node_part(EPart::Hpc, en::CASING, 0));
        }

        // komora spalania (pierścieniowa, jak w Trencie XWB): dyfuzor za kierownicami wylotowymi sprężarki,
        // obudowa wewnętrzna, płomieniówka z cienkich ścianek (od strony płomienia powłoka ceramiczna,
        // przebarwiona od żaru) z kopułą, osłonami wlotu i osłonami cieplnymi, zawirowywacze z wtryskiwaczami,
        // rzędy otworów pierwotnych i rozcieńczających z obrzeżami, pierścienie chłodzące, świece zapłonowe
        // i płomień w strefie pierwotnej; ścianka zewnętrzna zwęża się do kierownic turbiny WP
        let cp = node_part(EPart::Comb, en::COMB, 0);
        let cskin = node_part(EPart::Comb, en::COMB, F_SKIN);
        let cs = node_part(EPart::Comb, en::COMB, F_SKIN | F_SOLID);
        let cx = sp(EPart::Comb);
        // przesunięcie elementu komory przy rozkładzie: (osiowo, promieniowo) w j. tablicowych
        let mv = |p: Piece, dx: f32, dr: f32| -> Piece {
            if cx == 0.0 {
                return p;
            }
            let k = f.k;
            p.transformed(|q| {
                let r = (q.y * q.y + q.z * q.z).sqrt().max(1e-4);
                let s = (r + dr * cx * k) / r;
                Vec3::new(q.x + dx * cx * k, q.y * s, q.z * s)
            })
        };
        accessories::vanes(&mut m, &f, 447.0, (40.0,49.5), 5.0, 90, -0.4, STATOR, cp);
        const X0: f32 = 460.0;
        const X1: f32 = 537.0;
        // ścianki płomieniówki: zewnętrzna 61,5 → 55,5 (zwęża się do kierownic), wewnętrzna 35,5 → 31,5
        let r_out = |x: f32| {
            let u = ((x - X0) / (X1 - X0)).clamp(0.0, 1.0);
            61.5 - 1.5 * u - 4.5 * u * u
        };
        let r_in = |x: f32| {
            let u = ((x - X0) / (X1 - X0)).clamp(0.0, 1.0);
            35.5 - 4.0 * u * u
        };
        let tw = 0.7; // grubość ścianki
        let hot = |x: f32| {
            // powłoka ceramiczna: z przodu jasna, dalej przypalona na brązowo, przy wylocie sino-szara
            let k = ((x - X0) / (X1 - X0)).clamp(0.0, 1.0);
            let a = [0xe2u8, 0xd6, 0xbb];
            let b = [0xa8u8, 0x82, 0x5e];
            let c = [0x8au8, 0x86, 0x8c];
            let mix = |p: u8, q: u8, t: f32| (p as f32 + (q as f32 - p as f32) * t) as u32;
            let (p, q, t) = if k < 0.5 { (a, b, k * 2.0) } else { (b, c, (k - 0.5) * 2.0) };
            Mat::new((mix(p[0], q[0], t) << 16) | (mix(p[1], q[1], t) << 8) | mix(p[2], q[2], t), 0.35)
        };
        let shell = Mat::metal(0x9ba3ac, 0.6);
        let xs = lin(X0, X1, 24);
        let liner = |outer_wall: bool| -> Piece {
            let base: Vec<(f32, f32)> = xs.iter().map(|&x| (x, if outer_wall { r_out(x) } else { r_in(x) })).collect();
            let o: Vec<(f32, f32)> = base.iter().map(|&(x, r)| (x, if outer_wall { r + tw } else { r })).collect();
            let i: Vec<(f32, f32)> = base.iter().map(|&(x, r)| (x, if outer_wall { r } else { r - tw })).collect();
            let mut p = solid_ring(&f, &o, &i, 96, shell, shell);
            // strona płomienia: wewnętrzna powierzchnia ścianki zewnętrznej i zewnętrzna ścianki wewnętrznej
            let mut prof: Vec<(f32, bool)> = i.iter().rev().map(|q| (q.0, true)).collect();
            prof.extend(o.iter().map(|q| (q.0, false)));
            prof.push((i[i.len() - 1].0, true));
            p.cols = Some(prof.iter().flat_map(|&(x, inn)| std::iter::repeat_n(if inn == outer_wall { hot(x) } else { shell }, 96)).collect());
            p
        };
        m.add(&mv(liner(true), 10.0, 22.0), shell, cs);
        // ścianka wewnętrzna zostaje cała (jak na rysunkach przekrojowych) – na jej tle widać płomienie
        m.add(&mv(liner(false), 10.0, -12.0), shell, cp);
        // kopuła (ściana czołowa) z osłoną cieplną i osłony wlotu (kaptur dzielący strumień z dyfuzora)
        let dome_o = [(456.0, 47.0), (456.6, 52.0), (457.8, 57.0), (459.2, 60.2), (X0, r_out(X0) + tw)];
        let dome_i = [(456.0, 47.0), (456.6, 42.0), (457.8, 38.0), (459.2, 36.0), (X0, r_in(X0) - tw)];
        let dome_back_o: Vec<(f32, f32)> = dome_o.iter().map(|&(x, r)| (x + 1.6, r - 0.4)).collect();
        let dome_back_i: Vec<(f32, f32)> = dome_i.iter().map(|&(x, r)| (x + 1.6, r + 0.4)).collect();
        let dome = |a: &[(f32, f32)], b: &[(f32, f32)]| solid_ring(&f, a, b, 96, shell, hot(X0));
        m.add(&mv(dome(&dome_o, &dome_back_o), -12.0, 0.0), shell, cs);
        m.add(&mv(dome(&dome_back_i, &dome_i), -12.0, 0.0), shell, cs);
        m.add(&mv(solid_ring(&f, &[(447.0, 61.0), (452.0, 62.2), (456.5, 62.4), (X0, r_out(X0) + tw)], &[(447.0, 60.4), (452.0, 61.5), (456.5, 61.7), (X0, r_out(X0))], 96, STEEL, STEEL), -12.0, 0.0), STEEL, cs);
        m.add(&mv(solid_ring(&f, &[(447.0, 35.6), (452.0, 34.5), (456.5, 34.3), (X0, r_in(X0))], &[(447.0, 35.0), (452.0, 33.8), (456.5, 33.6), (X0, r_in(X0) - tw)], 96, STEEL, STEEL), -12.0, 0.0), STEEL, cs);
        // dyfuzor: za kierownicami wylotowymi kanał rozszerza się i zwalnia powietrze
        m.add(&solid_ring(&f, &[(442.0, 50.5), (448.0, 51.5), (452.0, 54.0)], &[(442.0, 49.6), (448.0, 50.6), (452.0, 53.1)], 96, STEEL, STEEL), STEEL, cs);
        m.add(&solid_ring(&f, &[(442.0, 39.6), (448.0, 38.8), (452.0, 37.4)], &[(442.0, 38.7), (448.0, 37.9), (452.0, 36.5)], 96, STEEL, STEEL), STEEL, cs);
        let hole = Mat::new(0x1a1410, 0.2);
        let rim = Mat::metal(0xc9b99b, 0.5);
        let injectors = if tf3 { 20 } else { 18 };
        // Wąskie pasy nośne zostają w przekroju razem z dyszami.
        m.add(&mv(solid_ring(&f, &[(447.,68.4),(455.,69.0)], &[(447.,66.4),(455.,66.9)], 96, STEEL, DUCT), -24.,40.), STEEL, cp);
        m.add(&mv(solid_ring(&f, &[(456.,53.6),(458.,53.6)], &[(456.,51.9),(458.,51.9)], 96, STEEL, DUCT), -18.,0.), STEEL, cp);
        for k in 0..injectors {
            let a = k as f32 / injectors as f32 * std::f32::consts::TAU;
            let radial = Vec3::new(0.0, a.cos(), a.sin());
            let tang = Vec3::new(0.0, -a.sin(), a.cos());
            // zawirowywacz: łopatkowy pierścień w kopule i wylot dyszy paliwa pośrodku
            let c0 = f.p(458.2, 48.0, a);
            for i in 0..10 {
                let t0 = i as f32 / 10.0 * std::f32::consts::TAU;
                let d = radial * t0.cos() + tang * t0.sin();
                m.add(&mv(Piece::tube(c0 + d * f.r(2.0), c0 + d * f.r(4.4) + Vec3::X * f.r(0.8), f.r(0.45), 4), -18.0, 0.0), STEEL, cp);
            }
            m.add(&mv(Piece::cylinder(c0, Vec3::X, f.r(4.8), f.r(1.2), 16), -18.0, 0.0), STEEL, cp);
            m.add(&mv(Piece::cylinder(c0 + Vec3::X * f.r(0.7), Vec3::X, f.r(1.6), f.r(0.6), 10), -18.0, 0.0), hole, cp);
            // wtryskiwacz: kołnierz na obudowie, nóżka z kanałem paliwa i głowica w zawirowywaczu
            m.add(&mv(Piece::cylinder(f.p(449.0, 69.0, a), radial, f.r(4.2), f.r(2.4), 12), -24.0, 40.0), STEEL, cp);
            m.add(&mv(Piece::tube(f.p(449.0, 69.0, a), f.p(449.0, 56.0, a), f.r(1.9), 10), -24.0, 40.0), STEEL, cp);
            m.add(&mv(Piece::tube(f.p(449.0, 56.5, a), f.p(452.0, 50.5, a), f.r(1.8), 10), -24.0, 40.0), STEEL, cp);
            m.add(&mv(Piece::tube(f.p(452.0, 50.5, a), f.p(457.6, 48.0, a), f.r(1.5), 10), -24.0, 40.0), STEEL, cp);
            accessories::injector(&mut m, &f, a, cx, cp);
            // płomień za zawirowywaczem w strefie pierwotnej (świeci przez wycięcie): powłoka i biały rdzeń
            for fp in flame(f.p(459.0, 48.0, a), Vec3::X, radial * 1.25, tang, f.r(40.0), f.r(4.2), k as f32 * 0.137) {
                m.add(&fp, Mat::new(0, 0.0), node_part(EPart::Comb, en::COMB, F_FLAME));
            }
            // otwory: pierwotne (po dwa na wtryskiwacz) i rozcieńczające (większe, między nimi), z obrzeżem
            for (x, rr, n, off) in [(480.0f32, 1.5f32, 2usize, 0.25f32), (503.0, 2.3, 1, 0.5), (515.0, 1.2, 2, 0.0)] {
                for j in 0..n {
                    let aa = a + (off + j as f32 / n as f32) * std::f32::consts::TAU / injectors as f32;
                    let rad = Vec3::new(0.0, aa.cos(), aa.sin());
                    let tg = Vec3::new(0.0, -aa.sin(), aa.cos());
                    // strona płomienia obu ścianek (otwór widać od środka komory) i strona obudowy ścianki zewnętrznej
                    for (r_s, sgn) in [(r_out(x), -1.0f32), (r_in(x), 1.0), (r_out(x) + tw, 1.0)] {
                        let c = f.p(x, r_s, aa) + rad * sgn * f.r(0.06);
                        let disc = |rad_k: f32, lift: f32| -> Piece {
                            let cc = c + rad * sgn * f.r(lift);
                            let mut pos = vec![cc];
                            for i in 0..16 {
                                let t = i as f32 / 16.0 * std::f32::consts::TAU;
                                pos.push(cc + (Vec3::X * t.cos() + tg * t.sin()) * f.r(rr * rad_k));
                            }
                            let idx: Vec<u32> = (0..16u32).flat_map(|i| [0, 1 + i, 1 + (i + 1) % 16]).collect();
                            Piece { pos, idx, cols: None }
                        };
                        let fl = if r_s > 45.0 { cskin } else { cp };
                        m.add(&mv(disc(1.35, 0.0), 10.0, if r_s > 45.0 { 22.0 } else { -12.0 }), rim, fl);
                        m.add(&mv(disc(1.0, 0.05), 10.0, if r_s > 45.0 { 22.0 } else { -12.0 }), hole, fl);
                    }
                }
            }
        }
        // pierścienie chłodzące (krawędzie płytek ścianki): wąskie występy po stronie płomienia
        for x in [470.0f32, 492.0, 524.0] {
            let (ro, ri) = (r_out(x), r_in(x));
            m.add(&mv(solid_ring(&f, &[(x - 1.0, ro), (x + 1.0, ro)], &[(x - 1.0, ro - 0.8), (x + 1.0, ro - 0.5)], 96, hot(x), hot(x)), 10.0, 22.0), hot(x), cs);
            m.add(&mv(solid_ring(&f, &[(x - 1.0, ri + 0.8), (x + 1.0, ri + 0.5)], &[(x - 1.0, ri), (x + 1.0, ri)], 96, hot(x), hot(x)), 10.0, -12.0), hot(x), cp);
        }
        // świece zapłonowe: przez obudowę i ściankę zewnętrzną do strefy pierwotnej
        for a in [0.5f32, 2.6] {
            accessories::saddle(&mut m, &f, 474.0, a, 3.2, cp);
            m.add(&mv(Piece::tube(f.p(474.0, r_out(474.0) - 1.0, a), f.p(474.0, 96.0, a), f.r(1.4), 8), 0.0, 50.0), COPPER, cp);
            m.add(&mv(Piece::cylinder(f.p(474.0, 98.0, a), Vec3::new(0.0, a.cos(), a.sin()), f.r(3.2), f.r(5.0), 10), 0.0, 50.0), Mat::new(0xe8e2d4, 0.5), cp);
        }
        // kierownice turbiny WP na wylocie komory
        accessories::vanes(&mut m, &f, 541.0, (31.0,55.0), 6.0, 48, -0.6, TBC, cp);
        labels.push((EPart::Comb.id(), f.p(495.0, 58.0, th_l)));

        // turbiny: kierownice (dysze turbiny), wirniki z tarczami; turbina NP z bandażami na końcach łopatek
        let hp_spool: u8 = 2;
        let rows = |m: &mut MeshBuilder, span: (f32, f32), stages: usize, part: EPart, rot: u32, st: u32, spool: u8| {
            let pitch = (span.1 - span.0) / stages as f32;
            let lpt = part == EPart::Lpt;
            let spr = sp(part);
            for i in 0..stages {
                let x0 = span.0 + i as f32 * pitch;
                let (r0, r1) = (lerp_table(CORE_IN, x0) + 1.0, lerp_table(CORE_OUT, x0) - 1.0);
                let x = x0 + spr * (i as f32 - stages as f32 / 2.0 + 0.5) * 30.0 + spr * 6.0;
                let ngv = if lpt { NGV_LP } else { NGV_HP };
                m.add_all(&turbine_ring(&f, x, r0, r1, pitch * 0.32, if lpt { 72 } else { 40 }, false, 0.0), ngv, node_part(part, st, 0));
                // platformy kierownic (pierścienie u nasady i na końcu)
                m.add(&rev(&f, &[(x - pitch * 0.17, r1), (x + pitch * 0.17, r1)], 72), ngv, node_part(part, st, 0));
                m.add(&rev(&f, &[(x - pitch * 0.17, r0), (x + pitch * 0.17, r0)], 72), ngv, node_part(part, st, 0));
                let mat = if cfg.spool_colors { spool_mat(spool) } else if part == EPart::Hpt { TBC } else { TURBINE };
                let xr = x + pitch * 0.5 + spr * 12.0;
                let (q0, q1) = (lerp_table(CORE_IN, x0 + pitch * 0.5) + 1.0, lerp_table(CORE_OUT, x0 + pitch * 0.5) - (if lpt { 2.5 } else { 1.0 }));
                for (j, b) in turbine_ring(&f, xr, q0, q1, pitch * 0.36, if lpt { 96 } else { 66 }, true, 0.0).into_iter().enumerate() {
                    m.add(&b, if j == 0 { BRIGHT } else { mat }, node_part(part, rot, 0));
                }
                if lpt {
                    // bandaż: pierścień łączący końce łopatek, z uszczelnieniem labiryntowym
                    m.add(&solid_ring(&f, &[(xr - pitch * 0.2, q1 + 2.4), (xr + pitch * 0.2, q1 + 2.4)], &[(xr - pitch * 0.2, q1), (xr + pitch * 0.2, q1)], 72, TURBINE, TURBINE), mat, node_part(part, rot, 0));
                    for dx in [-0.1f32, 0.1] {
                        m.add(&rev(&f, &[(xr + pitch * dx - 0.6, q1 + 2.4), (xr + pitch * dx, q1 + 3.6), (xr + pitch * dx + 0.6, q1 + 2.4)], 72), mat, node_part(part, rot, 0));
                    }
                }
                m.add(&rotor_disk(&f, xr, q0, pitch * 0.42, match rot { en::IPT => 11.8, en::HPT => 22.0, _ => 9.0 }), DISK, node_part(part, rot, 0));
            }
        };
        let (hpt_n, lpt_n) = match cfg.layout {
            Layout::Jet1 => (2, 0),
            Layout::Gtf => (2, 3),
            Layout::Tf3 => (1, 6),
            _ => (2, 5),
        };
        rows(&mut m, if hpt_n == 1 { (550.0, 576.0) } else { SPAN_HPT }, hpt_n, EPart::Hpt, en::HPT, en::HPT_ST, hp_spool);
        labels.push((EPart::Hpt.id(), f.p(566.0, 60.0, th_l)));
        if cfg.layout == Layout::Tf3 {
            rows(&mut m, (578.0, 604.0), 2, EPart::Lpt, en::IPT, en::IPT_ST, 1);
        }
        if lpt_n > 0 {
            rows(&mut m, (if cfg.layout == Layout::Tf3 { 605.0 } else { SPAN_LPT.0 }, SPAN_LPT.1), lpt_n, EPart::Lpt, en::LPT, en::LPT_ST, 0);
            labels.push((EPart::Lpt.id(), f.p(640.0, 72.0, th_l)));
        }
        // aktywna regulacja luzów: rury z otworkami owinięte wokół obudowy turbin, zasilane z kolektora
        let np = node_part(EPart::Lpt, en::CASING, F_SKIN);
        for x in [566.0f32, 612.0, 640.0, 668.0] {
            let r = lerp_table(CORE_OUT, x) + 7.0;
            let ring: Vec<Vec3> = (0..=48).map(|i| f.p(x, r, i as f32 / 48.0 * std::f32::consts::TAU)).collect();
            for w in ring.windows(2) {
                m.add(&Piece::tube(w[0], w[1], f.r(1.6), 6), STEEL, np);
            }
        }
        let feed: Vec<Vec3> = [(566.0f32, 70.0f32), (566.0, 82.0), (668.0, 90.0), (668.0, 81.0)].iter().map(|&(x, r)| f.p(x, r, 2.3)).collect();
        for w in feed.windows(2) {
            m.add(&Piece::tube(w[0], w[1], f.r(2.2), 8), STEEL, np);
        }

        // tylna rama turbiny: opływowe wsporniki (prostują strumień), piasta z tylnym łożyskiem
        let np = node_part(EPart::Nozzle, en::NOZZLE, 0);
        m.add_all(&blade_ring(&f, 705.0, 35.0, 72.5, 16.0, 12, -0.12, 0.2), TRF, np);
        m.add(&rev(&f, &[(690.0, 34.0), (690.0, 36.0), (722.0, 36.0), (722.0, 34.0)], 48), TRF, np);
        // stożek wylotowy z przebarwieniem od gorących spalin
        let plug = {
            let xs = crate::geom::refine(&PLUG.iter().map(|p| p.0).collect::<Vec<_>>(), 5.0);
            let pr: Vec<_> = xs.iter().map(|&x| (f.x(x), f.r(lerp_table(PLUG, x)))).collect();
            let mut p = Piece::revolve(&pr, 64, Vec3::ZERO);
            // Strefy utleniania metalu i smugi osadu wzdłuż strugi, przywiązane do stożka.
            let mut colors = Vec::with_capacity(p.pos.len());
            for x in xs {
                for sector in 0..64 {
                    let a = std::f32::consts::TAU * sector as f32 / 64.0;
                    let t = x + 3.5 * (7.0 * a).sin() + 1.8 * (13.0 * a).cos();
                    let steel = Vec3::new(156.0, 149.0, 132.0);
                    let straw = Vec3::new(149.0, 115.0, 81.0);
                    let oxide = Vec3::new(93.0, 82.0, 103.0);
                    let c = steel.lerp(straw, smooth(753.0, 799.0, t))
                        .lerp(oxide, smooth(799.0, 824.0, t))
                        .lerp(Vec3::new(85.0, 101.0, 118.0), smooth(823.0, 848.0, t))
                        .lerp(Vec3::splat(75.0), smooth(858.0, 940.0, t));
                    let soot = smooth(758.0, 943.0, t) * (0.18 + 0.12 * (11.0 * a).sin() + 0.055 * (19.0 * a).cos());
                    let rgb = (c * (1.0 - soot)).to_array().map(|v| v as u8);
                    colors.push(Mat { rgb, ..Mat::metal(0, 0.63 - 0.67 * soot) });
                }
            }
            p.cols = Some(colors);
            p
        };
        m.add(&plug, NOZZLE, np);
        // krawędź wylotu gorącego strumienia (cienki, ostry pierścień dyszy)
        let lip_r = lerp_table(COWL, 765.0);
        m.add(&solid_ring(&f, &[(745.0, lip_r + 2.0), (766.0, lip_r)], &[(745.0, lip_r - 4.0), (766.0, lip_r - 1.2)], 72, NOZZLE_LIP, HOT), NOZZLE_LIP, node_part(EPart::Nozzle, en::CASING, F_SKIN | F_SOLID));
        labels.push((EPart::Nozzle.id(), f.p(800.0, 70.0, th_l)));

        // wały i łożyska
        let lp_mat = if cfg.spool_colors { spool_mat(0) } else { STEEL };
        m.add(&Piece::tube(f.p(150.0, 0.0, 0.0), f.p(770.0, 0.0, 0.0), f.r(9.0), 20), lp_mat, node_part(EPart::Shafts, en::SHAFT_LP, 0));
        let hp_mat = if cfg.spool_colors { spool_mat(2) } else { CASE };
        let (start, end) = if tf3 { (298.0, 576.0) } else { (275.0, 590.0) };
        m.add(&solid_ring(&f, &[(start, 22.0), (end, 22.0)], &[(start, 14.0), (end, 14.0)], 48, hp_mat, DARK), hp_mat, node_part(EPart::Shafts, en::SHAFT_HP, F_SKIN | F_SOLID));
        interior::bearings(&mut m, &f, tf3, cfg.spool_colors);
        interior::exhaust(&mut m, &f);
        labels.push((EPart::Shafts.id(), f.p(470.0, 16.0, th_l + 0.3)));

        // osprzęt pod obudową wentylatora (między obudową wentylatora a osłoną): skrzynka napędów
        // z urządzeniami, zbiornik i filtry, wymiennik ciepła, komputer silnika, wiązki i przewody
        if has_fan {
            let rb = lerp_table(NAC_IN, 260.0) * (fan_r / 166.0) + 5.0;
            let bot = std::f32::consts::PI;
            let sp = |id: u32| id | (en::NACELLE << 16);
            let radial = |a: f32| Vec3::new(0.0, a.cos(), a.sin());
            let at = |x: f32, r: f32, da: f32| f.p(x, r, bot + da);
            let lab_at = |id: u32, x: f32, r: f32, da: f32| (id, at(x, r + 14.0, da));
            // skrzynka napędów: łuk wzdłuż obudowy z okrągłymi występami pod koła zębate
            let agb: Vec<Vec<Vec3>> = lin(-0.55, 0.55, 16).iter().map(|&da| vec![at(240.0, rb, da), at(300.0, rb, da), at(300.0, rb + 8.0, da), at(240.0, rb + 8.0, da)]).collect();
            m.add(&Piece::loft(&agb, true), Mat::metal(0x8d949c, 0.5), sp(40));
            for i in 0..7 {
                let da = -0.48 + i as f32 * 0.16;
                m.add(&Piece::cylinder(at(270.0, rb + 8.5, da), radial(bot + da), f.r(6.5), f.r(2.0), 20), Mat::metal(0x9aa1a9, 0.55), sp(40));
            }
            sub_labels.push(lab_at(40, 270.0, rb + 8.0, 0.0));
            // urządzenia na skrzynce (osie wzdłuż silnika)
            let dev = |m: &mut MeshBuilder, id: u32, da: f32, r: f32, x0: f32, x1: f32, mat: Mat| {
                let c = at((x0 + x1) / 2.0, rb + 9.0 + r, da);
                m.add(&Piece::cylinder(c, Vec3::X, f.r(r), f.r(x1 - x0), 24), mat, sp(id));
                let n = radial(bot + da);
                for x in [x0 + 4.0, x1 - 4.0] {
                    let foot = at(x, rb + 7.5, da);
                    m.add(&Piece::cylinder(foot + n*f.r(1.0),n,f.r(r*0.68),f.r(4.5),10),CASE,sp(id));
                    m.add(&Piece::cylinder(at(x, rb+9.0+r, da),Vec3::X,f.r(r+0.35),f.r(0.9),24),STEEL,sp(id));
                }
                // kołnierz mocowania do skrzynki
                m.add(&Piece::cylinder(at(x0 + 2.0, rb + 9.0 + r, da), Vec3::X, f.r(r * 1.15), f.r(2.0), 24), Mat::metal(0x6d747d, 0.5), sp(id));
            };
            dev(&mut m, 41, -0.42, 7.0, 238.0, 268.0, Mat::metal(0xa7adb5, 0.6));
            m.add(&Piece::sphere(at(236.0, rb + 16.0, -0.42), f.r(7.5), 10), Mat::metal(0xa7adb5, 0.6), sp(41));
            sub_labels.push(lab_at(41, 250.0, rb + 18.0, -0.42));
            dev(&mut m, 42, -0.14, 8.0, 272.0, 312.0, Mat::metal(0x7f8a96, 0.5));
            for k in 0..6 {
                let x = 276.0 + k as f32 * 6.0;
                m.add(&Piece::cylinder(at(x, rb + 17.0, -0.14), Vec3::X, f.r(8.7), f.r(1.2), 24), Mat::metal(0x6b7682, 0.5), sp(42));
            }
            if tf3 && cfg.bpr.is_none() {
                dev(&mut m, 42, -0.22, 8.0, 230.0, 268.0, Mat::metal(0x7f8a96, 0.5));
                dev(&mut m, 79, -0.05, 5.0, 242.0, 262.0, DARK);
                m.add(&Piece::cylinder(at(240.,rb+14.,-0.05), Vec3::X, f.r(3.2), f.r(5.), 16), STEEL, sp(79));
                sub_labels.push(lab_at(79, 250., rb+15., -0.05));
                dev(&mut m, 43, 0.17, 5.5, 243.0, 265.0, Mat::metal(0x5b7aa6, 0.5));
                for k in 0..6 {
                    m.add(&Piece::cylinder(at(233.0 + k as f32 * 6.0, rb + 17.0, -0.22),Vec3::X,f.r(8.7),f.r(1.2),24),DARK,sp(42));
                }
            }
            sub_labels.push(lab_at(42, 292.0, rb + 22.0, -0.14));
            dev(&mut m, 50, 0.13, 6.5, 272.0, 298.0, Mat::metal(0xb0a27a, 0.5));
            m.add_all(&Piece::cuboid(at(285.0, rb + 22.0, 0.13), Vec3::new(f.r(10.0), f.r(4.0), f.r(6.0))), Mat::metal(0xb0a27a, 0.5), sp(50));
            sub_labels.push(lab_at(50, 285.0, rb + 18.0, 0.13));
            dev(&mut m, 43, 0.32, 5.5, 243.0, 265.0, Mat::metal(0x5b7aa6, 0.5));
            sub_labels.push(lab_at(43, 254.0, rb + 14.0, 0.32));
            dev(&mut m, 45, 0.47, 4.5, 274.0, 292.0, Mat::metal(0x8a8f6a, 0.5));
            sub_labels.push(lab_at(45, 283.0, rb + 12.0, 0.47));
            m.add(&Piece::cylinder(at(236.0, rb + 5.0, 0.0), Vec3::X, f.r(5.5), f.r(10.0), 20), Mat::metal(0x4f5862, 0.5), sp(44));
            sub_labels.push(lab_at(44, 234.0, rb + 4.0, 0.0));
            // zbiornik oleju z okienkiem poziomu, filtry, wymiennik ciepła, wzbudnica
            m.add(&Piece::cylinder(at(212.0, rb + 9.0, 0.72), Vec3::X, f.r(8.0), f.r(26.0), 24), Mat::metal(0x9aa5b0, 0.55), sp(46));
            m.add(&Piece::sphere(at(199.0, rb + 9.0, 0.72), f.r(8.0), 10), Mat::metal(0x9aa5b0, 0.55), sp(46));
            m.add(&Piece::sphere(at(225.0, rb + 9.0, 0.72), f.r(8.0), 10), Mat::metal(0x9aa5b0, 0.55), sp(46));
            m.add_all(&Piece::cuboid(at(212.0, rb + 9.0, 0.72) + radial(bot + 0.72) * f.r(0.5) + Vec3::new(0.0, 0.0, 0.0) + Vec3::new(0.0, 0.0, 0.0), Vec3::new(f.r(8.0), f.r(8.4), f.r(1.4))), Mat::new(0xe0b43a, 0.7), sp(46));
            sub_labels.push(lab_at(46, 212.0, rb + 12.0, 0.72));
            for (id, da, col) in [(47u32, 0.62f32, 0xc9ced4u32), (49, -0.62, 0xd6c27a)] {
                m.add(&Piece::cylinder(at(316.0, rb + 12.0, da), radial(bot + da), f.r(4.5), f.r(14.0), 18), Mat::metal(col, 0.55), sp(id));
                sub_labels.push(lab_at(id, 316.0, rb + 16.0, da));
            }
            let fcoc: Vec<Piece> = Piece::cuboid(at(268.0, rb + 9.0, -0.78), Vec3::new(f.r(18.0), f.r(5.0), f.r(6.0)));
            m.add_all(&fcoc, Mat::metal(0x8c7a64, 0.5), sp(48));
            for k in 0..8 {
                let x = 253.0 + k as f32 * 4.3;
                m.add(&Piece::cylinder(at(x, rb + 9.0, -0.78), Vec3::X, f.r(6.5), f.r(1.0), 16), Mat::metal(0x7a6a56, 0.5), sp(48));
            }
            sub_labels.push(lab_at(48, 268.0, rb + 12.0, -0.78));
            m.add_all(&Piece::cuboid(at(322.0, rb + 8.0, -0.92), Vec3::new(f.r(6.0), f.r(4.0), f.r(5.0))), Mat::metal(0x5d6670, 0.5), sp(56));
            sub_labels.push(lab_at(56, 322.0, rb + 10.0, -0.92));
            // komputer silnika z wtyczkami, wiązki biegnące po obudowie
            let eec_a = -1.15f32;
            m.add_all(&Piece::cuboid(at(240.0, rb + 8.0, eec_a), Vec3::new(f.r(16.0), f.r(6.0), f.r(11.0))), Mat::new(0x334155, 0.45), sp(51));
            for k in 0..3 {
                m.add(&Piece::cylinder(at(226.0 + k as f32 * 9.0, rb + 15.0, eec_a), radial(bot + eec_a), f.r(2.4), f.r(4.0), 12), Mat::metal(0xc9a227, 0.6), sp(51));
            }
            sub_labels.push(lab_at(51, 240.0, rb + 12.0, eec_a));
            for (r_off, end) in [(6.0f32, -0.5f32), (8.0, 0.5)] {
                let path: Vec<Vec3> = lin(0.0, 1.0, 24).iter().map(|&u| at(230.0 + 30.0 * u, rb + r_off + 4.0 * (u * std::f32::consts::PI).sin(), eec_a + (end - eec_a) * u)).collect();
                for w in path.windows(2) {
                    m.add(&Piece::tube(w[0], w[1], f.r(1.4), 6), Mat::new(0x2a2e34, 0.3), sp(52));
                }
            }
            sub_labels.push(lab_at(52, 245.0, rb + 9.0, -0.8));
            // wał promieniowy od rdzenia do skrzynki
            m.add(&Piece::tube(f.p(282.0, 80.0, bot), f.p(282.0, rb, bot), f.r(3.0), 10), STEEL, sp(53));
            sub_labels.push((53, f.p(282.0, 120.0, bot + 0.18)));
            // przewód powietrza rozruchowego z zaworem (od pylonu po boku obudowy do rozrusznika)
            let duct: Vec<Vec3> = lin(0.0, 1.0, 30).iter().map(|&u| at(330.0 - 80.0 * u * u, rb + 14.0 + 6.0 * (1.0 - u), -1.9 + 1.48 * u)).collect();
            for w in duct.windows(2) {
                m.add(&Piece::tube(w[0], w[1], f.r(3.4), 10), Mat::metal(0xb3bac2, 0.6), sp(54));
            }
            sub_labels.push(lab_at(54, 300.0, rb + 18.0, -1.45));
            m.add(&Piece::cylinder(duct[18], (duct[19] - duct[17]).normalize(), f.r(5.5), f.r(6.0), 16), Mat::metal(0x6d747d, 0.5), sp(55));
            sub_labels.push((55, duct[18] + Vec3::new(0.0, -f.r(14.0), 0.0)));

            // ---- osprzęt rdzenia, gondoli i zawieszenia
            let fr = fan_r / 166.0;
            if tf3 && cfg.bpr.is_none() {
                accessories::equipment(&mut m, &f, rb, fr);
                accessories::core_mounts(&mut m, &f);
            }
            let n_out = |x: f32| if x <= 600.0 { lerp_table(NAC_OUT, x) * fr } else { lerp_table(NAC_OUT, 600.0) * fr - (x - 600.0) * 0.25 };
            let n_in = |x: f32| if x <= 600.0 { lerp_table(NAC_IN, x) * fr } else { lerp_table(NAC_IN, 600.0) * fr - (x - 600.0) * 0.27 };
            let case_r = |x: f32| lerp_table(CORE_OUT, x) + 2.8;
            let cowl_r = |x: f32| lerp_table(COWL, x);
            let cid = |id: u32| id | (en::CASING << 16);
            let tube_path = |m: &mut MeshBuilder, pts: &[Vec3], r: f32, mat: Mat, id: u32| {
                for w in pts.windows(2) {
                    m.add(&Piece::tube(w[0], w[1], f.r(r), 8), mat, id);
                }
            };
            let ring_at = |x: f32, r: f32, a0: f32, a1: f32, n: usize| -> Vec<Vec3> { lin(a0, a1, n).iter().map(|&a| f.p(x, r, a)).collect() };
            let tau = std::f32::consts::TAU;
            // mocowanie przednie: ucho na obudowie pośredniej z dwoma sworzniami, w górnym rozwidleniu kanału
            let fm = cowl_r(284.0);
            m.add_all(&Piece::cuboid(f.p(284.0, fm + 5.0, 0.0), Vec3::new(f.r(13.0), f.r(5.0), f.r(4.5))), Mat::metal(0x8d949c, 0.5), cid(57));
            for dx in [-7.0f32, 7.0] {
                m.add(&Piece::cylinder(f.p(284.0 + dx, fm + 7.0, 0.0), Vec3::Z, f.r(2.2), f.r(11.0), 12), STEEL, cid(57));
            }
            m.add_all(&Piece::cuboid(f.p(284.0, fm + 13.0, 0.0), Vec3::new(f.r(16.0), f.r(3.0), f.r(3.8))), Mat::metal(0x7a828c, 0.5), cid(57));
            sub_labels.push((57, f.p(284.0, fm + 30.0, 0.25)));
            // mocowanie tylne na tylnej ramie turbiny i dwa cięgna ciągu od obudowy pośredniej
            let rm = cowl_r(705.0);
            m.add_all(&Piece::cuboid(f.p(705.0, rm + 9.0, 0.0), Vec3::new(f.r(10.0), f.r(9.0), f.r(6.0))), Mat::metal(0x8d949c, 0.5), cid(58));
            m.add(&Piece::cylinder(f.p(705.0, rm + 14.0, 0.0), Vec3::Z, f.r(2.4), f.r(14.0), 12), STEEL, cid(58));
            for s in [-1.0f32, 1.0] {
                m.add(&Piece::tube(f.p(300.0, cowl_r(300.0) + 2.5, s * 0.07), f.p(696.0, rm + 6.0, s * 0.07), f.r(1.8), 10), STEEL, cid(58));
                for x in [300.0f32, 696.0] {
                    let r = if x < 500.0 { cowl_r(300.0) + 2.5 } else { rm + 6.0 };
                    m.add(&Piece::sphere(f.p(x, r, s * 0.07), f.r(2.8), 8), Mat::metal(0x7a828c, 0.5), cid(58));
                }
            }
            sub_labels.push((58, f.p(640.0, rm + 32.0, 0.3)));
            // kierownice przestawne: pierścienie wokół obudowy sprężarki WP, dźwigienki i siłownik
            let vsv_x = [292.0f32, 305.0, 318.0];
            for x in vsv_x {
                let r = case_r(x);
                m.add(&rev(&f,&[(x-3.5,r-2.0),(x-3.5,r+0.3),(x-1.5,r+0.3),(x-1.5,r-2.0)],72),DARK,cid(59));
            }
            for &x in &vsv_x {
                let r = case_r(x) + 3.0;
                tube_path(&mut m, &ring_at(x, r, 0.0, tau, 49), 1.2, Mat::metal(0xa7adb5, 0.6), cid(59));
                for k in 0..24 {
                    let a = k as f32 / 24.0 * tau;
                    m.add(&Piece::tube(f.p(x - 2.5, case_r(x), a), f.p(x, r, a + 0.04), f.r(0.5), 4), STEEL, cid(59));
                }
            }
            let va = 1.05f32;
            let vr = case_r(305.0) + 8.0;
            m.add(&Piece::cylinder(f.p(318.0, vr, va), Vec3::X, f.r(3.0), f.r(30.0), 14), Mat::metal(0x5b7aa6, 0.5), cid(59));
            m.add(&Piece::tube(f.p(296.0, vr, va), f.p(318.0, vr, va), f.r(1.2), 8), STEEL, cid(59));
            for &x in &vsv_x {
                m.add(&Piece::tube(f.p(x, case_r(x) + 3.0, va), f.p(x, vr, va), f.r(0.9), 6), STEEL, cid(59));
            }
            sub_labels.push((59, f.p(305.0, vr + 6.0, va)));
            // zawory upustowe na kolektorach i przewód upustu w górnym rozwidleniu do pylonu
            for (x, a) in [(330.0f32, 0.9f32), (330.0, -0.9), (395.0, 2.2), (395.0, -2.2)] {
                let r0 = case_r(x) + 0.2;
                let r1 = cowl_r(x) - 4.0;
                m.add(&Piece::tube(f.p(x, r0, a), f.p(x, r1, a), f.r(2.2), 10), Mat::metal(0x9c6b43, 0.5), cid(60));
                m.add(&Piece::cylinder(f.p(x, (r0 + r1) / 2.0, a), radial(a), f.r(4.2), f.r(6.0), 14), Mat::metal(0x6d747d, 0.5), cid(60));
            }
            let bleed: Vec<Vec3> = [(395.0f32, cowl_r(395.0) - 3.0), (398.0, cowl_r(398.0) + 6.0), (404.0, n_in(404.0) - 6.0), (410.0, n_out(410.0) + 12.0)].iter().map(|&(x, r)| f.p(x, r, 0.0)).collect();
            tube_path(&mut m, &bleed, 3.4, Mat::metal(0xb3bac2, 0.6), cid(60));
            sub_labels.push((60, f.p(380.0, cowl_r(380.0) + 14.0, 0.9)));
            // kolektor paliwa wokół komory spalania i krótkie przewody do 20 wtryskiwaczy, dopływ od regulatora
            let fm_r = 78.0 + 40.0 * cx;
            let fm_x = 444.0 - 24.0 * cx;
            let fid = 62 | (en::COMB << 16);
            tube_path(&mut m, &ring_at(fm_x, fm_r, 0.0, tau, injectors * 4), 1.4, Mat::metal(0xc9a227, 0.55), fid);
            for k in 0..injectors {
                let a = k as f32 / injectors as f32 * tau;
                tube_path(&mut m, &[f.p(fm_x, fm_r, a), f.p(fm_x + 5.0, fm_r, a), f.p(fm_x + 5.0, fm_r - 3.5, a)], 0.7, Mat::metal(0xc9a227, 0.55), fid);
            }
            let feed: Vec<Vec3> = [(fm_x, fm_r, bot), (410.0, cowl_r(410.0) + 1.0, bot), (360.0, cowl_r(360.0) + 4.0, bot + 0.02), (300.0, n_in(300.0) - 10.0, bot + 0.06), (290.0, rb + 18.0, bot + 0.13)].iter().map(|&(x, r, a)| f.p(x, r, a)).collect();
            tube_path(&mut m, &feed, 1.6, Mat::metal(0xc9a227, 0.55), fid);
            sub_labels.push((62, f.p(fm_x, fm_r + 3.0, 0.6)));
            // czujniki temperatury spalin: wieniec sond za turbiną WP z wiązką
            let tg = 602.0f32;
            let tr = case_r(tg);
            for k in 0..12 {
                let a = (k as f32 + 0.5) / 12.0 * tau;
                m.add(&Piece::tube(f.p(tg, lerp_table(CORE_OUT, tg) - 6.0, a), f.p(tg, tr + 5.0, a), f.r(0.9), 6), Mat::metal(0x9aa2ac, 0.6), cid(63));
                m.add(&Piece::cylinder(f.p(tg, tr + 4.0, a), radial(a), f.r(2.0), f.r(3.0), 10), Mat::metal(0x6d747d, 0.5), cid(63));
            }
            tube_path(&mut m, &ring_at(tg + 3.0, tr + 6.5, 0.0, tau, 49), 0.9, Mat::new(0x2a2e34, 0.3), cid(63));
            sub_labels.push((63, f.p(tg, tr + 16.0, 0.75)));
            // czujnik obrotów wentylatora i czujnik drgań na obudowie wentylatora
            let fc = |x: f32| lerp_table(NAC_IN, x) * fr + 3.0;
            m.add(&Piece::cylinder(f.p(172.0, fc(172.0) + 3.0, 0.55), radial(0.55), f.r(2.6), f.r(7.0), 12), Mat::metal(0x6d747d, 0.5), sp(64));
            m.add_all(&Piece::cuboid(f.p(228.0, fc(228.0) + 3.0, -0.55), Vec3::new(f.r(3.5), f.r(3.0), f.r(3.5))), Mat::metal(0x5b7aa6, 0.5), sp(64));
            tube_path(&mut m, &[f.p(172.0, fc(172.0) + 6.0, 0.55), f.p(200.0, fc(200.0) + 7.0, 0.2), f.p(228.0, fc(228.0) + 6.0, -0.55)], 0.8, Mat::new(0x2a2e34, 0.3), sp(64));
            sub_labels.push((64, f.p(200.0, fc(200.0) + 22.0, 0.55)));
            // odladzanie wlotu: rura z otworkami wewnątrz krawędzi wlotu, dopływ wzdłuż gondoli, kratka wylotowa na dole
            let ice_id = 65 | (en::INLET << 16);
            let lr = (n_out(70.0) + n_in(70.0)) / 2.0;
            tube_path(&mut m, &ring_at(72.0, lr, 0.0, tau, 73), 1.3, Mat::metal(0xb3bac2, 0.6), ice_id);
            let supply: Vec<Vec3> = lin(0.0, 1.0, 10).iter().map(|&u| {
                let x = 74.0 + 100.0 * u;
                f.p(x, (n_out(x) + n_in(x)) / 2.0, 0.35)
            }).collect();
            tube_path(&mut m, &supply, 1.6, Mat::metal(0xb3bac2, 0.6), ice_id);
            for k in 0..7 {
                let x = 112.0 + k as f32 * 5.0;
                m.add(&Piece::tube(f.p(x, n_out(x) + 0.4, bot + 0.55), f.p(x, n_out(x) + 0.4, bot + 0.72), f.r(1.0), 4), Mat::new(0x2a2e34, 0.4), ice_id);
            }
            sub_labels.push((65, f.p(80.0, lr + 18.0, 0.6)));
            // pokrywy wentylatora: zawiasy u góry przy pylonie, zatrzaski z rączkami na dole, szew pokryw
            for x in [200.0f32, 255.0, 310.0, 355.0] {
                for s in [-1.0f32, 1.0] {
                    m.add(&Piece::cylinder(f.p(x, n_out(x) + 1.0, s * 0.2), Vec3::X, f.r(2.0), f.r(9.0), 10), Mat::metal(0x9aa2ac, 0.6), sp(68) | F_SKIN);
                }
            }
            for x in [220.0f32, 275.0, 330.0] {
                m.add_all(&Piece::cuboid(f.p(x, n_out(x) + 0.6, bot), Vec3::new(f.r(9.0), f.r(0.8), f.r(3.2))), Mat::new(0x2a2e34, 0.4), sp(68) | F_SKIN);
                m.add_all(&Piece::cuboid(f.p(x + 3.0, n_out(x) + 1.3, bot), Vec3::new(f.r(4.5), f.r(0.6), f.r(1.4))), Mat::new(0xd23c2c, 0.5), sp(68) | F_SKIN);
            }
            let seam: Vec<Vec3> = lin(178.0, 364.0, 12).iter().map(|&x| f.p(x, n_out(x) + 0.25, bot + 0.035)).collect();
            tube_path(&mut m, &seam, 0.35, Mat::new(0x3a3f46, 0.3), sp(68) | F_SKIN);
            sub_labels.push((68, f.p(275.0, n_out(275.0) + 14.0, bot + 0.3)));
            // wykrywanie pożaru: pętle czujników wokół obudowy wentylatora i wzdłuż przedziału rdzenia
            let fire = Mat::new(0xd9822b, 0.45);
            for x in [226.0f32, 330.0] {
                tube_path(&mut m, &ring_at(x, fc(x) + 1.5, bot - 1.3, bot + 1.3, 27), 0.6, fire, sp(69));
            }
            for s in [-1.0f32, 1.0] {
                let run: Vec<Vec3> = lin(300.0, 640.0, 14).iter().map(|&x| f.p(x, cowl_r(x) - 4.0, bot + s * 1.25)).collect();
                tube_path(&mut m, &run, 0.6, fire, cid(69));
            }
            sub_labels.push((69, f.p(500.0, cowl_r(500.0) + 10.0, bot - 1.25)));
            // maszt odpływowy pod gondolą (opływowa płetewka skośnie do tyłu)
            let dm = n_out(352.0);
            m.add(&Piece::tube(f.p(346.0, dm - 1.0, bot), f.p(358.0, dm + 13.0, bot), f.r(2.2), 10), PAINT, sp(70));
            m.add(&Piece::sphere(f.p(358.0, dm + 13.0, bot), f.r(2.2), 8), PAINT, sp(70));
            sub_labels.push((70, f.p(352.0, dm + 24.0, bot)));
            // przewody odpływowe: od uszczelek wałków urządzeń do masztu (zbierają przecieki)
            let drain = Mat::new(0x6b7280, 0.4);
            let mast = f.p(347.0, dm - 1.5, bot);
            for (x, da) in [(268.0f32, -0.42f32), (312.0, -0.14), (298.0, 0.13), (265.0, 0.32)] {
                let a = at(x, rb + 9.0, da);
                let mid = at(336.0, rb + 3.0, da * 0.3);
                tube_path(&mut m, &[a, a.lerp(mid, 0.5) + Vec3::new(0.0, -f.r(1.5), 0.0), mid, mast], 0.5, drain, sp(78));
            }
            sub_labels.push((78, at(330.0, rb + 10.0, 0.25)));
            // przewody hydrauliczne: z pompy hydraulicznej po obudowie wentylatora (strona kadłuba) do pylonu
            let hyd = Mat::metal(0x9aa6b4, 0.65);
            for (k, (dx, dr)) in [(0.0f32, 0.0f32), (5.0, 2.5)].into_iter().enumerate() {
                let r = rb + 5.0 + dr;
                let mut path = vec![at(260.0 + dx, rb + 14.5, 0.32)];
                path.extend(lin(bot + 0.42, tau - 0.12, 14).iter().map(|&a| f.p(306.0 + dx + 22.0 * ((a - bot) / bot), r, a)));
                path.push(f.p(330.0 + dx, n_out(330.0 + dx) + 8.0, 0.0));
                tube_path(&mut m, &path, if k == 0 { 1.5 } else { 1.9 }, hyd, sp(76));
            }
            sub_labels.push((76, f.p(318.0, rb + 20.0, bot + 0.9)));
            // przewód paliwa z pylonu do pompy i regulatora (ta sama strona, przed przewodami hydraulicznymi)
            let fuel_m = Mat::metal(0xc9a227, 0.55);
            let mut fpath = vec![f.p(292.0, n_out(292.0) + 8.0, 0.0)];
            fpath.extend(lin(tau - 0.1, bot + 0.2, 14).iter().map(|&a| f.p(258.0 + 30.0 * ((a - bot) / bot), rb + 3.5, a)));
            fpath.push(at(285.0, rb + 20.0, 0.13));
            tube_path(&mut m, &fpath, 2.0, fuel_m, sp(77));
            sub_labels.push((77, f.p(272.0, rb + 18.0, bot + 1.3)));
            // otwory endoskopowe: zakorkowane króćce na obudowie rdzenia (sprężarki i turbiny)
            for (x, a) in [(300.0f32, 1.9f32), (335.0, 2.0), (372.0, 1.9), (470.0, 2.05), (540.0, 1.95), (585.0, 2.0)] {
                let r0 = case_r(x);
                accessories::saddle(&mut m, &f, x, a, 2.6, cid(75));
                m.add(&Piece::tube(f.p(x, r0 - 1.0, a), f.p(x, r0 + 3.5, a), f.r(1.6), 10), Mat::metal(0x8d949c, 0.55), cid(75));
                m.add(&Piece::cylinder(f.p(x, r0 + 4.3, a), radial(a), f.r(2.3), f.r(1.6), 6), Mat::metal(0xb8bec6, 0.6), cid(75));
            }
            sub_labels.push((75, f.p(470.0, case_r(470.0) + 14.0, 2.05)));
            // drzwiczki serwisowe zbiornika oleju w pokrywie wentylatora (nad okienkiem zbiornika)
            let door: Vec<Vec3> = [(200.0f32, -0.07f32), (226.0, -0.07), (226.0, 0.07), (200.0, 0.07), (200.0, -0.07)]
                .iter()
                .flat_map(|&(x, d)| [(x, d)])
                .map(|(x, d)| at(x, n_out(x) + 0.35, 0.72 + d))
                .collect();
            tube_path(&mut m, &door, 0.35, Mat::new(0x3a3f46, 0.3), sp(73) | F_SKIN);
            m.add_all(&Piece::cuboid(at(222.0, n_out(222.0) + 0.6, 0.72), Vec3::new(f.r(2.5), f.r(0.6), f.r(1.2))), Mat::new(0x2a2e34, 0.4), sp(73) | F_SKIN);
            sub_labels.push((73, at(213.0, n_out(213.0) + 14.0, 0.72)));
            // płetwa gondoli po stronie kadłuba: cienka płyta na górze osłony – wir z niej opływa skrzydło
            // przy dużym kącie natarcia (lepsze przyleganie strugi za silnikiem)
            let sa = -0.95f32;
            let strake: Vec<Vec<Vec3>> = lin(176.0, 272.0, 16)
                .iter()
                .map(|&x| {
                    let u = (x - 176.0) / 96.0;
                    let h = 26.0 * (u / 0.45).min(1.0).powf(0.7) * (1.0 - ((u - 0.85) / 0.15).max(0.0)).max(0.04);
                    let r = n_out(x) - 0.5;
                    let dt = 0.8 / r;
                    vec![f.p(x, r, sa - dt), f.p(x, r + h, sa - dt * 0.5), f.p(x, r + h, sa + dt * 0.5), f.p(x, r, sa + dt)]
                })
                .collect();
            m.add(&Piece::loft(&strake, true), PAINT, sp(72) | F_SKIN);
            sub_labels.push((72, f.p(240.0, n_out(240.0) + 34.0, sa)));
            // rewers kaskadowy: siłowniki między nieruchomą gondolą a osłoną i drzwi blokujące kanał
            if cfg.reverser == Reverser::Cascade && !cfg.mixed() {
                for k in 0..6 {
                    let a = 0.55 + k as f32 / 6.0 * (tau - 1.1);
                    let r = (n_out(330.0) + n_in(330.0)) / 2.0;
                    m.add(&Piece::tube(f.p(286.0, r, a), f.p(370.0, r, a), f.r(2.6), 10), Mat::metal(0x7a828c, 0.5), sp(66) | F_SKIN);
                    m.add(&Piece::tube(f.p(288.0, r, a), f.p(400.0, r, a), f.r(1.2), 8), STEEL, 66 | F_SKIN | (en::SLEEVE << 16));
                }
                sub_labels.push((66, f.p(330.0, (n_out(330.0) + n_in(330.0)) / 2.0 + 20.0, 0.55)));
                for (i, &nd) in en::BLOCKER.iter().enumerate() {
                    let ac = (i as f32 + 0.5) / 8.0 * tau;
                    let half = tau / 16.0 - 0.025;
                    let us = lin(BLOCK_X.0, BLOCK_X.1, 6);
                    let vs = lin(ac - half, ac + half, 8);
                    let door = Piece::grid(&us, &vs, |x, a| f.p(x, n_in(x) - 0.8, a), None);
                    m.add(&door, LINER, 67 | F_SKIN | (nd << 16));
                    let back = Piece::grid(&us, &vs, |x, a| f.p(x, n_in(x) - 2.2, a), None);
                    m.add(&back, CASE, 67 | F_SKIN | (nd << 16));
                    // cięgło do osłony rdzenia (krótki odcinek przy drzwiach)
                    m.add(&Piece::tube(f.p(BLOCK_X.1 - 6.0, n_in(BLOCK_X.1) - 2.0, ac), f.p(BLOCK_X.1 - 14.0, n_in(BLOCK_X.1) - 8.0, ac), f.r(0.9), 6), STEEL, 67 | F_SKIN | (nd << 16));
                }
                sub_labels.push((67, f.p(405.0, n_in(405.0) - 14.0, 0.75)));
            }
            labels.push((EPart::Acc.id(), at(270.0, rb + 40.0, 0.0)));
        }

        // pylon i wycinek skrzydła
        if (cfg.wing || cfg.pylon) && has_fan {
            let top_r = lerp_table(NAC_OUT, 220.0) * (fan_r / 166.0);
            // na samolocie górna krawędź pylonu chowa się w skrzydle
            let lift = if cfg.wing { 75.0 } else { 100.0 };
            // na samolocie silnik wisi daleko przed skrzydłem – pylon ciągnie się dalej do tyłu, pod skrzydło
            let x_end = if cfg.wing { 760.0 } else { 960.0 };
            let xs = lin(150.0, x_end, 30);
            let rows: Vec<Vec<Vec3>> = xs.iter().map(|&x| {
                let bot = if x <= 600.0 { lerp_table(NAC_OUT, x) * (fan_r / 166.0) - 6.0 } else { lerp_table(COWL, x.min(765.0)) + 20.0 };
                // przód pylonu: skośna owiewka wznosząca się od grzbietu gondoli do skrzydła
                let nac_top = lerp_table(NAC_OUT, x.min(600.0)) * (fan_r / 166.0);
                let top = nac_top + (top_r + lift - nac_top) * smooth(150.0, 360.0, x).max(0.08);
                let wf = smooth(150.0, 300.0, x) * (1.0 - 0.6 * smooth(x_end - 70.0, x_end, x));
                let hw = 4.0 + 16.0 * wf;
                let (yc, hh) = ((top + bot) / 2.0, (top - bot) / 2.0);
                (0..20).map(|k| {
                    let a = k as f32 / 20.0 * std::f32::consts::TAU;
                    let y = yc + hh * a.cos().signum() * a.cos().abs().powf(1.0 / 3.0);
                    let z = hw * a.sin().signum() * a.sin().abs().powf(1.0 / 3.0);
                    Vec3::new(f.x(x), f.r(y), f.r(z))
                }).collect()
            }).collect();
            m.add(&Piece::loft(&rows, true), PAINT, node_part(EPart::Pylon, en::NACELLE, 0));
            labels.push((EPart::Pylon.id(), Vec3::new(f.x(420.0), f.r(top_r + 40.0), f.r(18.0))));
            // osłona cieplna pod tylną częścią pylonu (nad strumieniem spalin) i kratka wylotu chłodnicy upustu
            // Próbkowanie tych samych przekrojów co poszycie, również po zmianie średnicy silnika.
            let skin = |x: f32, j: usize| {
                let i = xs.partition_point(|&v| v < x).clamp(1, xs.len() - 1);
                rows[i - 1][j].lerp(rows[i][j], (x - xs[i - 1]) / (xs[i] - xs[i - 1]))
            };
            let py = node_part(EPart::Pylon, en::NACELLE, 0);
            let shield = 71 | (en::NACELLE << 16);
            let vent = 61 | (en::NACELLE << 16);
            let seam = Mat::new(0x69717b, 0.30);
            let stations = crate::geom::refine(&xs, 10.0);
            for j in [3, 7] {
                let path: Vec<_> = stations.iter().map(|&x| skin(x, j) + Vec3::Z * 0.002).collect();
                for w in path.windows(2) {
                    m.add_sym(&Piece::tube(w[0], w[1], 0.003, 5), seam, py);
                }
            }
            for x in [282.0, 363.0, 478.0, 574.0, 654.0, 740.0, 825.0, 895.0] {
                if x >= x_end - 10.0 { continue; }
                for j in 1..9 {
                    let a = skin(x, j) + Vec3::Z * 0.002;
                    let b = skin(x, j + 1) + Vec3::Z * 0.002;
                    m.add_sym(&Piece::tube(a, b, 0.004, 6), seam, py);
                    m.add_sym(&Piece::cylinder(a + Vec3::X * 0.022, Vec3::Z, 0.006, 0.006, 8), STEEL, py);
                }
            }
            // Wylot z ramką, głębokim ciemnym tłem i skośnymi żaluzjami.
            let grille = |x, v, offset| skin(x, 5).lerp(skin(x, 6), v) + Vec3::Z * offset;
            for (lo, hi, h, lift, mat) in [(388.0, 451.0, 0.62, 0.005, STEEL), (390.0, 449.0, 0.56, 0.009, DARK)] {
                let face = Piece::grid(&lin(lo, hi, 16), &[0.0, h], |x, v| grille(x, v, lift), None);
                m.add_sym(&face, mat, vent);
            }
            for i in 0..9 {
                let x = 391.0 + 6.5 * i as f32;
                let blade = Piece::grid(&[0.0, 1.0], &[0.015, 0.55], |u,v| grille(x + 3.4*u, v, 0.012+0.017*u), None);
                m.add_sym(&blade, STEEL, vent);
            }
            let mut edges = vec![612.0, 686.0, 749.0];
            if x_end > 800.0 { edges.extend([826.0, 891.0, x_end - 15.0]); }
            for (i, pair) in edges.windows(2).enumerate() {
                let a = pair[0] + 0.45;
                let b = pair[1] - 0.45;
                let cut = crate::geom::refine(&xs.iter().copied().filter(|&x| x>a && x<b).chain([a,b]).collect::<Vec<_>>(), 12.0);
                let sheet = Piece::grid(&cut, &lin(7.0, 10.0, 3), |x, j| {
                    let q = skin(x, j as usize);
                    q + Vec3::new(0.0,-0.006,0.005 * (10.0-j).min(1.0))
                }, None);
                let color = [0x9c9488,0x92867c,0x8c8587,0x797e89,0x797977][i];
                m.add_sym(&sheet, Mat::metal(color, 0.56).finish(crate::geom::Finish::Brushed), shield);
                for x in [a+3.0,b-3.0] {
                    m.add_sym(&Piece::cylinder(skin(x,8) + Vec3::new(0.0,-0.006,0.008), Vec3::Z, 0.009,0.008,8), STEEL,shield);
                }
            }
            sub_labels.push((71, skin(690.0, 8)));
            sub_labels.push((61, grille(418.0, 0.27, 0.03)));
            if cfg.wing {
                // skrzydło: profil wyciągnięty w poprzek (z), skos krawędzi natarcia
                let y0 = f.r(top_r + 70.0);
                let span = lin(-4.5, 5.5, 10);
                let chord = 6.2;
                let ss: Vec<f32> = lin(0.0, 1.0, 30).iter().map(|&u| (1.0 - (u * std::f32::consts::PI).cos()) / 2.0).collect();
                let rows: Vec<Vec<Vec3>> = span.iter().map(|&z| {
                    let xle = f.x(330.0) + z * 0.55;
                    let c = chord - z * 0.12;
                    let t = 0.11;
                    let mut ring: Vec<Vec3> = ss.iter().rev().map(|&s| {
                        let yt = 5.0 * t * (0.2969 * s.sqrt() - 0.126 * s - 0.3516 * s * s + 0.2843 * s.powi(3) - 0.1036 * s.powi(4));
                        Vec3::new(xle + s * c, y0 + (yt * 0.92 + 0.02 * (s * std::f32::consts::PI).sin()) * c, z)
                    }).collect();
                    ring.extend(ss.iter().skip(1).take(ss.len() - 2).map(|&s| {
                        let yt = 5.0 * t * (0.2969 * s.sqrt() - 0.126 * s - 0.3516 * s * s + 0.2843 * s.powi(3) - 0.1036 * s.powi(4));
                        Vec3::new(xle + s * c, y0 - yt * 1.08 * c + 0.02 * (s * std::f32::consts::PI).sin() * c, z)
                    }));
                    ring
                }).collect();
                m.add(&Piece::loft(&rows, true), Mat::new(0xd3d8de, 0.45), node_part(EPart::Wing, en::NACELLE, 0));
                labels.push((EPart::Wing.id(), Vec3::new(f.x(330.0) + 2.5, y0 + 0.9, 3.0)));
            }
        }

        Engine { cfg, mesh: m, labels, sub_labels, fan_r_m: f.r(fan_r.max(80.0)) }
    }

    /// Silnik wojskowy: mały wentylator, wąski kanał obejściowy, mieszalnik i dopalacz z dyszą.
    fn build_military(cfg: EngineCfg) -> Self {
        let f = Frame { k: cfg.k() };
        let mut m = MeshBuilder::default();
        let seg = 64;
        let th_l = 0.75f32;
        let mut labels = Vec::new();
        let sub_labels: Vec<(u32, Vec3)> = Vec::new();
        // obudowa (kadłub silnika) od wlotu do końca dopalacza
        let casing: Vec<(f32, f32)> = vec![(120.0, 92.0), (140.0, 96.0), (300.0, 98.0), (600.0, 98.0), (740.0, 96.0), (1000.0, 94.0), (1060.0, 90.0)];
        m.add(&rev(&f, &casing, seg), DARK, node_part(EPart::Bypass, en::NACELLE, F_SKIN));
        labels.push((EPart::Bypass.id(), f.p(400.0, 112.0, th_l)));
        m.add(&rev(&f, SPINNER, 32), STEEL, node_part(EPart::Fan, en::FAN, 0));
        for s in 0..3 {
            let x = 160.0 + s as f32 * 18.0;
            for (j, b) in blade_ring(&f, x, 38.0, 88.0, 12.0, 28, 0.8, 0.0).into_iter().enumerate() {
                m.add(&b, if j == 0 { BRIGHT } else { TITAN }, node_part(EPart::Fan, en::FAN, 0));
            }
            m.add_all(&blade_ring(&f, x + 9.0, 38.0, 88.0, 8.0, 34, -0.6, 0.0), STATOR, node_part(EPart::Fan, en::FAN_ST, 0));
        }
        labels.push((EPart::Fan.id(), f.p(170.0, 70.0, th_l)));
        let cowl: Vec<(f32, f32)> = vec![(215.0, 80.0), (300.0, 84.0), (600.0, 84.0), (700.0, 80.0), (740.0, 76.0)];
        m.add(&rev(&f, &cowl, seg), CASE, node_part(EPart::Bypass, en::CASING, F_SKIN));
        let core_wall: Vec<(f32, f32)> = CORE_OUT.iter().map(|&(x, r)| (x, r + 1.0)).collect();
        m.add(&rev(&f, &core_wall, seg), DUCT, node_part(EPart::Hpc, en::CASING, F_SKIN));
        m.add(&rev(&f, CORE_IN, 48), DARK, node_part(EPart::Shafts, en::SHAFT_HP, 0));
        let pitch = (SPAN_HPC.1 - 230.0) / 8.0;
        for i in 0..8 {
            let x = 230.0 + i as f32 * pitch;
            let (r0, r1) = (lerp_table(CORE_IN, x) + 1.0, lerp_table(CORE_OUT, x) - 1.0);
            for (j, b) in blade_ring(&f, x, r0, r1, pitch * 0.38, 60, 0.75, 0.0).into_iter().enumerate() {
                m.add(&b, if j == 0 { BRIGHT } else { TITAN }, node_part(EPart::Hpc, en::HPC, 0));
            }
            m.add_all(&blade_ring(&f, x + pitch * 0.5, r0, r1, pitch * 0.3, 70, -0.55, 0.0), STATOR, node_part(EPart::Hpc, en::HPC_ST, 0));
        }
        labels.push((EPart::Hpc.id(), f.p(340.0, 62.0, th_l)));
        m.add(&rev(&f, &[(452.0, 46.0), (458.0, 38.0), (530.0, 40.0), (538.0, 50.0), (530.0, 62.0), (458.0, 62.0)], 48), COMBUSTOR, node_part(EPart::Comb, en::COMB, 0));
        labels.push((EPart::Comb.id(), f.p(495.0, 58.0, th_l)));
        for (span, part, rot) in [((548.0, 570.0), EPart::Hpt, en::HPT), ((585.0, 640.0), EPart::Lpt, en::LPT)] {
            let n = if part == EPart::Hpt { 1 } else { 2 };
            let p = (span.1 - span.0) / n as f32;
            for i in 0..n {
                let x = span.0 + i as f32 * p;
                let (r0, r1) = (lerp_table(CORE_IN, x) + 1.0, lerp_table(CORE_OUT, x) - 1.0);
                for (j, b) in blade_ring(&f, x + p * 0.5, r0, r1, p * 0.35, 70, 0.7, 0.0).into_iter().enumerate() {
                    m.add(&b, if j == 0 { BRIGHT } else { TURBINE }, node_part(part, rot, 0));
                }
            }
        }
        labels.push((EPart::Lpt.id(), f.p(610.0, 66.0, th_l)));
        // mieszalnik: płatki na końcu osłony rdzenia
        for k in 0..16 {
            let a = k as f32 / 16.0 * std::f32::consts::TAU;
            m.add(&Piece::tube(f.p(735.0, 72.0, a), f.p(770.0, if k % 2 == 0 { 86.0 } else { 52.0 }, a), f.r(4.0), 6), CASE, node_part(EPart::Ab, en::AB, 0));
        }
        // dopalacz: osłona termiczna, kolektory wtrysku, stabilizatory płomienia
        m.add(&rev(&f, &[(780.0, 86.0), (1000.0, 86.0)], seg), Mat::metal(0x8a6f4e, 0.4), node_part(EPart::Ab, en::AB, F_SKIN));
        for (x, r) in [(800.0f32, 40.0f32), (800.0, 66.0)] {
            m.add(&rev(&f, &[(x - 2.0, r - 1.0), (x - 2.0, r + 1.0), (x + 2.0, r + 1.0), (x + 2.0, r - 1.0)], 48), COPPER, node_part(EPart::Ab, en::AB, 0));
        }
        for (x, r) in [(830.0f32, 30.0f32), (830.0, 56.0), (830.0, 76.0)] {
            m.add(&rev(&f, &[(x - 6.0, r), (x + 4.0, r + 5.0), (x + 4.0, r - 5.0)], 48), STEEL, node_part(EPart::Ab, en::AB, 0));
        }
        // płomienie dopalacza: tuż za stabilizatorami (tam strumień zwalnia i wiruje), aż do dyszy
        for (rc, n, len, r) in [(56.0f32, 14usize, 260.0f32, 7.5f32), (30.0, 8, 230.0, 6.5)] {
            for k in 0..n {
                let a = (k as f32 + 0.5 * (rc < 40.0) as u8 as f32) / n as f32 * std::f32::consts::TAU;
                let (radial, tang) = (Vec3::new(0.0, a.cos(), a.sin()), Vec3::new(0.0, -a.sin(), a.cos()));
                for fp in flame(f.p(836.0, rc, a), Vec3::X, radial, tang, f.r(len), f.r(r), k as f32 * 0.173 + rc * 0.01) {
                    m.add(&fp, Mat::new(0, 0.0), node_part(EPart::Ab, en::AB, F_FLAME));
                }
            }
        }
        m.add(&rev(&f, &[(690.0, 40.0), (740.0, 42.0), (770.0, 30.0), (800.0, 0.0)], 32), NOZZLE, node_part(EPart::Nozzle, en::NOZZLE, 0));
        // dysza zbieżno-rozbieżna z płatków (promień zmienia węzeł AB_NOZ)
        for k in 0..18 {
            let a = k as f32 / 18.0 * std::f32::consts::TAU;
            let pts = [(1000.0f32, 86.0f32), (1040.0, 62.0), (1090.0, 72.0)];
            for w in pts.windows(2) {
                m.add(&Piece::tube(f.p(w[0].0, w[0].1, a), f.p(w[1].0, w[1].1, a), f.r(6.0), 4), Mat::metal(0x6b5a48, 0.4), node_part(EPart::Nozzle, en::AB_NOZ, 0));
            }
        }
        m.add(&rev(&f, &[(1000.0, 86.0), (1040.0, 62.0), (1090.0, 72.0)], 36), Mat::metal(0x4b4038, 0.3), node_part(EPart::Nozzle, en::AB_NOZ, F_SKIN));
        labels.push((EPart::Ab.id(), f.p(880.0, 100.0, th_l)));
        labels.push((EPart::Nozzle.id(), f.p(1040.0, 100.0, th_l)));
        m.add(&Piece::tube(f.p(150.0, 0.0, 0.0), f.p(700.0, 0.0, 0.0), f.r(8.0), 16), STEEL, node_part(EPart::Shafts, en::SHAFT_LP, 0));
        Engine { cfg, mesh: m, labels, sub_labels, fan_r_m: f.r(98.0) }
    }
}

/* ------------------------------------------------------------------ ruch */

/// Stan ruchu silnika (z symulacji i kontrolek).
#[derive(Clone, Copy, Debug, Default)]
pub struct EnginePose {
    /// Kąty obrotu w radianach. W Trencie a_n1 to N1, a_ip to N2, a_n2 to N3.
    pub a_n1: f32,
    pub a_n2: f32,
    pub a_ip: f32,
    /// Kąt wentylatora (inny niż N1 przy przekładni).
    pub a_fan: f32,
    /// Rozłożenie 0–1.
    pub explode: f32,
    /// Odsunięcie osłony rewersu 0–1.
    pub sleeve: f32,
    /// Wysunięcie rewersu drzwiowego / czaszowego 0–1.
    pub rev: f32,
    /// Otwarcie dyszy dopalacza 0–1.
    pub nozzle: f32,
}

/// Macierze węzłów sceny silnika.
pub fn pose(e: &Engine, p: &EnginePose) -> Vec<Mat4> {
    let k = e.cfg.k() * 100.0; // 1 j. ×100 → metry
    let ex = smooth(0.0, 1.0, p.explode);
    let t = |dx: f32, dy: f32| Mat4::from_translation(Vec3::new(dx * ex * k / 0.9, dy * ex * k / 0.9, 0.0));
    let rx = |a: f32| Mat4::from_rotation_x(a);
    // W Trencie zespół HP obraca się przeciwnie do LP i IP.
    let hp = if e.cfg.layout == Layout::Tf3 { -p.a_n2 } else { p.a_n2 };
    let mut out = vec![Mat4::IDENTITY; en::COUNT];
    out[en::INLET as usize] = t(-2.5, 2.5);
    out[en::NACELLE as usize] = t(0.6, 3.1);
    out[en::SLEEVE as usize] = t(0.6, 3.1) * Mat4::from_translation(Vec3::X * p.sleeve * 0.75 * k / 0.9);
    out[en::FAN as usize] = t(-1.6, 0.0) * rx(p.a_fan);
    out[en::FAN_ST as usize] = t(-1.6, 0.0);
    let lpc_a = if e.cfg.layout == Layout::Tf3 { p.a_ip } else { p.a_n1 };
    out[en::LPC as usize] = t(-0.9, 0.0) * rx(lpc_a);
    out[en::LPC_ST as usize] = t(-0.9, 0.0);
    out[en::HPC as usize] = t(-0.2, 0.0) * rx(hp);
    out[en::HPC_ST as usize] = t(-0.2, 0.0);
    out[en::COMB as usize] = t(0.5, 0.0);
    out[en::HPT as usize] = t(1.1, 0.0) * rx(hp);
    out[en::HPT_ST as usize] = t(1.1, 0.0);
    out[en::IPT_ST as usize] = t(1.4, 0.0);
    out[en::IPT as usize] = t(1.4, 0.0) * rx(p.a_ip);
    out[en::LPT as usize] = t(1.7, 0.0) * rx(p.a_n1);
    out[en::LPT_ST as usize] = t(1.7, 0.0);
    out[en::NOZZLE as usize] = t(2.3, 0.0);
    out[en::CASING as usize] = t(0.3, -2.0);
    out[en::SHAFT_LP as usize] = rx(p.a_n1);
    out[en::SHAFT_HP as usize] = rx(hp);
    out[en::SHAFT_IP as usize] = rx(p.a_ip);
    // Uproszczony ruch koszyków. Parzysta liczba rolek zachowuje ciągłość przy zawinięciu kąta.
    out[en::CAGE_LP as usize] = rx(p.a_n1 * 0.5);
    out[en::CAGE_IP as usize] = rx(p.a_ip * 0.5);
    out[en::CAGE_HP as usize] = rx(hp * 0.5);
    out[en::AB as usize] = t(3.0, 0.0);
    let f = Frame { k: e.cfg.k() };
    for (i, &nd) in en::DOOR.iter().enumerate() {
        // oś obrotu: styczna do gondoli w połowie drzwi; tył drzwi wchodzi do kanału, przód wychyla się na zewnątrz
        let ac = std::f32::consts::FRAC_PI_4 + i as f32 * std::f32::consts::FRAC_PI_2;
        let pivot = f.p(430.0, 160.0, ac);
        let axis = Vec3::new(0.0, -ac.sin(), ac.cos());
        out[nd as usize] = t(0.6, 3.1) * Mat4::from_translation(pivot) * Mat4::from_axis_angle(axis, -p.rev * 1.0) * Mat4::from_translation(-pivot);
    }
    // drzwi blokujące: jadą z osłoną do tyłu i obracają się wokół zawiasu na przedniej krawędzi, tyłem w kanał
    let fr = e.cfg.fan_r() * e.cfg.fs() / 166.0;
    for (i, &nd) in en::BLOCKER.iter().enumerate() {
        let ac = (i as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
        let pivot = f.p(BLOCK_X.0, lerp_table(NAC_IN, BLOCK_X.0) * fr - 0.8, ac);
        let axis = Vec3::new(0.0, -ac.sin(), ac.cos());
        let fold = smooth(0.25, 1.0, p.sleeve) * 1.05;
        out[nd as usize] = out[en::SLEEVE as usize] * Mat4::from_translation(pivot) * Mat4::from_axis_angle(axis, -fold) * Mat4::from_translation(-pivot);
    }
    for (i, &nd) in en::BUCKET.iter().enumerate() {
        let side = if i == 0 { 1.0 } else { -1.0 };
        let pivot = reverser::bucket_pivot(&f, side);
        out[nd as usize] = t(0.6, 3.1) * Mat4::from_translation(pivot) * Mat4::from_rotation_y(side * p.rev * reverser::BUCKET_ANGLE) * Mat4::from_translation(-pivot);
    }
    let sc = 0.72 + 0.55 * p.nozzle;
    let xn = f.x(1000.0);
    out[en::AB_NOZ as usize] = t(3.0, 0.0) * Mat4::from_translation(Vec3::X * xn) * Mat4::from_scale(Vec3::new(1.0, sc, sc)) * Mat4::from_translation(-Vec3::X * xn);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xwb_rotors_and_shafts() {
        let e = Engine::build(EngineCfg::default());
        let k = e.cfg.k();
        // Dwie krawędzie otworu w każdej tarczy. Liczymy faktyczne przekroje siatki.
        for (node, bore, count) in [
            (en::LPC, 11.8, 8), (en::HPC, 22.0, 6), (en::HPT, 22.0, 1),
            (en::IPT, 11.8, 2), (en::LPT, 9.0, 6),
        ] {
            let mut edges = std::collections::BTreeSet::new();
            for v in &e.mesh.verts {
                let [x, y, z] = v.pos;
                if (v.part >> 16) & 255 == node && (y.hypot(z) / k - bore).abs() < 0.001 {
                    edges.insert((x * 10000.0).round() as i32);
                }
            }
            assert_eq!(edges.len(), count * 2, "node {node}");
        }
        let p = EnginePose { a_n1: 0.31, a_ip: 0.54, a_n2: 0.88, a_fan: 0.31, ..Default::default() };
        let m = pose(&e, &p);
        for (angle, ids) in [
            (p.a_n1, [en::FAN, en::SHAFT_LP, en::LPT]),
            (p.a_ip, [en::LPC, en::SHAFT_IP, en::IPT]),
            (-p.a_n2, [en::HPC, en::SHAFT_HP, en::HPT]),
        ] {
            for id in ids {
                assert!(m[id as usize].abs_diff_eq(Mat4::from_rotation_x(angle), 1e-5));
                assert!(e.mesh.verts.iter().any(|v| (v.part >> 16) & 255 == id));
            }
        }
        let opened = pose(&e, &EnginePose { explode: 1.0, ..p });
        assert_eq!(opened[en::IPT_ST as usize].w_axis, opened[en::IPT as usize].w_axis);
    }

    #[test]
    fn builds_all_layouts() {
        for layout in [Layout::Jet1, Layout::Tf2, Layout::Tf3, Layout::Gtf, Layout::Military] {
            let e = Engine::build(EngineCfg { layout, ..Default::default() });
            assert!(e.mesh.verts.len() > 5_000, "{layout:?}");
            assert!(e.mesh.idx.iter().all(|&i| (i as usize) < e.mesh.verts.len()));
            assert_eq!(pose(&e, &EnginePose::default()).len(), en::COUNT);
        }
        for bpr in [0.0f32, 1.0, 5.0, 13.0] {
            let e = Engine::build(EngineCfg { bpr: Some(bpr), wing: false, ..Default::default() });
            assert!(!e.mesh.verts.is_empty());
        }
    }

    #[test]
    fn fan_radius_follows_bypass_ratio() {
        let r = |b: f32| EngineCfg { bpr: Some(b), ..Default::default() }.fan_r();
        assert!((r(9.3) - 166.0).abs() < 4.0);
        assert!(r(2.0) < r(5.0) && r(5.0) < r(12.0));
    }
}
