//! Samolot pasażerski na przykładzie Airbusa A350-1000: spacer dookoła i moduły podzespołów.
//! Teksty dla laika: najpierw „co i po co”, potem „jak”; żargon objaśniony przy pierwszym użyciu.

use crate::dr::DoorMode;
use crate::tl::TlMode;
use crate::lesson::{view, Anim, Ctl, Field, Module, Tab, Topic, EP};
use crate::model::a350::{Part, FWD, PAX_DOORS};
use crate::ui::theme::icon;

const FLAPS: &[(&str, f32)] = &[("0", 0.0), ("1", 0.2), ("2", 0.45), ("3", 0.7), ("FULL", 1.0)];

pub fn topic() -> Topic {
    Topic {
        id: "samolot-pasazerski",
        title: "Samolot pasażerski",
        summary: "Airbus A350-1000 w 3D: kadłub, skrzydła z ruchomą mechanizacją, silniki, usterzenie, podwozie i światła – każdy podzespół otwiera się po kliknięciu.",
        accent: [14, 165, 233],
        tour: tour(),
        modules: vec![super::fus_tabs::fuselage(), wing(), engine(), tail(), gear(), doors(), lights(), apu(), super::radar_tabs::radar(), super::elec_tabs::elec(), super::rec_tabs::recorders(), super::ck_tabs::cockpit(), super::cy_tabs::cycle()],
        labels: vec![
            (Part::Fuselage, glam::Vec3::new(-12.0, 3.2, 0.0)),
            (Part::Wing, glam::Vec3::new(9.0, 0.6, 22.0)),
            (Part::Engine, glam::Vec3::new(-10.3, -1.6, 10.5)),
            (Part::Tail, glam::Vec3::new(35.2, 10.4, 0.0)),
            (Part::Gear, glam::Vec3::new(1.3, -5.0, 6.2)),
            (Part::Apu, glam::Vec3::new(35.2, 1.2, 0.0)),
            (Part::Cockpit, glam::Vec3::new(-34.0 + FWD, 1.4, 0.9)),
            (Part::Lights, glam::Vec3::new(4.3, 0.4, 33.0)),
            (Part::Doors, glam::Vec3::new(-30.4 + FWD, 1.4, 3.0)),
        ],
    }
}

fn tour() -> Vec<Tab> {
    vec![
        Tab::new(
            "Airbus A350-1000",
            view([-58.0, 22.0, 68.0], [1.0, -0.5, 0.0]),
            "To **Airbus A350-1000** – największa odmiana rodziny A350. Jest szerokokadłubowy, czyli w kabinie ma dwa przejścia między fotelami, i ma tylko dwa silniki. Lata na najdłuższych trasach świata – bez lądowania nawet **16 000 km**, czyli np. z Europy do Azji Wschodniej.

Żeby poczuć skalę: samolot ma **74 m długości**, **65 m rozpiętości skrzydeł** i **17 m wysokości** – tyle co sześciopiętrowy blok. Zabiera zwykle **350–410 pasażerów** (nasz model ma kabinę na najdłuższe trasy: 238 miejsc w czterech klasach), a z pełnymi zbiornikami waży przy starcie do **319 ton**.

Ponad połowa konstrukcji to **kompozyt węglowy** – tworzywo wzmacniane włóknami węgla, lżejsze od aluminium i odporne na korozję. Lżejszy samolot spala mniej paliwa.

Obejrzyj model ze wszystkich stron: przeciągnij myszą, żeby obrócić, kółkiem przybliż. **Kliknij dowolną część**, a otworzy się jej moduł – z ruchomymi elementami, które możesz sam uruchomić.",
        ),
        Tab::new(
            "Kadłub i kabina",
            view([-30.0, 9.0, 34.0], [-9.0, 0.0, 0.0]),
            "Kadłub to długa rura o przekroju prawie koła, szeroka na **6 m**. Na górze jest kabina pasażerów, pod podłogą – ładownie na bagaże i kontenery z towarem.

W locie powietrze w kabinie ma większe ciśnienie niż na zewnątrz, więc kadłub działa jak napompowany balon: przy każdym locie lekko się „nadmuchuje”, a po lądowaniu wraca do dawnego kształtu. Okrągły przekrój najlepiej znosi takie obciążenie.

[[kadlub]]",
        )
        .focus(Part::Fuselage),
        Tab::new(
            "Skrzydła",
            view([2.0, 30.0, 44.0], [8.0, -1.0, 12.0]),
            "Skrzydła niosą cały samolot – w locie każde z nich dźwiga ponad **100 ton**. Są skośne (odchylone do tyłu o ok. 30°), bo dzięki temu samolot może lecieć szybko, blisko prędkości dźwięku, bez gwałtownego wzrostu oporu.

Wnętrze skrzydła to szczelna skrzynia, a zarazem **zbiornik paliwa**. Na krawędziach siedzą ruchome części: z przodu sloty, z tyłu klapy, lotki i spojlery. Zmieniają kształt skrzydła tak, żeby samolot mógł lecieć zarówno szybko, jak i wolno – przy starcie i lądowaniu.

[[skrzydlo]]",
        )
        .focus(Part::Wing),
        Tab::new(
            "Silniki",
            view([-30.0, 1.0, 30.0], [-6.0, -3.0, 10.0]),
            "Pod skrzydłami wiszą dwa silniki **Rolls-Royce Trent XWB-97** – wersja zbudowana specjalnie dla A350-1000. To silniki turbowentylatorowe: z przodu ogromny wentylator o średnicy **3 m**, a w środku mały, bardzo gorący silnik odrzutowy, który ten wentylator napędza.

Każdy silnik daje ciąg ok. **430 kN** – mniej więcej tyle, ile ważyłoby 44 tony postawione na wadze. Większość tego ciągu robi wentylator, przepychając do tyłu ogromną ilość powietrza.

[[silnik]]",
        )
        .focus(Part::Engine),
        Tab::new(
            "Usterzenie",
            view([55.0, 13.0, 33.0], [28.5, 4.0, 0.0]),
            "Ogon samolotu to **usterzenie**: poziome (dwa małe skrzydełka) i pionowe (wysoka „płetwa”). Działają jak brzechwa strzały – utrzymują samolot w locie prosto, nosem do przodu.

Na ich tylnych krawędziach są **stery**: ster wysokości podnosi i opuszcza nos, ster kierunku obraca nos w lewo i w prawo.

[[usterzenie]]",
        )
        .focus(Part::Tail),
        Tab::new(
            "APU – mały silnik w ogonie",
            view([56.0, 6.0, 16.0], [35.0, 1.5, 0.0]),
            "W samym końcu ogona, w stożku za kabiną, pracuje **APU** – pomocniczy zespół napędowy. To mały silnik turbinowy, który na ziemi daje samolotowi prąd i sprężone powietrze: do klimatyzacji kabiny i do uruchomienia dużych silników.

Otwór na końcu stożka to jego wydech.

[[apu]]",
        )
        .focus(Part::Apu),
        Tab::new(
            "Podwozie",
            view([-22.0, -4.0, 32.0], [-8.0, -4.2, 2.0]),
            "Samolot stoi na **14 kołach**: dwa pod nosem i po sześć na każdej z dwóch głównych goleni. Podwozie główne niesie prawie cały ciężar i przyjmuje uderzenie przy lądowaniu, a przednie służy do skręcania na ziemi.

Po starcie wszystkie nogi chowają się do kadłuba, żeby nie stawiały oporu.

[[podwozie]]",
        )
        .focus(Part::Gear),
    ]
}

const SPOILER_USE: &[(&str, f32)] = &[("hamulce w locie", 0.0), ("po przyziemieniu", 1.0), ("pomoc lotkom", 2.0)];
const VORTEX_CAM: &[(&str, f32)] = &[("z tyłu", 0.0), ("z boku", 1.0), ("z góry", 2.0), ("końcówka skrzydła", 3.0)];

const PROFILE_CMP: &[(&str, f32)] = &[("bez porównania", 0.0), ("NACA 0012 – symetryczny", 1.0), ("NACA 2412 – lekko wygięty", 2.0), ("NACA 4412 – mocno wygięty", 3.0), ("NACA 6409 – cienki, wygięty", 4.0)];
const FLOW_VIEW: &[(&str, f32)] = &[("smugi (tory cząstek)", 0.0), ("linie czasu", 1.0)];
const DIM: &[(&str, f32)] = &[("2D – przekrój", 0.0), ("3D – kawałek skrzydła", 1.0)];

/// Zakładka na cienkim plastrze lewego skrzydła: kamera z boku, od końca skrzydła, lekko z góry.
fn slice_tab(title: &'static str, text: &'static str, mode: TlMode, alpha: f32) -> Tab {
    let p = crate::wl::section().pivot;
    Tab::new(title, view([p.x + 2.2, p.y + 1.2, p.z + 19.0], [p.x + 1.5, p.y + 0.3, p.z]), text)
        .focus(Part::Wing)
        .plane(|p| {
            p.air = 1.0;
            p.gear_up = 1.0;
            p.thrust = 0.5;
        })
        .tl(mode)
        .e(EP::WAlpha, alpha)
        .spot([p.x, p.y + 1.6, p.z])
}

/// Przełącznik widoku zakładek plastra: cienki przekrój albo większy kawałek skrzydła z silnikiem.
fn dim() -> Ctl {
    Ctl::Choice { field: Field::E(EP::WDim), label: "Widok", options: DIM }
}

fn wing() -> Module {
    Module {
        id: "skrzydlo",
        title: "Skrzydło",
        summary: "Profil i opływ skrzydła, ciśnienie, siła nośna i jej wzór, przeciągnięcie, klapy i sloty w przekroju, spojlery, lotki, zakręt, wiry brzegowe i winglety",
        icon: icon::WIND,
        part: Some(Part::Wing),
        elements: super::elements::wing(),
        tabs: vec![
            Tab::new(
                "Skrzydło od środka",
                view([-6.0, 26.0, 36.0], [8.0, -1.0, 13.0]),
                "Skrzydło A350 ma ok. **32 m** długości od kadłuba do końcówki. Z przodu i z tyłu ma ruchome części, które pilot (albo komputer) wysuwa i chowa zależnie od tego, czy samolot leci szybko, czy wolno.

- z przodu: **sloty** – wysuwane przednie krawędzie,
- z tyłu, bliżej kadłuba: **klapy**,
- nad klapami: **spojlery** – płyty unoszące się do góry,
- na końcu: **lotki** i zagięta do góry końcówka – **winglet**.

Z lewego skrzydła zdjęliśmy kawałek górnego poszycia – widać, co jest w środku. Wybierz zakładkę z numerem, żeby zobaczyć każdą z tych części z bliska i w ruchu.",
            )
            .focus(Part::Wing)
            .plane(|p| p.wing_open = true)
            .auto(Anim::FlapsCycle)
            .ctl(Ctl::Toggle { field: Field::E(EP::WAnim), label: "Ruch mechanizacji" })
            .spot([0.0, 1.0, 8.0]),
            Tab::new(
                "Konstrukcja z bliska",
                view([4.5, 4.2, 15.5], [-2.2, -1.2, 9.0]),
                "Z lewego skrzydła zdjęliśmy kawałek górnego **poszycia**, czyli zewnętrznej skóry. Pod spodem widać szkielet: dwie mocne belki biegnące wzdłuż skrzydła – **dźwigary** – połączone poprzecznymi ściankami, czyli **żebrami**. Poszycie od środka usztywniają długie listwy – **podłużnice**. Razem tworzą szczelną skrzynię nazywaną **kesonem**.

Keson jest jednocześnie **zbiornikiem paliwa** – nie ma w nim osobnych baków, paliwo wypełnia samą konstrukcję. Żebra mają duże owalne otwory, przez które paliwo przepływa między komorami. Wzdłuż tylnego dźwigara biegnie przewód paliwa do **pomp** przy silniku. Przy przednim dźwigarze płynie przewód **tankowania** z wylotami skierowanymi w dół, a tuż pod górnym poszyciem cienki przewód **odpowietrzenia**. Pionowe rurki w komorach to **czujniki ilości paliwa** – z ich pomiarów komputer liczy, ile paliwa zostało.

Pod skrzydłem są małe **zawory spustowe** (do sprawdzania, czy w paliwie nie ma wody), okrągła stopka **pod podnośnik**, a pod prawym skrzydłem klapka **złącza tankowania**. Pod zewnętrznymi slotami widać szczeliny, którymi uchodzi gorące powietrze **odladzania**.

Zwróć uwagę na szczeliny przy slotach i klapach – przez nie przepływa powietrze, kiedy są wysunięte. Sloty wysuwają się na **łukowych szynach**, a nosek przy kadłubie tylko opada, bez szczeliny.",
            )
            .focus(Part::Wing)
            .plane(|p| {
                p.wing_open = true;
                p.flaps = 1.0;
            })
            .spot([-2.0, -0.6, 9.0]),
            Tab::new(
                "Skąd się bierze siła nośna",
                view([10.5, 1.6, 42.0], [9.5, 0.3, 26.0]),
                "Przekrój skrzydła – **profil** – jest zaokrąglony z przodu, ostry z tyłu i lekko wygięty. Skrzydło ustawione jest pod niewielkim kątem do nadlatującego powietrza, więc kieruje strumień powietrza **w dół**.

Skoro skrzydło pcha powietrze w dół, powietrze pcha skrzydło w górę – to właśnie **siła nośna**. Nad skrzydłem powietrze płynie szybciej i ma niższe ciśnienie, pod nim – wolniej i wyższe. Ta różnica ciśnień na całej powierzchni ok. **460 m²** utrzymuje 300 ton w powietrzu.

Na modelu widać strugi powietrza przy końcu skrzydła: **niebieskie** nad skrzydłem płyną szybciej, **pomarańczowe** pod nim – wolniej. Za skrzydłem cały strumień odchyla się w dół.

Siła nośna rośnie z kwadratem prędkości: dwa razy szybciej – cztery razy więcej siły. Dlatego przy wolnym locie potrzebna jest pomoc klap i slotów.",
            )
            .focus(Part::Wing)
            .flow()
            .spot([3.0, 0.8, 16.0]),
            slice_tab(
                "Budowa profilu",
                "Samolot „wyciął się” do cienkiego plasterka lewego skrzydła – patrzymy na jego **profil**, czyli przekrój. Przód profilu – **krawędź natarcia** – jest zaokrąglony, a tył – **krawędź spływu** – ostry. Prosty odcinek od przodu do tyłu to **cięciwa**.

Profil jest lekko **wygięty**, jak łuk. Od wygięcia i grubości zależy, jak mocno skrzydło niesie samolot i ile stawia oporu. Skrzydła odrzutowców pasażerskich mają profil spłaszczony z wierzchu, z wybrzuszeniem od spodu przy tylnej krawędzi – dobry do lotu z prędkością bliską prędkości dźwięku.

Najważniejszy kąt w lotnictwie to **kąt natarcia α** – kąt między cięciwą a kierunkiem, z którego napływa powietrze. Przesuń suwak: samolot unosi nos, a powietrze dalej płynie poziomo – kąt natarcia rośnie.

Wybierz profil do porównania: na przekrój A350 nałoży się kontur klasycznego profilu **NACA** o tej samej cięciwie. Cyfry w nazwie kodują jego wymiary – np. w NACA 2412 wygięcie to 2% cięciwy, leży w 40% jej długości, a grubość to 12%.",
                TlMode::Profile,
                5.0,
            )
            .ctl(Ctl::Slider { field: Field::E(EP::WAlpha), label: "Kąt natarcia α", min: -5.0, max: 20.0, unit: "°", scale: 1.0 })
            .ctl(Ctl::Choice { field: Field::E(EP::WProfile), label: "Porównaj z profilem", options: PROFILE_CMP })
            .ctl(Ctl::Toggle { field: Field::E(EP::WLabels), label: "Opisy" })
            .ctl(dim()),
            slice_tab(
                "Opływ skrzydła",
                "Wokół plasterka skrzydła płynie powietrze – jego ruch jest tu obliczony z modelu fizycznego. Nad skrzydłem powietrze przyspiesza i jego ciśnienie spada (kolor niebieski), a pod skrzydłem lekko zwalnia i ciśnienie rośnie (czerwony). Ta różnica ciśnień pcha skrzydło w górę.

Wybierz **linie czasu**: drobinki powietrza wypuszczone w tej samej chwili przelatują nad skrzydłem **szybciej** niż pod nim i za skrzydłem już się nie spotykają. Popularne wyjaśnienie, że „górą i dołem powietrze musi dolecieć w tym samym czasie”, jest więc mitem.

Za skrzydłem cały strumień powietrza jest skierowany **w dół**. Skrzydło spycha masę powietrza w dół, więc powietrze pcha skrzydło w górę – jak przy odrzucie. Różnica ciśnień i spychanie powietrza w dół to dwa opisy tego samego zjawiska.",
                TlMode::Flow,
                6.0,
            )
            .ctl(Ctl::Slider { field: Field::E(EP::WAlpha), label: "Kąt natarcia α", min: -6.0, max: 14.0, unit: "°", scale: 1.0 })
            .ctl(Ctl::Choice { field: Field::E(EP::WView), label: "Wizualizacja", options: FLOW_VIEW })
            .ctl(Ctl::Toggle { field: Field::E(EP::WPress), label: "Pole ciśnienia" })
            .ctl(dim()),
            slice_tab(
                "Rozkład ciśnienia",
                "Strzałki pokazują ciśnienie na każdym kawałku powierzchni skrzydła: **niebieskie** „ciągną” na zewnątrz (podciśnienie), **czerwone** naciskają (nadciśnienie).

Najsilniejsze podciśnienie jest na górze skrzydła, tuż za przednią krawędzią – to ono daje większość siły nośnej. Skrzydło jest więc bardziej „zasysane” w górę z wierzchu niż pchane od spodu. Na wykresie w ramce pole między krzywą górną i dolną odpowiada sile nośnej.

Zwiększ kąt natarcia: podciśnienie z przodu rośnie. Za nim powietrze musi „wspinać się pod górkę” – w stronę coraz wyższego ciśnienia przy tylnej krawędzi. Z tego bierze się przeciągnięcie (zobacz dalej).",
                TlMode::Pressure,
                6.0,
            )
            .ctl(Ctl::Slider { field: Field::E(EP::WAlpha), label: "Kąt natarcia α", min: -6.0, max: 14.0, unit: "°", scale: 1.0 })
            .ctl(dim()),
            Tab::new(
                "Wzór na siłę nośną",
                view([-14.0, 6.0, 82.0], [2.0, 0.0, 0.0]),
                "**L = ½ · ρ · v² · S · CL**. Siła nośna (L) rośnie z gęstością powietrza (ρ), z **kwadratem** prędkości (v – dwa razy szybciej to cztery razy więcej siły), z powierzchnią skrzydeł (S – w A350-1000 to 464 m²) i ze współczynnikiem CL. W nim kryje się kształt profilu i kąt natarcia.

W locie poziomym siła nośna równoważy ciężar samolotu (Q). Zmień wysokość: wyżej powietrze jest rzadsze, więc żeby utrzymać się w powietrzu, trzeba lecieć szybciej albo zwiększyć kąt natarcia. Gdy siła nośna jest większa od ciężaru, samolot się wznosi, a gdy mniejsza – opada.

Dlatego A350-1000 na wysokości 11 km leci ok. 905 km/h, a przy lądowaniu tylko ok. 270 km/h: przy ziemi powietrze jest gęstsze, samolot jest lżejszy o spalone paliwo, a wysunięte klapy powiększają skrzydło.",
            )
            .focus(Part::Wing)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
                p.thrust = 0.6;
            })
            .tl(TlMode::Lift)
            .e(EP::Vel, 905.0)
            .ctl(Ctl::Slider { field: Field::E(EP::Vel), label: "Prędkość", min: 200.0, max: 950.0, unit: "km/h", scale: 1.0 })
            .ctl(Ctl::Slider { field: Field::E(EP::WHeight), label: "Wysokość", min: 0.0, max: 13000.0, unit: "m", scale: 1.0 })
            .ctl(Ctl::Slider { field: Field::E(EP::WCl), label: "Współczynnik CL", min: 0.1, max: 1.6, unit: "", scale: 1.0 })
            .ctl(Ctl::Slider { field: Field::E(EP::WMass), label: "Masa (% maks.)", min: 50.0, max: 100.0, unit: "%", scale: 1.0 })
            .spot([2.0, 4.0, 3.0]),
            slice_tab(
                "Kąt natarcia i przeciągnięcie",
                "Im większy kąt natarcia, tym większa siła nośna – na początku rośnie równo, stopień po stopniu. Ale powietrze nad skrzydłem musi płynąć „pod górkę”: od niskiego ciśnienia z przodu do wyższego przy tylnej krawędzi.

Przy dużym kącie natarcia cienka warstwa powietrza tuż przy skrzydle traci rozpęd i **odrywa się** od powierzchni – najpierw przy tylnej krawędzi, potem coraz bliżej przodu. Za skrzydłem powstają wiry.

Po przekroczeniu **kąta krytycznego** (ok. 15–16°) siła nośna gwałtownie spada, a opór rośnie – to **przeciągnięcie**. Ważne: zależy ono od kąta natarcia, a nie od prędkości. Samolot może przeciągnąć przy każdej prędkości, jeśli kąt będzie za duży – dlatego komputery w nowoczesnych samolotach na to nie pozwalają.",
                TlMode::Stall,
                5.0,
            )
            .ctl(Ctl::Slider { field: Field::E(EP::WAlpha), label: "Kąt natarcia α", min: -4.0, max: 22.0, unit: "°", scale: 1.0 })
            .ctl(dim()),
            Tab::new(
                "Klapy i sloty",
                view([24.0, 3.0, 30.0], [6.0, -1.5, 14.0]),
                "Przy starcie i lądowaniu samolot leci wolno – ok. **250–300 km/h**. Żeby skrzydło mimo to uniosło samolot, trzeba je powiększyć i mocniej wygiąć.

Robią to **klapy** – wysuwają się do tyłu i w dół – oraz **sloty** – przednie krawędzie wysuwane do przodu i w dół. Między slotem a skrzydłem powstaje szczelina, przez którą powietrze przepływa na górną powierzchnię i „przykleja się” do niej przy większym kącie.

Pilot ustawia klapy dźwignią w kilku położeniach: **0, 1, 2, 3 i FULL**. Do startu – mało, do lądowania – najwięcej. Przestaw je suwakiem.",
            )
            .focus(Part::Wing)
            .plane(|p| p.flaps = 0.45)
            .ctl(Ctl::Steps { field: Field::Flaps, label: "Położenie klap", options: FLAPS })
            .ctl(Ctl::Play { label: "Pokaż pełny cykl", anim: Anim::FlapsCycle })
            .spot([6.0, 0.0, 15.0]),
            {
                let mut t = slice_tab(
                    "Klapy i sloty w przekroju",
                    "Wracamy do plasterka skrzydła – tym razem z prawdziwą mechanizacją. Wybierz konfigurację: **slot** na przedniej krawędzi wysuwa się do przodu i w dół, a **klapa** z tyłu wychodzi do tyłu i w dół. Skrzydło robi się większe i mocniej wygięte, a spojlery nad klapą lekko opadają i domykają szczelinę.

Między slotem a skrzydłem otwiera się wąska **szczelina**. Płynie przez nią szybki strumień powietrza spod skrzydła (żółte smugi) i „zdmuchuje” na górną powierzchnię zmęczoną, zwolnioną warstwę powietrza – dzięki temu powietrze trzyma się skrzydła nawet przy dużym kącie natarcia. To samo dzieje się w szczelinie przed klapą. W zagłębieniu za slotem kręci się mały wir (pomarańczowy).

Niebieskie smugi pokazują, jak cały strumień coraz mocniej skręca w dół – skrzydło spycha więcej powietrza, więc niesie więcej. Na wykresie w ramce widać, że każda konfiguracja przesuwa krzywą siły nośnej w górę, a **prędkość przeciągnięcia** przy lądowaniu spada o kilkadziesiąt km/h. Wartości są przybliżone.

Przełącz widok na **3D**: strumień przez szczelinę płynie tylko tam, gdzie na danym kawałku skrzydła jest slot albo klapa – przy kadłubie zamiast slotu jest nosek opadający bez szczeliny.",
                    TlMode::Flaps,
                    3.0,
                )
                .ctl(Ctl::Choice { field: Field::E(EP::WCfg), label: "Konfiguracja", options: crate::wl::CONFIG_OPTS })
                .ctl(dim());
                let p = crate::wl::section().pivot;
                t.view = view([p.x + 1.4, p.y + 1.4, p.z + 20.0], [p.x + 1.2, p.y - 0.6, p.z]);
                t
            },
            Tab::new(
                "Spojlery",
                view([40.0, 32.0, 14.0], [3.0, -2.0, 14.0]),
                "**Spojlery** to płyty na górze skrzydła, tuż przed klapami. Schowane są gładką częścią skrzydła. Podniesione psują przepływ powietrza za sobą: **zmniejszają siłę nośną** i **zwiększają opór** – odwrotnie niż klapy.

Mają trzy zadania. W locie działają jak **hamulce**. Po przyziemieniu **„gaszą” siłę nośną**, żeby koła mocno docisnęły pas i hamulce działały skutecznie. A przy przechylaniu **pomagają lotkom** – podnoszą się tylko na skrzydle, które ma opaść.

Przełączaj zastosowania i patrz, które płyty się podnoszą i jak wysoko. Wychylenia są przybliżone.",
            )
            .focus(Part::Wing)
            .plane(|p| p.thrust = 0.3)
            .tl(TlMode::Spoiler)
            .ctl(Ctl::Choice { field: Field::E(EP::WUse), label: "Zastosowanie", options: SPOILER_USE })
            .spot([10.0, 0.6, 9.0]),
            Tab::new(
                "Lotki i przechylanie",
                view([74.0, 10.0, 22.0], [2.0, -1.0, 0.0]),
                "**Lotki** to wąskie klapki przy końcach skrzydeł. Pracują na zmianę: gdy lewa idzie w dół, prawa idzie w górę. Skrzydło z lotką opuszczoną dostaje więcej siły nośnej i unosi się, drugie opada – samolot się **przechyla**. Zielone strzałki pokazują, jak siła nośna rozkłada się między skrzydła, a smugi – jak powietrze za opuszczoną lotką schodzi mocniej w dół.

Przesuń sidestick w bok. W A350 sidestick nie ustawia lotek wprost – mówi komputerowi, **jak szybko** samolot ma się przechylać (najwyżej ok. 15° na sekundę). Gdy przechylenie jest takie, jak chcesz, puszczasz sidestick: lotki wracają prawie do zera, a samolot **trzyma przechylenie** i dalej skręca. Wyprowadzenie z zakrętu to sidestick w drugą stronę.

Komputer pilnuje granic: puszczony sidestick przy przechyleniu większym niż **33°** – samolot sam wraca do 33°; więcej niż **67°** nie da się przechylić. Lotkom pomagają spojlery na skrzydle, które ma opaść. W locie widać też, że skrzydło nie jest sztywne: siła nośna wygina je w górę, a koniec skrzydła unosi się o ok. 2 m.",
            )
            .focus(Part::Wing)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
                p.thrust = 0.5;
            })
            .tl(TlMode::Roll)
            .ctl(Ctl::Slider { field: Field::E(EP::WStick), label: "Sidestick w bok (w prawo +)", min: -1.0, max: 1.0, unit: "%", scale: 100.0 })
            .spot([13.0, 0.6, 25.5]),
            Tab::new(
                "Siły w zakręcie",
                view([86.0, 4.0, 0.0], [2.0, -7.0, 0.0]),
                "Samolot nie skręca sterem kierunku jak łódka – **przechyla się**, jak rowerzysta na zakręcie. Siła nośna jest prostopadła do skrzydeł, więc przechyla się razem z samolotem. Jej **pionowa** część dalej niesie samolot, a **pozioma** ciągnie go w bok i zakrzywia jego tor. Ster kierunku tylko pilnuje, żeby samolot nie „ślizgał się” na bok.

Pionowa część musi dalej równoważyć ciężar, więc cała siła nośna musi wzrosnąć: **n = 1 / cos φ** (φ – kąt przechylenia). Przy przechyleniu 30° skrzydła niosą 1,15 ciężaru samolotu, przy 60° – dwa razy więcej. Pasażerowie prawie tego nie zauważają: w dobrze wykonanym zakręcie wszystko jest dociskane prosto do podłogi, tylko mocniej.

W zakręcie rośnie też prędkość przeciągnięcia, a promień zakrętu to r = v² / (g · tg φ): im szybciej, tym szerszy łuk. Samoloty pasażerskie przechylają się zwykle najwyżej o 25°. W A350 komputery same cofają przechylenie do 33°, gdy pilot puści sidestick, i nie pozwalają przekroczyć 67°. Na PFD czerwony pas na skali prędkości to prędkość przeciągnięcia w tym zakręcie, a na ND obraca się kurs.",
            )
            .focus(Part::Wing)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
                p.thrust = 0.6;
            })
            .tl(TlMode::Turn)
            .e(EP::Vel, 450.0)
            .ctl(Ctl::Slider { field: Field::E(EP::WBank), label: "Przechylenie φ", min: 0.0, max: 70.0, unit: "°", scale: 1.0 })
            .ctl(Ctl::Slider { field: Field::E(EP::Vel), label: "Prędkość", min: 250.0, max: 950.0, unit: "km/h", scale: 1.0 })
            .spot([2.0, -2.0, 6.0]),
            Tab::new(
                "Wiry brzegowe i opór indukowany",
                view([112.0, 30.0, 82.0], [34.0, -2.0, 0.0]),
                "Pod skrzydłem ciśnienie jest wyższe niż nad nim. Dlatego pod skrzydłem powietrze ucieka lekko **w stronę końca skrzydła** (różowe smugi), a nad nim – **w stronę kadłuba** (niebieskie). Na samym końcu skrzydła powietrze przelewa się z dołu na górę (żółte) i zaczyna się kręcić.

Za samolotem ten ruch zwija się w dwa wielkie **wiry**, po jednym za każdym skrzydłem. Między nimi powietrze opada w dół (niebieskie smugi), a po ich zewnętrznej stronie – unosi się.

Bo powietrze za skrzydłem opada, siła nośna jest lekko pochylona do tyłu – i część jej hamuje samolot. To tzw. **opór indukowany** – cena za to, że skrzydło niesie samolot. Jest tym większy, im wolniej samolot leci, więc przy podejściu do lądowania to nawet ponad połowa całego oporu. Inżynierowie liczą go wzorem CDi = CL² / (π·e·λ): długie, smukłe skrzydła (duże λ) mają go mniej.

Wiry za dużym samolotem są bardzo silne: opadają ok. 2 m/s, utrzymują się 2–3 minuty i znosi je wiatr. Mniejszy samolot, który w nie wleci, może zostać gwałtownie przechylony – dlatego za ciężkimi samolotami kontrolerzy zachowują odstęp kilku mil morskich (ok. 7–11 km). **Winglety** na końcach skrzydeł osłabiają wir i zmniejszają opór o kilka procent – wyłącz je i porównaj liczby.",
            )
            .focus(Part::Wing)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
                p.thrust = 0.5;
            })
            .tl(TlMode::Vortex)
            .e(EP::WCl, 1.2)
            .ctl(Ctl::Slider { field: Field::E(EP::WCl), label: "Współczynnik CL", min: 0.3, max: 1.6, unit: "", scale: 1.0 })
            .ctl(Ctl::Toggle { field: Field::E(EP::Winglets), label: "Winglety" })
            .ctl(Ctl::Toggle { field: Field::E(EP::WFollow), label: "Samolot w śladzie" })
            .ctl(Ctl::Choice { field: Field::E(EP::WCam), label: "Ujęcie", options: VORTEX_CAM })
            .spot([31.0, 1.5, 32.0]),
        ],
    }
}

fn engine() -> Module {
    super::engine_tabs::engine()
}

fn tail() -> Module {
    Module {
        id: "usterzenie",
        title: "Usterzenie",
        summary: "Stateczniki i stery, trzy osie obrotu samolotu",
        icon: icon::ARROWS_OUT_CARDINAL,
        part: Some(Part::Tail),
        elements: super::elements::tail(),
        tabs: vec![
            Tab::new(
                "Usterzenie w ruchu",
                view([60.0, 30.0, 30.0], [25.0, 3.0, 9.0]),
                "Samolotem kieruje się, obracając go wokół **trzech osi**. Każdą obsługuje inny ster:

**lotki** na skrzydłach – przechylanie na boki, **ster wysokości** na usterzeniu poziomym – nos w górę i w dół, **ster kierunku** na stateczniku pionowym – nos w lewo i w prawo.

Animacja pokazuje wszystkie po kolei. W A350 pilot nie porusza nimi linkami: ruch sidesticka trafia do komputerów, a te sterują siłownikami (to tzw. **fly-by-wire**, czyli sterowanie „po kablu”).

Poszycie ogona jest tu prześwietlone. W środku widać **siłowniki** sterów (fioletowe) oraz **oś obrotu** i **śrubę trymera**, którymi przestawia się cały statecznik poziomy. W animacji statecznik przez cały czas powoli się przestawia.",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
                p.tail_open = true;
            })
            .auto(Anim::ControlsCycle)
            .spot([32.0, 6.0, 0.0]),
            Tab::new(
                "Trzy osie i trzy stery",
                view([64.0, 26.0, 52.0], [2.0, 0.0, 0.0]),
                "Samolot jest w locie. Wychyl każdy ster suwakiem: najpierw rusza się sam ster, a chwilę później obraca się cały samolot.

**Przechylenie** – lotki pracują przeciwnie na obu skrzydłach. **Pochylenie** – ster wysokości unosi albo opuszcza ogon, więc nos idzie w drugą stronę. **Odchylenie** – ster kierunku spycha ogon w bok, a nos obraca się w przeciwną stronę.",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
            })
            .ctl(Ctl::Slider { field: Field::Roll, label: "Przechylenie (lotki)", min: -1.0, max: 1.0, unit: "°", scale: 25.0 })
            .ctl(Ctl::Slider { field: Field::Pitch, label: "Pochylenie (ster wysokości)", min: -1.0, max: 1.0, unit: "°", scale: 25.0 })
            .ctl(Ctl::Slider { field: Field::Yaw, label: "Odchylenie (ster kierunku)", min: -1.0, max: 1.0, unit: "°", scale: 30.0 })
            .spot([4.0, 2.0, 0.0]),
            Tab::new(
                "Lotki i odchylenie niekorzystne",
                view([52.0, 60.0, 26.0], [-2.0, 0.0, 0.0]),
                "Żeby skręcić, samolot musi się **przechylić** – jak rowerzysta na zakręcie. Wtedy siła, która go niesie, ciągnie go trochę w bok i samolot zakręca. Pilot przechyla samolot **lotkami**: skrzydło z lotką opuszczoną w dół unosi się, a skrzydło z lotką podniesioną opada.

Jest jednak haczyk. Skrzydło, które mocniej niesie, jest też mocniej hamowane przez powietrze (pomarańczowe strzałki). Dlatego na początku przechylania nos samolotu ucieka na chwilę w stronę **przeciwną** do zakrętu – widać to względem przerywanej linii kierunku lotu. To **odchylenie niekorzystne**.

Konstruktorzy zmniejszają ten efekt: lotki wychylają się w górę bardziej niż w dół, pomagają im spojlery, a ster kierunku sam wychyla się w stronę zakrętu. Pilot sprawdza to na wskaźniku z **kulką**: gdy kulka wychodzi ze środka, samolot leci lekko bokiem.",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
                p.thrust = 0.6;
            })
            .tl(TlMode::Adverse)
            .ctl(Ctl::Slider { field: Field::E(EP::Ail), label: "Wychylenie lotek (sidestick)", min: -1.0, max: 1.0, unit: "", scale: 1.0 })
            .ctl(Ctl::Choice { field: Field::E(EP::YawMode), label: "Sposób sterowania", options: crate::tl::YAW_MODE_OPTS })
            .spot(crate::model::a350::wing_pt(27.5, 0.92, true).to_array()),
            Tab::new(
                "Statecznik poziomy",
                view([46.0, 12.0, 20.0], [30.0, 1.0, 4.0]),
                "Środek ciężkości samolotu leży przed miejscem, w którym działa siła nośna skrzydeł, więc samolot ma naturalną skłonność do opadania nosem. **Statecznik poziomy** z tyłu lekko dociska ogon w dół i równoważy tę skłonność – jak ciężarek na drugim końcu huśtawki.

Cały statecznik może się powoli przestawiać (tzw. trymowanie), żeby utrzymać równowagę, gdy zmienia się rozkład masy – np. ubywa paliwa. Obraca się na osi przy tylnej belce, a przednią krawędź podnosi albo opuszcza długa **śruba** z silnikiem na dole (widać ją przez prześwietlone poszycie). **Ster wysokości** na jego tylnej krawędzi służy do szybkich zmian i obraca się razem ze statecznikiem.",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
                p.tail_open = true;
            })
            .ctl(Ctl::Slider { field: Field::Trim, label: "Przestawienie statecznika (nos w górę +)", min: -1.0, max: 1.0, unit: "°", scale: 5.0 })
            .ctl(Ctl::Slider { field: Field::Pitch, label: "Ster wysokości (nos w górę +)", min: -1.0, max: 1.0, unit: "°", scale: 25.0 })
            .spot([32.0, 1.6, 5.0]),
            Tab::new(
                "Równowaga momentów",
                view([-3.0, -1.0, 98.0], [-3.0, -2.0, 0.0]),
                "Gdy samolot leci równo, wszystkie siły, które go obracają, muszą się znosić – jak na huśtawce, na której dwie osoby siedzą w takich odległościach, że deska stoi poziomo. Ciężar samolotu działa w jego **środku ciężkości**, a siła nośna skrzydła – w punkcie nieco za nim. Do tego wygięte skrzydło samo z siebie lekko „kręci” nosem w dół.

Resztę wyrównuje **poziomy statecznik** na końcu długiego kadłuba. W typowym samolocie dociska on ogon **w dół**, więc skrzydło musi nieść trochę więcej niż sam ciężar samolotu. Im bardziej z przodu jest środek ciężkości, tym mocniej statecznik musi dociskać – a to kosztuje trochę dodatkowego oporu i paliwa.

Ważny jest **punkt neutralny** – fioletowy znacznik na skali pod samolotem. Dopóki środek ciężkości leży przed nim, samolot jest stabilny: gdy nos sam się uniesie, powstaje siła, która go opuszcza z powrotem. Odległość między tymi punktami to **zapas stabilności**. Przesuń suwak za punkt neutralny i zobacz, co dzieje się na wykresie. (Odległości podajemy w procentach tzw. średniej cięciwy – umownej „szerokości” skrzydła, w skrócie SCA.)",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
                p.thrust = 0.6;
            })
            .tl(TlMode::Balance)
            .ctl(Ctl::Slider { field: Field::E(EP::Cg), label: "Środek ciężkości (% SCA)", min: 5.0, max: 60.0, unit: "%", scale: 1.0 })
            .spot((crate::model::a350::htp_pt(5.0, 0.88) + glam::Vec3::Y).to_array()),
            Tab::new(
                "Podmuch: stateczność dynamiczna",
                view([-2.0, 1.0, 88.0], [-2.0, -1.0, 0.0]),
                "Stabilny samolot po zaburzeniu wraca do równowagi. Ale w jaki sposób? Szybko i bez kołysania, z kilkoma gasnącymi wahnięciami, a może wcale? To opisuje **stateczność dynamiczna**.

Co kilka sekund samolot wpada w **podmuch od dołu** – smugi powietrza uderzają w niego z dołu. Gdy środek ciężkości jest z przodu, samolot wraca szybko i „sztywno”. Gdy przesuwasz go do tyłu, wahania stają się wolniejsze i dłużej trwają. Za punktem neutralnym (48%) każde zaburzenie **narasta** i samolot sam się nie uspokoi. Ten sam ruch widać na sztucznym horyzoncie w kokpicie.

W A350 przez cały czas pracuje komputerowy system sterowania (**fly-by-wire**): po każdym podmuchu sam wychyla ster wysokości, lotki, spojlery i ster kierunku, a pilot nie musi ruszać sidesticka. Widać to na ekranie F/CTL, który pokazuje wychylenia sterów. Wyłącz go, żeby zobaczyć „gołe” zachowanie samolotu: nos wraca do poprzedniego położenia sam, przechylenie zostaje, a nos kiwa się na boki. Myśliwce, np. F-16, projektuje się celowo jako niestabilne – są przez to zwrotniejsze, ale bez komputera nie dałoby się nimi latać.",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
                p.thrust = 0.6;
            })
            .tl(TlMode::Gust)
            .ctl(Ctl::Slider { field: Field::E(EP::Cg), label: "Środek ciężkości (% SCA)", min: 10.0, max: 60.0, unit: "%", scale: 1.0 })
            .ctl(Ctl::Toggle { field: Field::E(EP::Fbw), label: "Stabilizacja komputerowa (fly-by-wire)" })
            .spot([-26.0, 4.0, 2.4]),
            Tab::new(
                "Fugoida – długie wahania",
                view([40.0, 6.0, 175.0], [40.0, 0.0, 0.0]),
                "Samolot wytrącony z równowagi wraca do niej dwoma rodzajami ruchu. Pierwszy to szybkie kiwnięcie nosem po podmuchu – gaśnie w kilka sekund. Drugi, nazywany **fugoidą**, jest bardzo powolny: jedno pełne wahnięcie trwa minutę albo dłużej. Samolot nie kiwa się wtedy nosem – zmienia się jego prędkość i wysokość.

Co jakiś czas samolot dostaje lekkiego „kopniaka”, np. od podmuchu z przodu. Z nadmiarem prędkości skrzydła niosą mocniej, więc samolot łagodnie się wznosi. Wspinając się, zwalnia, więc skrzydła niosą słabiej – samolot zaczyna schodzić i znów przyspiesza. I tak w kółko. Na **szczycie** fali leci najwolniej, w **dołku** najszybciej – tak jak wahadło albo wagonik kolejki górskiej. Za samolotem rysuje się jego tor; w pionie jest powiększony, bo prawdziwe wahania to kilkadziesiąt metrów na odcinku wielu kilometrów.

Im szybciej leci samolot, tym dłuższe są te wahania, a im lepiej szybuje, tym wolniej gasną: szybowiec kołysze się długo, cegła – krótko. W A350 autopilot i komputery tłumią fugoidę, zanim pasażerowie cokolwiek poczują. Na sztucznym horyzoncie i taśmach prędkości i wysokości widać, jak delikatny to ruch.",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
                p.thrust = 0.6;
            })
            .tl(TlMode::Phugoid)
            .ctl(Ctl::Slider { field: Field::E(EP::Vel), label: "Prędkość lotu", min: 250.0, max: 950.0, unit: "km/h", scale: 1.0 })
            .ctl(Ctl::Slider { field: Field::E(EP::Ld), label: "Doskonałość L/D", min: 4.0, max: 40.0, unit: "", scale: 1.0 })
            .spot([-8.0, 4.4, 2.6]),
            Tab::new(
                "Statecznik pionowy",
                view([60.0, 14.0, -18.0], [32.0, 6.0, 0.0]),
                "Wysoki **statecznik pionowy** działa jak lotka strzały: gdy samolot zaczyna obracać się nosem w bok, napływające powietrze naciska na płetwę i ustawia samolot z powrotem.

**Ster kierunku** jest najważniejszy, gdy jeden silnik przestanie działać – drugi, pracujący, ciągnie samolot w bok, a ster kierunku to równoważy. Dlatego statecznik dwusilnikowego samolotu jest tak duży.",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
            })
            .ctl(Ctl::Slider { field: Field::Yaw, label: "Ster kierunku (nos w lewo +)", min: -1.0, max: 1.0, unit: "°", scale: 30.0 })
            .spot([34.0, 9.0, 0.0]),
            Tab::new(
                "Wznios i statecznik pionowy",
                view([88.0, 20.0, 12.0], [0.0, 0.0, 7.0]),
                "Samolot sam wraca do prostego lotu po zaburzeniu dzięki dwóm sprytnym rozwiązaniom. Każde pokazuje osobne doświadczenie – przełączasz je w ustawieniach. Co 8 sekund podmuch wytrąca samolot, a wykres w ramce pokazuje, czy i jak szybko wraca.

**Przechylenie – wznios** (widok od tyłu). Gdy podmuch przechyli samolot, ten zaczyna się zsuwać w bok, w stronę opuszczonego skrzydła, a powietrze napływa na niego z ukosa (smugi płyną skośnie). Jeśli skrzydła są uniesione ku końcom w literę V – to właśnie **wznios** – ten boczny napływ sprawia, że opuszczone skrzydło niesie mocniej, a uniesione słabiej. Samolot sam się wypoziomuje. Skrzydła na górze kadłuba działają podobnie jak wznios, a na dole – osłabiają ten efekt. Dlatego A350, ze skrzydłami na dole kadłuba, ma wyraźny wznios, a duże samoloty transportowe ze skrzydłami na górze – skrzydła opuszczone ku końcom.

**Odchylenie – statecznik pionowy** (widok z góry). Gdy podmuch obróci nos w bok, powietrze napływa na samolot z ukosa. Statecznik, daleko za środkiem ciężkości, dostaje wtedy boczne pchnięcie, które obraca nos z powrotem pod wiatr – tak samo ustawia się chorągiewka albo strzała z lotkami. Przód kadłuba działa odwrotnie i chce obracać nos dalej. Zmniejsz statecznik poniżej ok. 0,35 – kadłub przeważy i samolot ustawi się bokiem.",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
                p.thrust = 0.6;
            })
            .tl(TlMode::Lateral)
            .ctl(Ctl::Choice { field: Field::E(EP::Exp), label: "Doświadczenie", options: crate::tl::EXP_OPTS })
            .ctl(Ctl::Slider { field: Field::E(EP::Dih), label: "Wznios skrzydeł (przechylenie)", min: -6.0, max: 10.0, unit: "°", scale: 1.0 })
            .ctl(Ctl::Choice { field: Field::E(EP::Layout), label: "Położenie skrzydła (przechylenie)", options: crate::tl::LAYOUT_OPTS })
            .ctl(Ctl::Slider { field: Field::E(EP::Fin), label: "Wielkość statecznika pionowego (odchylenie)", min: 0.0, max: 2.0, unit: "", scale: 1.0 })
            .spot((crate::tl::vtp_ac() + glam::Vec3::new(0.0, 1.5, 0.6)).to_array()),
            Tab::new(
                "Masa i wyważenie",
                view([0.0, 18.0, 92.0], [-3.0, -1.0, 0.0]),
                "Wszystko, co mówiliśmy o stabilności, zależy od tego, gdzie leży **środek ciężkości**. Dlatego przed każdym lotem powstaje **arkusz załadunkowy**: zestawienie, ile waży każdy element (pasażerowie, bagaż, ładunek, paliwo) i gdzie się znajduje. Z niego wynika masa samolotu i położenie środka ciężkości. Pasażerów (kropki) i ładunek w ładowniach widać „przez” poszycie.

Środek ciężkości musi leżeć w dopuszczalnym obszarze – na wykresie to **obwiednia**. Nie może być za bardzo z przodu, bo przy lądowaniu stery nie dałyby rady podnieść nosa. Nie może być za bardzo z tyłu, bo samolot stałby się niestabilny. Sprawdza się dwa stany: bez paliwa i na starcie – bo w czasie lotu paliwo się spala, a środek ciężkości przesuwa.

Spróbuj posadzić wszystkich pasażerów z tyłu przy pustej przedniej ładowni. Właśnie dlatego w pustawym samolocie załoga czasem prosi kogoś o przesiadkę. Od położenia środka ciężkości zależy też ustawienie **trymera** statecznika do startu.",
            )
            .focus(Part::Tail)
            .tl(TlMode::Mass)
            .ctl(Ctl::Slider { field: Field::E(EP::PaxF), label: "Pasażerowie z przodu – pierwsza klasa i biznes", min: 0.0, max: 58.0, unit: "", scale: 1.0 })
            .ctl(Ctl::Slider { field: Field::E(EP::PaxR), label: "Pasażerowie z tyłu – premium i ekonomiczna", min: 0.0, max: 180.0, unit: "", scale: 1.0 })
            .ctl(Ctl::Slider { field: Field::E(EP::CargoF), label: "Przedni luk bagażowy", min: 0.0, max: 25000.0, unit: "t", scale: 0.001 })
            .ctl(Ctl::Slider { field: Field::E(EP::CargoR), label: "Tylny luk bagażowy", min: 0.0, max: 20000.0, unit: "t", scale: 0.001 })
            .ctl(Ctl::Slider { field: Field::E(EP::Load), label: "Paliwo", min: 0.0, max: 125000.0, unit: "t", scale: 0.001 })
            .spot([-12.0, 3.9, 2.8]),
        ],
    }
}

fn gear() -> Module {
    Module {
        id: "podwozie",
        title: "Podwozie",
        summary: "Goleń z amortyzatorem, sześć kół, chowanie i hamulce",
        icon: icon::CIRCLES_THREE,
        part: Some(Part::Gear),
        elements: super::elements::gear(),
        tabs: vec![
            Tab::new(
                "Podwozie z bliska",
                view([11.0, -4.6, 22.0], [-11.0, -4.4, 3.0]),
                "Podwozie główne to dwie **golenie** – mocne nogi z amortyzatorem – a na dole każdej **wózek** z sześcioma kołami ustawionymi w trzech parach. Rozłożenie ciężaru na wiele kół chroni nawierzchnię lotniska.

Pod nosem stoi **podwozie przednie** z dwoma kołami. Można nim skręcać, gdy samolot kołuje po lotnisku.",
            )
            .focus(Part::Gear)
            .spot([1.3, -3.4, 6.0]),
            Tab::new(
                "Amortyzator",
                view([10.5, -4.9, 13.5], [1.3, -4.3, 5.37]),
                "W każdej goleni jest **amortyzator**: cylinder wypełniony sprężonym azotem i olejem. Gdy goleń przyjmuje ciężar, błyszczące **tłoczysko** wsuwa się w cylinder, gaz się ściska i odpycha coraz mocniej – działa jak sprężyna.

Olej przeciska się przy tym przez małe otwory i stawia opór – zamienia energię uderzenia w ciepło. Dzięki temu samolot po przyziemieniu nie podskakuje, tylko łagodnie siada. **Nożyce** z przodu goleni pozwalają tłoczysku wsuwać się i wysuwać, ale nie obracać.

Animacja pokazuje przyziemienie: koła zbliżają się do pasa z wysuniętymi amortyzatorami, dotykają go, tłoczyska wsuwają się głęboko, a po kilku gasnących wahaniach goleń przyjmuje ciężar samolotu. Potem pilot opuszcza nos, aż przednie koło dotknie pasa. Na ekranie lotu (PFD) w kokpicie widać pochylenie i wysokość nad pasem.

Po wyłączeniu animacji suwak zmienia obciążenie: 0% – koła ledwo dotykają pasa (np. tuż przed oderwaniem), 100% – postój, 200% – twarde lądowanie.",
            )
            .focus(Part::Gear)
            .tl(TlMode::Shock)
            .ctl(Ctl::Toggle { field: Field::E(EP::GLand), label: "Lądowanie (animacja)" })
            .ctl(Ctl::Slider { field: Field::E(EP::GLoad), label: "Obciążenie goleni", min: 0.0, max: 200.0, unit: "%", scale: 1.0 })
            .spot([1.9, -3.5, 5.45]),
            Tab::new(
                "Chowanie i wypuszczanie",
                view([20.0, -3.2, 30.0], [-6.0, -3.6, 1.5]),
                "Zaraz po starcie pilot chowa podwozie – wystające koła i nogi stawiałyby ogromny opór. Golenie główne składają się **do środka**, pod kadłub, a przednia – **do przodu**. Wnęki zamykają się klapami.

Przed lądowaniem podwozie wypuszcza się kilka kilometrów przed pasem. Gdyby zawiodła hydraulika, koła opadną same pod własnym ciężarem, a pęd powietrza dopchnie je do zablokowania.",
            )
            .focus(Part::Gear)
            .plane(|p| p.air = 1.0)
            .ctl(Ctl::Slider { field: Field::GearUp, label: "Podwozie (0 – wypuszczone, 1 – schowane)", min: 0.0, max: 1.0, unit: "%", scale: 100.0 })
            .ctl(Ctl::Play { label: "Schowaj i wypuść", anim: Anim::GearCycle })
            .spot([-2.0, -3.6, 2.0]),
            Tab::new(
                "Koła i hamulce",
                view([-6.0, -4.6, 12.0], [1.3, -5.3, 5.37]),
                "Opony mają ok. **1,4 m** średnicy i są pompowane azotem do ciśnienia ok. **15 barów** – ponad sześć razy więcej niż w samochodzie. Azot nie zawiera wilgoci ani tlenu, więc opona nie zapali się od gorących hamulców.

Hamulce są w każdym kole głównym: pakiet tarcz z węgla, który przy hamowaniu po lądowaniu rozgrzewa się do kilkuset stopni. **Autobrake** – automatyczne hamowanie – sam dobiera siłę hamowania do wybranego przez pilota poziomu.",
            )
            .focus(Part::Gear)
            .spot([1.3, -4.6, 4.0]),
            Tab::new(
                "Hamulce i autobrake",
                view([-12.0, -3.6, 25.0], [-1.5, -5.0, 3.0]),
                "Hamują tylko koła **główne** – wszystkie dwanaście. W każdym jest zestaw tarcz z **kompozytu węglowego**: lekkiego i odpornego na bardzo wysoką temperaturę. Hamowanie zamienia energię pędzącego samolotu w ciepło – tarcze nagrzewają się do kilkuset stopni i potem długo stygną.

Przed lądowaniem pilot wybiera siłę **automatycznego hamowania** (autobrake): po przyziemieniu samolot sam hamuje równo, z wybraną siłą. A350 potrafi też hamować tak, żeby zatrzymać się akurat przy wybranym zjeździe z pasa (system BTV). Osobny układ pilnuje, żeby żadne koło się nie zablokowało – jak ABS w samochodzie.

Animacja zaczyna się w chwili przyziemienia. Hamulce ruszają razem ze spojlerami, ok. sekundę później, a hamowanie narasta płynnie. Patrz na ekran kół (WHEEL): temperatury hamulców rosną, a tarcze w kołach zaczynają się żarzyć.",
            )
            .focus(Part::Gear)
            .tl(TlMode::Brakes)
            .ctl(Ctl::Choice { field: Field::E(EP::GAb), label: "Autobrake", options: crate::gl::AB_OPTS })
            .spot([-0.2, -5.2, 5.95]),
            Tab::new(
                "Sterowanie na ziemi",
                view([-76.0, 168.0, -58.0], [-4.0, -6.0, 6.0]),
                "Na ziemi samolot skręca **przednim kołem**. Pilot obraca małą kierownicą z boku fotela (tiller) – przednie koło skręca nawet o ok. 70°. Przy większej prędkości, np. na pasie startowym, wystarczają pedały, które skręcają koło tylko o kilka stopni.

W A350-1000 w ciasnych zakrętach skręcają też **tylne osie podwozia głównego** – w przeciwną stronę. Opony mniej się wtedy ścierają, a koła nie szorują bokiem po nawierzchni.

Samolot nie umie jechać do tyłu. Zawracając, obraca się wokół punktu leżącego na przedłużeniu nieskręcających osi podwozia głównego – nawet przy pełnym skręcie przednie koło zatacza łuk o promieniu ok. 33 m. Dlatego pilot najpierw podjeżdża pod przeciwną krawędź pasa, a dopiero potem skręca kierownicę do oporu.

Ustaw suwakiem skręt koła (w lewo albo w prawo) i wybierz pas – od razu zobaczysz, czy samolot się zmieści, a animacja pokaże cały zawrót. Przerywane linie to przewidywany tor kół i końcówek skrzydeł, a pomarańczowe – wymagany przepisami zapas 4,5 m od krawędzi. Jeśli któreś koło zjedzie na trawę, samolot staje, a miejsce zaznacza czerwone kółko. A350-1000 potrzebuje do zawrócenia ok. 60 m nawierzchni – na pasie szerokości 45 m musi użyć **zatoczki do zawracania** na końcu pasa.",
            )
            .focus(Part::Gear)
            .tl(TlMode::Steer)
            .ctl(Ctl::Slider { field: Field::E(EP::GTiller), label: "Skręt koła przedniego (tiller): ← prawo · lewo →", min: -70.0, max: 70.0, unit: "°", scale: 1.0 })
            .ctl(Ctl::Choice { field: Field::E(EP::GLvl), label: "Pas", options: crate::gl::LVL_OPTS })
            .ctl(Ctl::Toggle { field: Field::E(EP::GHint), label: "Przewidywany tor" })
            .spot([-31.8, -4.4, 0.8]),
        ],
    }
}

/// Zakładka drzwi: przebieg etapami (rusza sam, kamera przelatuje do etapów).
fn door_tab(title: &'static str, text: &'static str, m: DoorMode) -> Tab {
    let v = crate::dr::views(m)[0];
    let mut t = Tab::new(title, view(v.0.to_array(), v.1.to_array()), text).focus(Part::Doors);
    t.story = Some(crate::story::Story::Door(m));
    t.ctl(Ctl::Run { field: Field::E(EP::Run), label: "Rozpocznij", label_on: "Zatrzymaj" })
}

fn doors() -> Module {
    Module {
        id: "drzwi",
        title: "Drzwi i ewakuacja",
        summary: "Drzwi typu korek, otwieranie, zjeżdżalnie i ewakuacja w 90 sekund",
        icon: icon::DOOR_OPEN,
        part: Some(Part::Doors),
        elements: super::elements::doors(),
        tabs: vec![
            Tab::new(
                "Drzwi pasażerskie",
                view([-22.0, 0.6, 12.0], [-29.0, -0.2, 2.8]),
                "A350-1000 ma po każdej stronie **cztery pary drzwi** – razem osiem. Te same drzwi służą na co dzień do wsiadania i obsługi (catering, sprzątanie), a w razie wypadku – do ewakuacji. Każde mają okienko, przez które załoga przed otwarciem sprawdza, czy na zewnątrz nie ma ognia albo wody.

Drzwi są szersze od zwykłych drzwi w domu (ok. **1 m**) i ważą ponad 100 kg, ale otwiera się je jedną ręką – ciężar równoważą sprężyny i siłowniki.",
            )
            .focus(Part::Doors)
            .spot([-30.4, 1.2, 3.0]),
            door_tab(
                "Jak otwierają się drzwi",
                "Drzwi samolotu to tzw. **drzwi korkowe**: są odrobinę większe od otworu i od środka opierają się o ograniczniki w ramie. Żeby je otworzyć, trzeba je najpierw **unieść** – wtedy ich ograniczniki przechodzą ponad ogranicznikami ramy. Dopiero potem drzwi wychodzą na zewnątrz i obracają się do przodu, wzdłuż kadłuba.

Przebieg rusza sam i pokazuje drzwi 2L krok po kroku – kamera przelatuje do każdego etapu, a opis pojawia się na dole. **„Jeszcze raz”** w górnym pasku powtarza całość.",
                DoorMode::Open,
            )
            .spot([PAX_DOORS[1] + 0.4, -1.2, 3.1]),
            door_tab(
                "Uzbrajanie zjeżdżalni",
                "Każde drzwi mają na dole złożoną **zjeżdżalnię** w pojemniku. Przed wypchnięciem samolotu załoga ją **uzbraja**: przestawia dźwignię na ARMED, a ta przekłada metalowy **drążek** zjeżdżalni do uchwytów w podłodze. Od tej chwili otwarcie drzwi wyciągnie zjeżdżalnię na zewnątrz.

Patrzysz od środka kabiny na drzwi 2L. Po przylocie, zanim drzwi zostaną otwarte, załoga je **rozbraja** – dlatego słychać komunikat „drzwi rozbroić, sprawdzić”.",
                DoorMode::Arm,
            )
            .spot([PAX_DOORS[1], -0.6, 2.6]),
            door_tab(
                "Zjeżdżalnia awaryjna",
                "Ewakuacja na ziemi przez uzbrojone drzwi 2L. Członek załogi patrzy przez okienko, czy na zewnątrz nie ma ognia, i podnosi dźwignię. **Siłownik** z butlą gazu otwiera ciężkie drzwi w ok. 2 sekundy, a drążek trzymany w podłodze wyciąga pakiet zjeżdżalni.

Butla napełnia zjeżdżalnię, a dysze zasysają przy tym powietrze z otoczenia – po ok. **6 sekundach** zjeżdżalnia jest gotowa, a wzdłuż jej brzegów zapalają się światła. Ma dwa tory, a na wodzie służy jako tratwa.",
                DoorMode::Slide,
            )
            .spot([PAX_DOORS[1] + 1.0, -3.6, 6.0]),
            door_tab(
                "Ewakuacja w 90 sekund",
                "Kapitan ogłasza ewakuację. Uzbrojone drzwi otwierają się kolejno, a **osiem zjeżdżalni** napełnia się jednocześnie. Pasażerowie wskakują na nie bez zatrzymywania się, bez bagażu – przez każde drzwi może wyjść ok. **110 osób**.

Przepisy wymagają, żeby wszyscy pasażerowie mogli opuścić samolot w **90 sekund**, korzystając tylko z połowy wyjść. Każdy nowy typ samolotu musi to udowodnić w prawdziwej próbie, z setkami ochotników, w ciemności i z bagażami porozrzucanymi w przejściach.",
                DoorMode::Evac,
            )
            .spot([-6.0, -4.0, 9.0]),
            door_tab(
                "Drzwi w locie",
                "W locie drzwi **nie da się otworzyć**, nawet siłą kilku osób. Powietrze w kabinie ma wyższe ciśnienie niż na zewnątrz i dociska drzwi do ograniczników ramy z siłą ok. **12 ton** – tak jak korek wciskany od środka w butelkę. Żeby wyjść, trzeba by najpierw unieść drzwi i wciągnąć je do środka, a na to ciśnienie nie pozwala.

Dodatkowo w locie mechanizm blokuje specjalny zamek, który zwalnia się dopiero na ziemi.",
                DoorMode::Press,
            )
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
                p.thrust = 0.6;
            })
            .spot([PAX_DOORS[1], 0.9, 2.4]),
        ],
    }
}

const NAV_VIEW: &[(&str, f32)] = &[("przecina drogę z prawej na lewo", 0.0), ("przecina drogę z lewej na prawo", 1.0), ("leci prosto na ciebie", 2.0), ("oddala się od ciebie", 3.0), ("sektory świateł – widok z góry", 4.0)];

fn lights() -> Module {
    Module {
        id: "swiatla",
        title: "Światła zewnętrzne",
        summary: "Pozycyjne, beacon i strobo, reflektory lądowania i kołowania, reflektor skrzydła i logo – nocą",
        icon: icon::LIGHTBULB,
        part: Some(Part::Lights),
        elements: super::elements::lights(),
        tabs: vec![
            Tab::new(
                "Światła samolotu nocą",
                view([-62.0, 20.0, 62.0], [2.0, -3.0, 0.0]),
                "Nocą samolot musi być widoczny z daleka, a inni piloci muszą od razu rozpoznać, w którą stronę leci. Każde światło ma swoją rolę i swoje miejsce: kolorowe na końcach skrzydeł, białe z tyłu, migające czerwone na grzbiecie i brzuchu, a jasne białe błyski na końcach skrzydeł i ogonie.

Przejdź po zakładkach albo przełączaj światła sam.",
            )
            .focus(Part::Lights)
            .night()
            .plane(|p| {
                p.nav = true;
                p.beacon = true;
                p.strobe = true;
                p.logo = true;
            })
            .ctl(Ctl::Toggle { field: Field::Nav, label: "Pozycyjne (NAV)" })
            .ctl(Ctl::Toggle { field: Field::Beacon, label: "Beacon – czerwone migające" })
            .ctl(Ctl::Toggle { field: Field::Strobe, label: "Stroboskopy – białe błyski" })
            .ctl(Ctl::Toggle { field: Field::Landing, label: "Reflektory lądowania" })
            .ctl(Ctl::Toggle { field: Field::Night, label: "Noc" })
            .spot([-2.0, 4.0, 0.0]),
            Tab::new(
                "Światła pozycyjne (NAV)",
                view([-30.0, 6.0, 170.0], [-2.0, 0.0, 0.0]),
                "Nocą z samolotu widać tylko jego światła. Żeby pilot innego samolotu wiedział, w którą stronę lecimy, **światła pozycyjne** świecą tylko w wyznaczonych kierunkach (sektorach): **czerwone** na końcu lewego skrzydła – od nosa 110° w lewo, **zielone** na prawym – 110° w prawo, a **białe** z tyłu – 140° do tyłu. Sektory prawie na siebie nie zachodzą.

Patrzysz z kokpitu innego samolotu, nocą. Widzisz **czerwone**? To jego lewy bok – leci z prawej na lewo. **Zielone** – prawy bok, leci z lewej na prawo. **Czerwone i zielone naraz** – leci prosto na ciebie. **Tylko białe** – oddala się. Mapka w ramce pokazuje z góry, w który sektor patrzysz. Tak samo oznakowane są statki.

Światła pozycyjne włącza przełącznik **NAV** na panelu górnym. Są zapalone zawsze, gdy samolot ma prąd – także na postoju.",
            )
            .focus(Part::Lights)
            .night()
            .tl(TlMode::LNav)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
            })
            .ctl(Ctl::Choice { field: Field::E(EP::LView), label: "Samolot przed tobą", options: NAV_VIEW })
            .spot([4.3, 0.6, 31.5]),
            Tab::new(
                "Beacon i strobo",
                view([-26.0, 24.0, 60.0], [2.0, -1.0, 0.0]),
                "Światła ostrzegawcze błyskają, bo błysk przyciąga wzrok dużo lepiej niż stałe światło. Czerwone **beacony** na grzbiecie i pod brzuchem błyskają mniej więcej raz na sekundę. Piloci zapalają je tuż przed wypchnięciem i uruchomieniem silników. Dla ludzi na płycie to znak: silniki pracują albo zaraz ruszą – trzymaj się z daleka.

Białe **stroboskopy** na końcach skrzydeł błyskają podwójnie, a na ogonie – pojedynczo. Są tak jasne, że na ziemi oślepiałyby innych, więc świecą dopiero na pasie startowym i w powietrzu. W położeniu **AUTO** zapalają się same, gdy koła oderwą się od ziemi – wyłącz „Samolot w powietrzu” i zobacz.

Wykres w ramce pokazuje rytm błysków, a przełączniki świateł są na panelu nad głowami pilotów w kokpicie.",
            )
            .focus(Part::Lights)
            .night()
            .tl(TlMode::LAnti)
            .ctl(Ctl::Toggle { field: Field::E(EP::LAir), label: "Samolot w powietrzu" })
            .spot([-2.0, 3.6, 0.0]),
            Tab::new(
                "Reflektory lądowania",
                view([58.0, 22.0, 46.0], [-60.0, 2.0, 0.0]),
                "Lądowanie nocą. Dwa **reflektory lądowania** w przedniej krawędzi skrzydeł przy kadłubie oświetlają pas przed samolotem – im niżej samolot, tym jaśniejsza plama światła na pasie. Gdy samolot zwolni do prędkości kołowania, załoga gasi reflektory lądowania i zapala reflektor kołowania na przedniej goleni.

Do pasa prowadzą **światła podejścia** – „biegnący” błysk wskazuje, gdzie zaczyna się pas. Zielone światła oznaczają **początek pasa**, białe – jego krawędzie i środek. Z lewej świecą cztery lampy **PAPI**, które mówią pilotowi, czy schodzi pod właściwym kątem: dwie białe i dwie czerwone – dobrze; więcej białych – za wysoko; więcej czerwonych – za nisko.

Reflektory lądowania zapala się przy starcie i przy zniżaniu poniżej ok. 3 km: wtedy samolot lepiej widzą inni piloci – i ptaki. We mgle bywa odwrotnie: odbite światło oślepia, więc pilot może je zgasić.",
            )
            .focus(Part::Lights)
            .night()
            .tl(TlMode::LLand)
            .spot([3.4, -1.0, 4.6]),
            Tab::new(
                "Kołowanie i zjazd z pasa",
                view([46.0, 26.0, 52.0], [-45.0, -6.0, -10.0]),
                "Po wylądowaniu samolot zwalnia i skręca z pasa na drogę kołowania. Na przedniej goleni świeci **reflektor kołowania** – szeroka wiązka przed samolotem – a dwa **reflektory zjazdu z pasa** oświetlają ukośnie boki zakrętu, tam, gdzie samolot zaraz skręci.

Przed startem pilot włącza jeszcze wąski, daleko sięgający **reflektor startowy**. Wszystkie reflektory na goleni chowają się razem z podwoziem, więc po starcie gasną same. Przed stanowiskiem pilot je wyłącza, żeby nie oślepiać obsługi naziemnej.

Gdy samolot zjedzie z pasa, załoga gasi reflektory zjazdu – zobacz, jak znika światło po bokach.",
            )
            .focus(Part::Lights)
            .night()
            .tl(TlMode::LTaxi)
            .spot([-31.9, -4.0, -1.2]),
            Tab::new(
                "Oświetlenie skrzydła",
                view([-13.0, 1.8, 5.2], [0.0, -1.6, 13.0]),
                "Patrzymy przez okno kabiny na lewe skrzydło – nocą, w chmurze. Na boku kadłuba przed skrzydłem jest **reflektor skrzydła**. Oświetla **przednią krawędź skrzydła** i **wlot silnika** – miejsca, na których lód osadza się najpierw.

Załoga zapala go na chwilę, żeby sprawdzić, czy na skrzydle jest lód i czy działa ogrzewanie przeciw oblodzeniu. Na początku reflektor jest zgaszony – skrzydła prawie nie widać i lód łatwo przegapić. Po chwili pilot włącza go przełącznikiem **WING** na panelu górnym. Płatki śniegu błyszczą tylko w świetle reflektora – widać, dokąd on świeci.",
            )
            .focus(Part::Lights)
            .night()
            .tl(TlMode::LWing)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
            })
            .ctl(Ctl::Toggle { field: Field::E(EP::LIce), label: "Lód na krawędzi natarcia" })
            .ctl(Ctl::Toggle { field: Field::E(EP::LSnow), label: "Lot w chmurze ze śniegiem" })
            .spot([-12.1, 1.0, 3.4]),
            Tab::new(
                "Światła logo",
                view([54.0, 5.0, 34.0], [25.0, 4.0, 0.0]),
                "Na górze poziomych „skrzydełek” ogona, przy kadłubie, są **światła logo**. Świecą w górę i oświetlają pionowy statecznik z logo linii lotniczej. To nie tylko reklama: jasno oświetlony ogon dobrze widać z wieży i z innych samolotów na lotnisku.

W A350 mają własne pokrętło **LOGO** na panelu górnym. W położeniu AUTO logo świeci tylko na ziemi albo przy wysuniętych klapach, czyli przy starcie i lądowaniu. Na początku ogon tonie w ciemności – po chwili pilot przekręca pokrętło na ON i statecznik się rozjaśnia.",
            )
            .focus(Part::Lights)
            .night()
            .tl(TlMode::LLogo)
            .spot([31.5, 2.6, 2.4]),
            Tab::new(
                "Kiedy które światła",
                view([-40.0, 14.0, 50.0], [0.0, -1.0, 0.0]),
                "Załoga włącza światła w ustalonej kolejności, zawsze tak samo – na lotnisku od razu widać, co samolot zaraz zrobi. Sekwencja od postoju do startu rusza sama, a **„Jeszcze raz”** w górnym pasku ją powtarza.",
            )
            .focus(Part::Lights)
            .night()
            .ctl(Ctl::Play { label: "Od postoju do startu", anim: Anim::LightsSequence })
            .spot([-20.0, 2.0, 4.0]),
        ],
    }
}

/// Przekrój ogona: zdjęta prawa połowa (kamera z prawej burty widzi APU w środku).
fn cut(mut t: Tab) -> Tab {
    t.half = 1.0;
    t
}

/// Zakładka APU: przekrój ogona (poza widokiem z daleka), symulacja, scenariusz rusza sam.
fn ap_tab(title: &'static str, v: crate::lesson::View, text: &'static str, mode: TlMode, run: bool) -> Tab {
    let far = mode == TlMode::ApLoads;
    let mut t = Tab::new(title, v, text).focus(Part::Apu).tl(mode);
    if !far {
        t.half = 1.0;
    }
    if run {
        t = t.ctl(Ctl::Run { field: Field::E(EP::Run), label: "Rozpocznij", label_on: "Zatrzymaj" });
    }
    t
}

fn apu() -> Module {
    Module {
        id: "apu",
        title: "APU",
        summary: "Mały silnik w ogonie: rozruch, przepływ, prąd i powietrze dla samolotu, wyłączanie i zabezpieczenia",
        icon: icon::LIGHTNING,
        part: Some(Part::Apu),
        elements: super::elements::apu(),
        tabs: vec![
            cut(Tab::new(
                "APU w stożku ogonowym",
                view([35.5, 1.15, -2.9], [34.55, 0.45, 0.15]),
                "**APU** (ang. Auxiliary Power Unit – pomocniczy zespół napędowy) to mały silnik turbinowy schowany w końcówce kadłuba, za ścianą ogniową. Stożek ogonowy jest tu przecięty, żeby było widać wnętrze. Uruchamia go akumulator, a potem pracuje na paliwie z tych samych zbiorników co duże silniki.

Daje dwie rzeczy: **prąd** z własnej prądnicy i **sprężone powietrze** – do klimatyzacji kabiny na postoju i do rozruchu głównych silników. Bez APU samolot na postoju byłby zdany na zasilanie z lotniska, a rozruch silników wymagałby wózka ze sprężarką. W locie APU zwykle stoi, ale gdyby zawiódł generator silnika, można je uruchomić i w powietrzu.",
            ))
            .focus(Part::Apu)
            .spot([34.6, 1.1, 0.5]),
            ap_tab(
                "Rozruch APU",
                view([35.7, -0.05, -3.1], [34.4, 0.2, 0.2]),
                "Samolot stoi na płycie bez zasilania z lotniska. Zobacz, jak załoga uruchamia APU – kamera zagląda do kokpitu, a pilot wciska przyciski **panelu nad głowami pilotów**. Najpierw **MASTER SW** (główny wyłącznik APU): komputer APU włącza pompę paliwa i otwiera **klapkę wlotu powietrza** (trwa to ok. 20 s). Potem **START**: rozrusznik zasilany z akumulatorów zaczyna kręcić wirnikiem APU.

Przy ok. **7% obrotów** świece dają iskrę i do komory trafia paliwo. Na ekranie APU rośnie **EGT** – temperatura spalin. Na chwilę skacze wysoko, bo powietrza jest jeszcze mało. Od ok. **55%** obrotów rozrusznik się odłącza, a APU samo rozpędza się do pełnych obrotów.

Gdy obroty przekroczą **95%**, na przycisku START zapala się zielony napis **AVAIL** (dostępne): APU jest gotowe zasilać samolot. W rzeczywistości cały rozruch trwa ok. minuty.",
                TlMode::ApStart,
                true,
            )
            .spot([34.18, -0.2, 0.7]),
            ap_tab(
                "Przepływ przez APU",
                view([36.4, 1.35, -2.9], [34.75, 0.4, 0.1]),
                "APU to mały silnik turbinowy, ale nie pcha samolotu – cała jego moc idzie na obracanie wału. Powietrze wpada przez **klapkę wlotu** i dzieli się na dwie drogi.

**Droga do spalania** (żółte i czerwone smugi): sprężarka ściska powietrze ok. 4 razy, w **komorze spalania** dochodzi paliwo, a gorące gazy kręcą **turbiną** i wylatują przez tłumik na końcu ogona. **Sprężarka obciążeniowa** (błękitne smugi) ściska osobny strumień – to sprężone powietrze dla samolotu, do klimatyzacji i uruchamiania silników.

Liczby w różnych miejscach APU to ciśnienie i temperatura w tej chwili. Za sprężarką powietrze jest gorące od samego ściskania, a najgoręcej jest przed turbiną.",
                TlMode::ApFlow,
                false,
            )
            .spot([34.75, 1.1, 0.5]),
            ap_tab(
                "Prąd i powietrze dla samolotu",
                view([46.0, 26.0, 40.0], [10.0, -0.5, 2.0]),
                "APU pracuje (AVAIL). Jego **prądnica** może zasilić cały samolot na ziemi. Żółte smugi to prąd płynący do szaf rozdzielczych pod kokpitem. Suwakiem zmieniasz, ile prądu pobiera samolot: kuchnie, oświetlenie, ekrany, pompy.

Załoga włącza **APU BLEED** (pobór sprężonego powietrza z APU), a potem **PACK 1** i **PACK 2** – dwa urządzenia klimatyzacyjne. Powietrze z APU (błękitne smugi) płynie przez kadłub do klimatyzacji. Na koniec **ENG 1 START** kieruje je do rozrusznika lewego silnika – to największy pobór.

Zobacz, jak każde obciążenie podnosi temperaturę spalin (**EGT**) i zużycie paliwa. APU kręci się przez cały czas z tą samą prędkością, więc dodatkową pracę może wykonać tylko, spalając więcej paliwa.",
                TlMode::ApLoads,
                true,
            )
            .ctl(Ctl::Slider { field: Field::E(EP::ApLoad), label: "Pobór prądu w samolocie", min: 0.0, max: 150.0, unit: "kVA", scale: 1.0 })
            .spot([33.5, 1.2, 0.4]),
            ap_tab(
                "Wyłączanie i zabezpieczenia",
                view([35.4, 1.45, -3.4], [33.95, 0.55, 0.2]),
                "APU pracuje i zasila klimatyzację. Przy zwykłym wyłączeniu załoga wciska **MASTER SW**. Napis AVAIL gaśnie, ale jeśli APU przed chwilą dawało powietrze, pracuje jeszcze ok. **60 s** bez obciążenia, żeby ostygnąć. Dopiero potem komputer odcina paliwo, wirnik zwalnia, a klapka wlotu się zamyka.

Komputer APU pilnuje go przez cały czas. Gdy APU kręci się za szybko, przegrzewa się albo traci ciśnienie oleju, komputer sam je wyłącza, a na przycisku MASTER SW zapala się FAULT (usterka). Przy **pożarze** na ziemi APU wyłącza się samo, a po ok. 3 sekundach butla wypuszcza środek gaśniczy. W locie robi to pilot: wciska przycisk **APU FIRE**, a potem **AGENT**, który uruchamia gaśnicę.

Wybierz scenariusz. Przy usterce załoga postępuje według listy na ekranie ECAM, a kamera pokazuje w kokpicie każdy wciskany przycisk.",
                TlMode::ApStop,
                true,
            )
            .ctl(Ctl::Choice { field: Field::E(EP::ApFault), label: "Scenariusz", options: crate::ap::FAULT_OPTS })
            .spot([32.78, 1.25, 0.3]),
        ],
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn content_is_consistent() {
        let t = super::topic();
        assert!(t.tab_count() > 25);
        for m in &t.modules {
            assert!(m.tabs.iter().all(|tab| tab.spot.is_some()), "moduł {} bez numerów", m.id);
            for tab in &m.tabs {
                assert!(!tab.text.contains('—'), "pauza zamiast półpauzy: {}", tab.title);
                for b in crate::lesson::parse(tab.text) {
                    if let crate::lesson::Block::Link(id) = b {
                        assert!(t.module(&id).is_some(), "brak modułu {id}");
                    }
                }
            }
        }
        for tab in &t.tour {
            for b in crate::lesson::parse(tab.text) {
                if let crate::lesson::Block::Link(id) = b {
                    assert!(t.module(&id).is_some(), "brak modułu {id}");
                }
            }
        }
    }
}
