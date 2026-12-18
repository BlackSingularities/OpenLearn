//! Samolot pasażerski na przykładzie Airbusa A320ceo: spacer dookoła i moduły podzespołów.
//! Etap 2 przejścia z A350: płatowiec gotowy, moduły dochodzą razem z kolejnymi podzespołami.

use crate::lesson::{view, Tab, Topic};

pub fn topic() -> Topic {
    Topic {
        id: "a320",
        title: "Samolot pasażerski",
        summary: "Airbus A320 w 3D – najpopularniejszy samolot rodziny wąskokadłubowej Airbusa. Model powstaje od nowa, podzespół po podzespole.",
        accent: [14, 165, 233],
        tour: tour(),
        modules: Vec::new(),
        labels: Vec::new(),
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
         znak rozpoznawczy wersji ceo), usterzenie i podwozie. Silniki są na razie tylko zarysem gondoli \
         – ich wnętrze, podwozie w szczegółach, drzwi i światła dojdą w kolejnych etapach.",
    )]
}
