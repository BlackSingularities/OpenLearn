//! Rozdziały o A320: luźne, niezależne od podzespołów. Każdy wyjaśnia działanie jednego obszaru, ma punkt na
//! samolocie i miejsce na liście w panelu. Treść powstaje w `a320.rs` przy podzespołach; tutaj jest tylko podział.

use crate::lesson::{Place, Shelf};
use crate::ui::theme::icon;

const fn p(sub: &'static str, module: &'static str, titles: &'static [&'static str]) -> Place {
    Place { sub, module, titles }
}

pub const SHELVES: &[Shelf] = &[
    Shelf {
        head: "Jak samolot lata",
        id: "lot",
        title: "Lot krok po kroku",
        icon: icon::AIRPLANE_TAKEOFF,
        at: [-21.0, -3.4, 0.0],
        places: &[
            p("", "cykl", &["Wypychanie i rozruch", "Kołowanie i start", "Przelot", "Podejście i lądowanie", "Wjazd na stanowisko"]),
        ],
    },
    Shelf {
        head: "Jak samolot lata",
        id: "nosna",
        title: "Skąd się bierze siła nośna",
        icon: icon::WIND,
        at: [-1.6, -0.4, 6.6],
        places: &[
            p("", "skrzydlo", &["Skąd się bierze siła nośna", "Budowa profilu", "Opływ skrzydła", "Rozkład ciśnienia", "Wzór na siłę nośną", "Kąt natarcia i przeciągnięcie"]),
        ],
    },
    Shelf {
        head: "Jak samolot lata",
        id: "klapy",
        title: "Klapy i sloty",
        icon: icon::ROWS,
        at: [2.6, -0.7, 5.2],
        places: &[
            p("", "skrzydlo", &["Klapy i sloty", "Mechanizm klap", "Klapy i sloty w przekroju"]),
        ],
    },
    Shelf {
        head: "Jak samolot lata",
        id: "wiry",
        title: "Wiry za skrzydłem",
        icon: icon::SPIRAL,
        at: [4.2, 0.9, 17.0],
        places: &[
            p("", "skrzydlo", &["Wiry brzegowe i opór indukowany"]),
        ],
    },
    Shelf {
        head: "Jak samolot lata",
        id: "zakrety",
        title: "Zakręty: lotki i spoilery",
        icon: icon::ARROWS_OUT_CARDINAL,
        at: [3.0, 0.1, 14.0],
        places: &[
            p("", "skrzydlo", &["Lotki i przechylanie", "Napęd lotek", "Spoilery", "Siły w zakręcie"]),
            p("", "usterzenie", &["Lotki i odchylenie niekorzystne"]),
        ],
    },
    Shelf {
        head: "Jak samolot lata",
        id: "ogon",
        title: "Stery na ogonie",
        icon: icon::ARROWS_VERTICAL,
        at: [17.4, 1.6, 4.2],
        places: &[
            p("", "usterzenie", &["Ster wysokości", "Siłowniki steru wysokości", "Ster kierunku", "Siłowniki steru kierunku", "Trym – statecznik poziomy", "Śruba trymera"]),
        ],
    },
    Shelf {
        head: "Jak samolot lata",
        id: "rownowaga",
        title: "Równowaga i stateczność",
        icon: icon::SCALES,
        at: [-1.2, 2.2, 0.0],
        places: &[
            p("", "usterzenie", &["Masa i wyważenie", "Równowaga momentów", "Podmuch: stateczność dynamiczna", "Fugoida – długie wahania", "Wznios i statecznik pionowy"]),
        ],
    },
    Shelf {
        head: "Jak samolot lata",
        id: "pogoda",
        title: "Burze i radar pogodowy",
        icon: icon::CLOUD_LIGHTNING,
        at: [-17.7, 0.4, 0.0],
        places: &[
            p("", "radar", &["Wiązka i przemiatanie", "Kolory na ekranie", "Pochylenie anteny", "Turbulencje (WX+T)", "Omijanie burzy", "Uskok wiatru przy podejściu"]),
        ],
    },
    Shelf {
        head: "Kokpit",
        id: "ekrany",
        title: "Ekrany pilotów",
        icon: icon::MONITOR,
        at: [-15.4, 0.75, 0.9],
        places: &[
            p("", "kokpit", &["Sześć ekranów", "PFD – przyrządy lotu", "ND – mapa trasy"]),
        ],
    },
    Shelf {
        head: "Kokpit",
        id: "sidestick",
        title: "Sidestick i komputery",
        icon: icon::JOYSTICK,
        at: [-14.9, 0.0, 1.6],
        places: &[
            p("", "kokpit", &["Sidestick i pedały"]),
            p("", "usterzenie", &["Fly-by-wire"]),
        ],
    },
    Shelf {
        head: "Kokpit",
        id: "panele",
        title: "Autopilot i panele",
        icon: icon::SLIDERS_HORIZONTAL,
        at: [-14.4, 1.9, 0.0],
        places: &[
            p("", "kokpit", &["FCU – panel autopilota", "Pedestał i dźwignie ciągu", "Panel górny"]),
        ],
    },
    Shelf {
        head: "Napęd i instalacje",
        id: "ciag",
        title: "Jak działa silnik",
        icon: icon::FAN,
        at: [-6.6, -2.0, 5.8],
        places: &[
            p("", "silnik", &["Skąd bierze się ciąg", "Wentylator i obejście", "Sprężarka, komora spalania, turbina", "Osprzęt rdzenia", "Dwa wały", "Rozruch", "Pod osłonami silnika"]),
            p("", "kokpit", &["ECAM – uruchamianie silników"]),
        ],
    },
    Shelf {
        head: "Napęd i instalacje",
        id: "pomocniczy",
        title: "Mały silnik w ogonie",
        icon: icon::ENGINE,
        at: [18.9, 0.9, 0.0],
        places: &[
            p("", "apu", &["APU od środka", "Rozruch APU", "Przepływ przez APU", "Prąd i powietrze dla samolotu", "Wyłączanie i zabezpieczenia"]),
        ],
    },
    Shelf {
        head: "Napęd i instalacje",
        id: "prad",
        title: "Skąd samolot ma prąd",
        icon: icon::LIGHTNING,
        at: [-11.6, -1.2, 1.6],
        places: &[
            p("", "elektryka", &["Zasilanie z płyty", "Generator APU", "Generatory silników", "Szyny i odbiorniki"]),
            p("", "systemy", &["Prąd"]),
            p("", "elektryka", &["RAT – turbina awaryjna"]),
        ],
    },
    Shelf {
        head: "Napęd i instalacje",
        id: "paliwo",
        title: "Paliwo w skrzydłach",
        icon: icon::GAS_PUMP,
        at: [0.6, -0.4, 8.8],
        places: &[
            p("", "skrzydlo", &["Paliwo w środku skrzydła"]),
            p("", "systemy", &["Paliwo"]),
        ],
    },
    Shelf {
        head: "Napęd i instalacje",
        id: "hydraulika",
        title: "Hydraulika",
        icon: icon::DROP,
        at: [1.6, -1.7, 1.6],
        places: &[
            p("", "systemy", &["Hydraulika"]),
        ],
    },
    Shelf {
        head: "Napęd i instalacje",
        id: "powietrze",
        title: "Powietrze i ciśnienie w kabinie",
        icon: icon::GAUGE,
        at: [-3.4, -1.9, 1.2],
        places: &[
            p("", "kadlub", &["Ciśnienie i klimatyzacja"]),
            p("", "systemy", &["Powietrze"]),
            p("", "kadlub", &["Ciśnienie i gródź tylna", "Dekompresja"]),
        ],
    },
    Shelf {
        head: "Na ziemi",
        id: "golen",
        title: "Podwozie: amortyzator i chowanie",
        icon: icon::ARROWS_DOWN_UP,
        at: [0.0, -2.2, 3.8],
        places: &[
            p("", "podwozie", &["Amortyzator", "Chowanie podwozia", "Drzwi i wnęki podwozia", "Wnęka główna: zbiornik i rury", "Wnęka główna: akumulator i zawory", "Wnęka główna: zespół PTU", "Wnęka przednia"]),
        ],
    },
    Shelf {
        head: "Na ziemi",
        id: "hamowanie",
        title: "Hamowanie",
        icon: icon::TIRE,
        at: [0.0, -3.6, 3.8],
        places: &[
            p("", "podwozie", &["Koła i hamulce", "Hamulce i autobrake"]),
            p("", "silnik", &["Odwracacz ciągu", "Drzwi odwracacza z bliska"]),
        ],
    },
    Shelf {
        head: "Na ziemi",
        id: "skrecanie",
        title: "Skręcanie na ziemi",
        icon: icon::STEERING_WHEEL,
        at: [-12.9, -3.5, 0.2],
        places: &[
            p("", "podwozie", &["Skręcanie kół", "Zawracanie na pasie"]),
        ],
    },
    Shelf {
        head: "Na ziemi",
        id: "lampy",
        title: "Światła",
        icon: icon::LIGHTBULB,
        at: [-12.9, -2.4, 0.2],
        places: &[
            p("W czasie lotu", "swiatla", &["Od postoju do startu", "Lądowanie nocą", "Kołowanie i zjazd z pasa"]),
            p("Rodzaje świateł", "swiatla", &["Światła pozycyjne (NAV)", "Beacon i stroboskopy", "Światła lądowania i kołowania", "Oświetlenie skrzydła", "Światła logo"]),
            p("Lampy z bliska", "swiatla", &["Lampy na końcu skrzydła", "Lampy na ogonie", "Beacon z bliska", "Reflektor lądowania", "Reflektory na goleni przedniej"]),
        ],
    },
    Shelf {
        head: "Na ziemi",
        id: "obsluga",
        title: "Załadunek i obsługa",
        icon: icon::SUITCASE,
        at: [-8.6, -1.5, 1.6],
        places: &[
            p("", "kadlub", &["Załadunek ładowni"]),
            p("", "drzwi", &["Luki ładowni"]),
            p("", "kadlub", &["Woda i toalety"]),
        ],
    },
    Shelf {
        head: "We wnętrzu",
        id: "kabinka",
        title: "Kabina i ładownie",
        icon: icon::ARMCHAIR,
        at: [-8.4, 0.5, 1.95],
        places: &[
            p("", "kabina", &["Fotele i przejście", "Fotel z bliska", "Nad głową", "Panel nad fotelem", "Okno z bliska", "Z czego składa się okno", "Okna z zewnątrz", "Wyjścia nad skrzydłem", "Kuchnie i toalety", "Stanowisko załogi", "Kuchnia z bliska", "Toaleta", "Ładownie"]),
        ],
    },
    Shelf {
        head: "We wnętrzu",
        id: "wejscia",
        title: "Drzwi i zjeżdżalnie",
        icon: icon::DOOR_OPEN,
        at: [-12.9, -0.4, 2.0],
        places: &[
            p("", "drzwi", &["Otwieranie drzwi", "Uzbrajanie zjeżdżalni", "Drzwi w locie"]),
        ],
    },
    Shelf {
        head: "We wnętrzu",
        id: "szkielet",
        title: "Z czego zbudowany jest kadłub",
        icon: icon::GRID_FOUR,
        at: [7.6, 1.0, 1.8],
        places: &[
            p("", "kadlub", &["Konstrukcja kadłuba", "Centropłat i podwozie", "Przedział awioniki"]),
        ],
    },
    Shelf {
        head: "Gdy coś pójdzie nie tak",
        id: "pozar",
        title: "Pożar silnika i ładowni",
        icon: icon::FIRE,
        at: [-4.2, -1.2, 5.8],
        places: &[
            p("", "kokpit", &["ECAM – pożar silnika"]),
            p("", "kadlub", &["Pożar ładowni"]),
        ],
    },
    Shelf {
        head: "Gdy coś pójdzie nie tak",
        id: "ewakuacja",
        title: "Ewakuacja",
        icon: icon::PERSON_SIMPLE_RUN,
        at: [-0.8, 0.8, 1.95],
        places: &[
            p("", "drzwi", &["Otwarcie awaryjne", "Wyjście nad skrzydłem", "Ewakuacja w 90 sekund"]),
        ],
    },
    Shelf {
        head: "Gdy coś pójdzie nie tak",
        id: "zapis",
        title: "Czarne skrzynki",
        icon: icon::VINYL_RECORD,
        at: [13.4, 0.9, 0.8],
        places: &[
            p("", "rejestratory", &["Rejestrator parametrów (FDR)", "Rejestrator rozmów (CVR)", "Co jest w środku", "Próby wytrzymałości", "Odnajdywanie po wypadku"]),
        ],
    },
    Shelf {
        head: "Warto wiedzieć",
        id: "rodzina",
        title: "Rodzina A320",
        icon: icon::AIRPLANE_TILT,
        at: [10.6, 1.9, 0.0],
        places: &[
            p("Długości kadłuba", "warianty", &["A318 – najkrótszy", "A319 – krótszy", "A320 – podstawowy", "A321 – najdłuższy"]),
            p("Silniki i wersja neo", "warianty", &["Silnik V2500", "A320neo LEAP-1A", "A320neo PW1100G", "A321neo"]),
        ],
    },
];
