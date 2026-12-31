//! Lista scenariuszy A320 z panelu po prawej: kategorie uporządkowane tematami, niezależnie od podzespołów.
//! Treść scenariuszy powstaje w `a320.rs` przy podzespołach; tutaj jest tylko ich miejsce na liście.

use crate::lesson::{Place, Shelf};
use crate::ui::theme::icon;

const fn p(sub: &'static str, module: &'static str, titles: &'static [&'static str]) -> Place {
    Place { sub, module, titles }
}

pub const SHELVES: &[Shelf] = &[
    Shelf {
        id: "lot",
        title: "Lot krok po kroku",
        icon: icon::AIRPLANE_TAKEOFF,
        places: &[p("", "cykl", &["Wypychanie i rozruch", "Kołowanie i start", "Przelot", "Podejście i lądowanie", "Wjazd na stanowisko"])],
    },
    Shelf {
        id: "nosna",
        title: "Dlaczego samolot leci",
        icon: icon::WIND,
        places: &[
            p("Siła nośna", "skrzydlo", &["Skąd się bierze siła nośna", "Budowa profilu", "Opływ skrzydła", "Rozkład ciśnienia", "Wzór na siłę nośną", "Kąt natarcia i przeciągnięcie"]),
            p("Klapy, sloty i wiry", "skrzydlo", &["Klapy i sloty", "Klapy i sloty w przekroju", "Wiry brzegowe i opór indukowany"]),
        ],
    },
    Shelf {
        id: "stery",
        title: "Sterowanie i stateczność",
        icon: icon::ARROWS_OUT_CARDINAL,
        places: &[
            p("Stery na skrzydle", "skrzydlo", &["Lotki i przechylanie", "Spoilery", "Siły w zakręcie"]),
            p("Stery na ogonie", "usterzenie", &["Ster wysokości", "Ster kierunku", "Trym – statecznik poziomy", "Fly-by-wire", "Lotki i odchylenie niekorzystne"]),
            p("Równowaga", "usterzenie", &["Masa i wyważenie", "Równowaga momentów", "Podmuch: stateczność dynamiczna", "Fugoida – długie wahania", "Wznios i statecznik pionowy"]),
        ],
    },
    Shelf {
        id: "piloci",
        title: "Praca pilotów",
        icon: icon::USERS,
        places: &[
            p("Ekrany", "kokpit", &["Sześć ekranów", "PFD – przyrządy lotu", "ND – mapa trasy"]),
            p("Sterowanie", "kokpit", &["Sidestick i pedały", "FCU – panel autopilota", "Pedestał i dźwignie ciągu", "Panel górny"]),
        ],
    },
    Shelf {
        id: "naped",
        title: "Silniki i APU",
        icon: icon::FAN,
        places: &[
            p("Silnik CFM56", "silnik", &["Skąd bierze się ciąg", "Wentylator i obejście", "Sprężarka, komora spalania, turbina", "Dwa wały", "Rozruch", "Odwracacz ciągu"]),
            p("", "kokpit", &["ECAM – uruchamianie silników"]),
            p("Silnik pomocniczy APU", "apu", &["APU od środka", "Rozruch APU", "Przepływ przez APU", "Prąd i powietrze dla samolotu", "Wyłączanie i zabezpieczenia"]),
        ],
    },
    Shelf {
        id: "kola",
        title: "Podwozie i hamulce",
        icon: icon::TIRE,
        places: &[p("", "podwozie", &["Amortyzator", "Chowanie podwozia", "Koła i hamulce", "Hamulce i autobrake", "Skręcanie kół", "Zawracanie na pasie"])],
    },
    Shelf {
        id: "pogoda",
        title: "Pogoda i radar",
        icon: icon::CLOUD_LIGHTNING,
        places: &[p("", "radar", &["Wiązka i przemiatanie", "Kolory na ekranie", "Pochylenie anteny", "Turbulencje (WX+T)", "Omijanie burzy", "Uskok wiatru przy podejściu"])],
    },
    Shelf {
        id: "lampy",
        title: "Światła",
        icon: icon::LIGHTBULB,
        places: &[
            p("W czasie lotu", "swiatla", &["Od postoju do startu", "Lądowanie nocą", "Kołowanie i zjazd z pasa"]),
            p("Rodzaje świateł", "swiatla", &["Światła pozycyjne (NAV)", "Beacon i stroboskopy", "Światła lądowania i kołowania", "Oświetlenie skrzydła", "Światła logo"]),
        ],
    },
    Shelf {
        id: "instalacje",
        title: "Prąd, paliwo i hydraulika",
        icon: icon::LIGHTNING,
        places: &[
            p("Strony systemów na ekranie ECAM", "systemy", &["Hydraulika", "Prąd", "Paliwo", "Powietrze"]),
            p("Skąd samolot ma prąd", "elektryka", &["Zasilanie z płyty", "Generator APU", "Generatory silników", "Szyny i odbiorniki"]),
        ],
    },
    Shelf {
        id: "wnetrze",
        title: "Kadłub i kabina",
        icon: icon::ARMCHAIR,
        places: &[
            p("Kabina i ładownie", "kabina", &["Fotele i przejście", "Nad głową", "Kuchnie i toalety", "Ładownie"]),
            p("", "kadlub", &["Załadunek ładowni", "Woda i toalety"]),
            p("Budowa kadłuba", "kadlub", &["Konstrukcja kadłuba", "Centropłat i podwozie", "Ciśnienie i gródź tylna", "Przedział awioniki"]),
            p("Powietrze w kabinie", "kadlub", &["Ciśnienie i klimatyzacja"]),
        ],
    },
    Shelf {
        id: "wejscia",
        title: "Drzwi",
        icon: icon::DOOR_OPEN,
        places: &[p("", "drzwi", &["Otwieranie drzwi", "Uzbrajanie zjeżdżalni", "Drzwi w locie", "Luki ładowni"])],
    },
    Shelf {
        id: "awarie",
        title: "Sytuacje awaryjne",
        icon: icon::WARNING,
        places: &[
            p("W locie", "kokpit", &["ECAM – pożar silnika"]),
            p("", "kadlub", &["Dekompresja", "Pożar ładowni"]),
            p("", "elektryka", &["RAT – turbina awaryjna"]),
            p("Ewakuacja", "drzwi", &["Otwarcie awaryjne", "Wyjście nad skrzydłem", "Ewakuacja w 90 sekund"]),
        ],
    },
    Shelf {
        id: "zapis",
        title: "Czarne skrzynki",
        icon: icon::VINYL_RECORD,
        places: &[p("", "rejestratory", &["Rejestrator parametrów (FDR)", "Rejestrator rozmów (CVR)", "Co jest w środku", "Próby wytrzymałości", "Odnajdywanie po wypadku"])],
    },
    Shelf {
        id: "rodzina",
        title: "Rodzina A320",
        icon: icon::AIRPLANE_TILT,
        places: &[
            p("Długości kadłuba", "warianty", &["A318 – najkrótszy", "A319 – krótszy", "A320 – podstawowy", "A321 – najdłuższy"]),
            p("Silniki i wersja neo", "warianty", &["Silnik V2500", "A320neo LEAP-1A", "A320neo PW1100G", "A321neo"]),
        ],
    },
];
