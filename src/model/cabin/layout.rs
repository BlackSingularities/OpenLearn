//! Układ kabiny A350-1000 według dokumentacji lotniskowej Airbusa (konfiguracja standardowa ULR, 238 miejsc):
//! za drzwiami 1 pierwsza klasa (6 foteli 1-1-1, rozstaw 83–85″) i pierwszy przedział biznes, za drzwiami 2
//! drugi przedział biznes (razem 52 fotele 1-2-1) i klasa premium (40 foteli 2-4-2, 40″), za drzwiami 3
//! klasa ekonomiczna (140 foteli 3-3-3, 33″). Przy drzwiach kuchnie, toalety, schowek i fotele personelu.
//! Wszystkie położenia liczone od drzwi, więc układ idzie za kadłubem.

use crate::model::a350::PAX_DOORS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    First,
    Business,
    Premium,
    Economy,
}

/// Rząd foteli: środek siedziska (x), klasa i środki foteli w poprzek kabiny (z, przed zwężeniem kadłuba).
#[derive(Clone, Debug)]
pub struct Row {
    pub x: f32,
    pub class: Class,
    pub zs: Vec<f32>,
}

/// Pierwsza klasa 1-1-1: apartamenty przy burtach i pośrodku.
pub const FIRST_Z: [f32; 3] = [-1.85, 0.0, 1.85];
/// Biznes 1-2-1: przy burtach ok. 1,25 m od wyłożenia, para pośrodku (2,25 m), przejścia 0,52 m.
pub const BUS_Z: [f32; 4] = [-2.1, -0.56, 0.56, 2.1];
/// Premium 2-4-2: pary przy burtach (1,18 m), czwórka pośrodku (2,40 m), przejścia 0,46 m.
pub const PREM_Z: [f32; 8] = [-2.45, -1.87, -0.86, -0.29, 0.29, 0.86, 1.87, 2.45];
/// Ekonomiczna 3-3-3: trójki po 1,53 m, przejścia 0,46 m.
pub const ECO_Z: [f32; 9] = [-2.42, -1.95, -1.48, -0.47, 0.0, 0.47, 1.48, 1.95, 2.42];

/// Szerokość siedziska (m) w klasie premium i ekonomicznej.
pub const PREM_W: f32 = 0.5;
pub const ECO_W: f32 = 0.44;

/// Wszystkie rzędy od przodu.
pub fn rows() -> Vec<Row> {
    let d = PAX_DOORS;
    let mut out = Vec::new();
    let mut put = |class: Class, x0: f32, pitch: f32, n: usize, zs: &[f32]| {
        for i in 0..n {
            out.push(Row { x: x0 + pitch * i as f32, class, zs: zs.to_vec() });
        }
    };
    put(Class::First, d[0] + 3.1, 2.11, 2, &FIRST_Z);
    put(Class::Business, d[0] + 7.05, 1.05, 7, &BUS_Z);
    put(Class::Business, d[1] + 3.5, 1.05, 6, &BUS_Z);
    put(Class::Premium, d[1] + 10.0, 1.1, 5, &PREM_Z);
    put(Class::Economy, d[2] + 2.1, 0.8, 15, &ECO_Z);
    // ostatni rząd przed drzwiami 4: środkowa trójka i para przy lewej burcie (przy prawej – toaleta)
    put(Class::Economy, d[2] + 2.1 + 15.0 * 0.8, 0.8, 1, &ECO_Z[3..8]);
    out
}

/// Liczba miejsc w klasie.
pub fn seats_in(class: Class) -> usize {
    rows().iter().filter(|r| r.class == class).map(|r| r.zs.len()).sum()
}

/// Strefy klas wzdłuż kabiny (x od–do): wykładzina, chodniki i szyny foteli; `aisle` – odległość przejść od osi.
pub struct Zone {
    pub class: Class,
    pub x0: f32,
    pub x1: f32,
    pub aisle: f32,
}

pub fn zones() -> Vec<Zone> {
    let d = PAX_DOORS;
    vec![
        Zone { class: Class::First, x0: d[0] + 1.95, x1: d[0] + 6.2, aisle: 0.95 },
        Zone { class: Class::Business, x0: d[0] + 6.2, x1: d[1] - 1.9, aisle: 1.33 },
        Zone { class: Class::Business, x0: d[1] + 2.8, x1: d[1] + 9.3, aisle: 1.33 },
        Zone { class: Class::Premium, x0: d[1] + 9.3, x1: d[2] - 1.9, aisle: 1.36 },
        Zone { class: Class::Economy, x0: d[2] + 1.6, x1: d[3] - 0.8, aisle: 0.97 },
    ]
}

/// Przedział odpoczynku personelu nad sufitem tylnej kabiny, przed drzwiami 4 (schowki środkowe pod nim –
/// `detail::rest_bins` – na zwykłej wysokości): od przodu sześć koi, przy drzwiach 4 przedsionek z wyjściem schodów. Wchodzi się z przejścia
/// przy drzwiach 4 – drzwiami zamykanymi na kod i stromymi schodami w zabudowie pośrodku kabiny.
pub const CREW_REST_AFT: [f32; 2] = [PAX_DOORS[3] - 8.9, PAX_DOORS[3] - 0.8];
/// Odpoczynek pilotów nad wejściem przy drzwiach 1: przedsionek z wyjściem schodów i fotelem, za nim dwie koje.
/// Schody w zabudowie przy lewej burcie, drzwi od strony kokpitu.
pub const CREW_REST_FWD: [f32; 2] = [-30.95, -26.2];
/// Podłoga przedziałów odpoczynku: tuż nad schowkami środkowymi, które pod przedziałem są na tej samej wysokości
/// co w reszcie kabiny (dno 2,02 m, góra ok. 2,5 m nad podłogą). Strop idzie tuż pod wręgami, więc w przejściu
/// przedziału jest tylko ok. 0,7 m – do koi się wczołguje, nie da się w nim usiąść prosto.
pub const REST_FLOOR: f32 = -1.08 + 2.56;
/// Najwyżej położony strop przedziału (pośrodku, gdzie kadłub ma pełną średnicę).
pub const REST_TOP: f32 = -1.08 + 3.22;
/// Półszerokość przedziałów (i obniżonego sufitu pod nimi).
pub const REST_HW: f32 = 1.1;
/// Zabudowy ze schodami (x od–do, z od–do): tylna pośrodku przed drzwiami 4, przednia przy lewej burcie
/// tuż za kokpitem (przejście do drzwi kokpitu zostaje wolne).
pub const REST_STAIR: [f32; 4] = [PAX_DOORS[3] - 2.1, PAX_DOORS[3] - 0.8, -0.6, 0.6];
pub const REST_STAIR_FWD: [f32; 4] = [-30.9, -29.75, 0.45, 1.08];

/// Czy nad punktem x środek sufitu kabiny jest obniżony (pod przedziałem odpoczynku).
pub fn rest_zone(x: f32) -> bool {
    [CREW_REST_AFT, CREW_REST_FWD].iter().any(|r| x > r[0] && x < r[1])
}

/// Zwykłe schowki środkowe (nad czwórkami) są od klasy premium do tyłu; pod odpoczynkiem personelu zastępują je
/// płytsze, niżej zawieszone schowki (`detail::rest_bins`).
pub fn centre_bins(x: f32) -> bool {
    x > PAX_DOORS[1] + 9.4 && !(x > CREW_REST_AFT[0] - 0.85 && x < CREW_REST_AFT[1] + 0.85)
}

/// Czy schowek nad fotelami w miejscu `x` (po stronie `z`, środkowy przy z = 0) nie wchodzi w drzwi ani w zabudowę.
pub fn bin_free(x: f32, z: f32) -> bool {
    let door = z != 0.0 && PAX_DOORS.iter().any(|d| (d - x).abs() < 0.8);
    let mono = monuments().iter().any(|m| x + 0.38 > m.x0 && x - 0.38 < m.x1 && z + 0.3 > m.z0 && z - 0.3 < m.z1);
    !door && !mono
}

/// Rodzaj zabudowy i strona, ku której jest otwarta (do przodu, do tyłu, ku przejściu).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Galley,
    Lav,
    Stowage,
    /// Wejście do przedziału odpoczynku personelu: drzwi z zamkiem na kod i strome schody.
    RestStair,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Fwd,
    Aft,
    Inboard,
}

/// Zabudowa: kuchnia, toaleta albo schowek – x od–do i z od–do (z przy burcie jest przycinane do wyłożenia).
#[derive(Clone, Copy, Debug)]
pub struct Mono {
    pub kind: Kind,
    pub x0: f32,
    pub x1: f32,
    pub z0: f32,
    pub z1: f32,
    pub face: Face,
}

/// Kuchnie, toalety, schowek i wejście do odpoczynku personelu jak na planie kabiny (prawa burta – z < 0).
pub fn monuments() -> Vec<Mono> {
    let d = PAX_DOORS;
    let m = |kind, x0: f32, x1: f32, z0: f32, z1: f32, face| Mono { kind, x0, x1, z0, z1, face };
    use Face::*;
    use Kind::*;
    let mut v = vec![
        // przed drzwiami 1: kuchnia przy prawej burcie (przy lewej – zabudowa ze schodami do odpoczynku pilotów)
        m(Galley, d[0] - 2.4, d[0] - 1.5, -2.6, -0.45, Aft),
        // za drzwiami 1: schowek pośrodku, toaleta z prawej, kuchnia z lewej
        m(Stowage, d[0] + 0.85, d[0] + 1.9, -0.55, 0.55, Aft),
        m(Galley, d[0] + 0.85, d[0] + 1.85, 1.0, 2.9, Inboard),
        // przed drzwiami 2: kuchnia pośrodku; za nimi dwie kuchnie pośrodku, kuchnia z lewej
        m(Galley, d[1] - 1.9, d[1] - 1.0, -0.9, 0.9, Aft),
        m(Galley, d[1] + 0.85, d[1] + 1.75, -0.9, 0.9, Fwd),
        m(Galley, d[1] + 1.75, d[1] + 2.6, -0.9, 0.9, Aft),
        m(Galley, d[1] + 1.9, d[1] + 2.75, 1.1, 2.9, Inboard),
        // przed drzwiami 3: kuchnia pośrodku; za nimi mała kuchnia pośrodku
        m(Galley, d[2] - 1.9, d[2] - 1.0, -0.9, 0.9, Aft),
        m(Galley, d[2] + 0.8, d[2] + 1.6, -0.75, 0.75, Fwd),
        // przed drzwiami 4: pośrodku wejście ze schodami do odpoczynku personelu; za nimi duża kuchnia
        m(RestStair, REST_STAIR[0], REST_STAIR[1], REST_STAIR[2], REST_STAIR[3], Aft),
        m(RestStair, REST_STAIR_FWD[0], REST_STAIR_FWD[1], REST_STAIR_FWD[2], REST_STAIR_FWD[3], Fwd),
        m(Galley, d[3] + 0.8, d[3] + 1.7, -1.0, 1.0, Fwd),
    ];
    // toalety (przy burtach, drzwi od przejścia): za drzwiami 1 z prawej, przy drzwiach 2 i 3 po obu
    // stronach, przed drzwiami 4 z prawej i za nimi po obu stronach
    let lav = |x0: f32, s: f32| m(Lav, x0, x0 + 1.0, if s < 0.0 { -2.9 } else { 1.0 }, if s < 0.0 { -1.0 } else { 2.9 }, Inboard);
    for (x0, s) in [(d[0] + 0.85, -1.0), (d[1] + 0.85, -1.0), (d[1] + 0.85, 1.0), (d[2] - 2.0, -1.0), (d[2] - 2.0, 1.0), (d[3] - 1.85, -1.0), (d[3] + 0.8, -1.0), (d[3] + 0.8, 1.0)] {
        v.push(lav(x0, s));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Liczba miejsc jak w dokumentacji: 6 + 52 + 40 + 140 = 238.
    #[test]
    fn seat_count_matches_airbus() {
        assert_eq!(seats_in(Class::First), 6);
        assert_eq!(seats_in(Class::Business), 52);
        assert_eq!(seats_in(Class::Premium), 40);
        assert_eq!(seats_in(Class::Economy), 140);
    }

    /// Rzędy nie wchodzą w przejścia przy drzwiach ani w zabudowę.
    #[test]
    fn rows_clear_of_doors_and_monuments() {
        for r in rows() {
            for d in PAX_DOORS {
                assert!((r.x - d).abs() > 1.2, "rząd {:.2} przy drzwiach {d}", r.x);
            }
            for mo in monuments() {
                let inside_x = r.x + 0.3 > mo.x0 && r.x - 0.3 < mo.x1;
                let hit = r.zs.iter().any(|&z| z + 0.2 > mo.z0 && z - 0.2 < mo.z1);
                assert!(!(inside_x && hit), "rząd {:.2} ({:?}) w zabudowie {mo:?}", r.x, r.class);
            }
        }
    }
}
