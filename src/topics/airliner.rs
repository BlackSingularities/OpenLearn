//! Samolot pasażerski na przykładzie Airbusa A350-1000: spacer dookoła i moduły podzespołów.
//! Teksty dla laika: najpierw „co i po co”, potem „jak”; żargon objaśniony przy pierwszym użyciu.

use crate::lesson::{view, Anim, Ctl, Field, Module, Tab, Topic};
use crate::model::a350::Part;
use crate::ui::theme::icon;

const FLAPS: &[(&str, f32)] = &[("0", 0.0), ("1", 0.2), ("2", 0.45), ("3", 0.7), ("FULL", 1.0)];

pub fn topic() -> Topic {
    Topic {
        id: "samolot-pasazerski",
        title: "Samolot pasażerski",
        summary: "Airbus A350-1000 w 3D: kadłub, skrzydła z ruchomą mechanizacją, silniki, usterzenie, podwozie i światła – każdy podzespół otwiera się po kliknięciu.",
        accent: [14, 165, 233],
        tour: tour(),
        modules: vec![fuselage(), wing(), engine(), tail(), gear(), doors(), lights(), apu()],
        labels: vec![
            (Part::Fuselage, glam::Vec3::new(-12.0, 3.2, 0.0)),
            (Part::Wing, glam::Vec3::new(9.0, 0.6, 22.0)),
            (Part::Engine, glam::Vec3::new(-8.5, -1.6, 10.6)),
            (Part::Tail, glam::Vec3::new(31.0, 10.5, 0.0)),
            (Part::Gear, glam::Vec3::new(1.3, -5.0, 6.2)),
            (Part::Apu, glam::Vec3::new(36.0, 1.2, 0.0)),
            (Part::Cockpit, glam::Vec3::new(-34.0, 1.4, 0.9)),
            (Part::Lights, glam::Vec3::new(4.3, 0.4, 33.0)),
            (Part::Doors, glam::Vec3::new(-30.4, 1.4, 3.0)),
        ],
    }
}

fn tour() -> Vec<Tab> {
    vec![
        Tab::new(
            "Airbus A350-1000",
            view([-58.0, 22.0, 68.0], [1.0, -0.5, 0.0]),
            "To **Airbus A350-1000** – największa odmiana rodziny A350. Jest szerokokadłubowy, czyli w kabinie ma dwa przejścia między fotelami, i ma tylko dwa silniki. Lata na najdłuższych trasach świata – bez lądowania nawet **16 000 km**, czyli np. z Europy do Azji Wschodniej.

Żeby poczuć skalę: samolot ma **74 m długości**, **65 m rozpiętości skrzydeł** i **17 m wysokości** – tyle co sześciopiętrowy blok. Zabiera zwykle **350–410 pasażerów**, a z pełnymi zbiornikami waży przy starcie do **319 ton**.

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
            "Pod skrzydłami wiszą dwa silniki **Rolls-Royce Trent XWB**. To silniki turbowentylatorowe: z przodu ogromny wentylator o średnicy **3 m**, a w środku mały, bardzo gorący silnik odrzutowy, który ten wentylator napędza.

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

fn fuselage() -> Module {
    Module {
        id: "kadlub",
        title: "Kadłub i kabina",
        summary: "Rura pod ciśnieniem: przekrój, okna, drzwi i materiały",
        icon: icon::AIRPLANE_IN_FLIGHT,
        part: Some(Part::Fuselage),
        tabs: vec![
            Tab::new(
                "Kadłub od zewnątrz",
                view([-34.0, 10.0, 38.0], [-6.0, -0.5, 0.0]),
                "Kadłub A350-1000 ma **74 m** długości i niecałe **6 m** szerokości. Od przodu: owiewka radaru, kokpit, potem długa część o stałym przekroju z kabiną pasażerów i na końcu zwężający się stożek ogonowy.

Pod kadłubem, między skrzydłami, widać wybrzuszenie – to **owiewka centropłata**. Zakrywa miejsce, w którym skrzydła łączą się z kadłubem, i wnęki, do których chowa się podwozie.

Najedź na samolot i kliknij inną część, żeby przejść do jej modułu.",
            )
            .focus(Part::Fuselage)
            .spot([-14.0, 3.0, 0.0]),
            Tab::new(
                "Rura pod ciśnieniem",
                view([-48.0, 2.0, 6.0], [-30.0, -0.4, 0.0]),
                "Na wysokości przelotowej, ok. **12 km**, powietrze jest tak rzadkie, że człowiek straciłby przytomność w ciągu kilkudziesięciu sekund. Dlatego do kabiny cały czas wtłaczane jest powietrze i trzymane pod ciśnieniem takim jak na górze wysokiej ok. **1800 m** – oddycha się jak w górach, ale swobodnie.

Różnica ciśnień pcha ściany kadłuba na zewnątrz: na każdy metr kwadratowy poszycia działa siła ok. **6 ton**. Przekrój bliski koła rozkłada ją równo – tak samo jak w butli czy w balonie. Kanciasty kadłub wybrzuszałby się w rogach.",
            )
            .focus(Part::Fuselage)
            .spot([-30.0, 2.8, 0.0]),
            Tab::new(
                "Okna i drzwi",
                view([-24.0, 0.4, 14.0], [-16.4, -0.2, 2.9]),
                "Okna w kabinie są **zaokrąglone**. W ostrym rogu naprężenia skupiałyby się w jednym punkcie i tam po tysiącach lotów mogłoby zacząć się pęknięcie. A350 ma wyjątkowo duże okna, bo kompozyt dobrze znosi obciążenie wokół otworów.

Każda burta ma **cztery pary drzwi**. Otwierają się najpierw do środka, a potem na zewnątrz – w locie ciśnienie dociska je do framugi jak korek, więc nie da się ich otworzyć. W każdych drzwiach jest złożona **zjeżdżalnia awaryjna**, która napełnia się w kilka sekund.",
            )
            .focus(Part::Doors)
            .spot([-16.4, 1.4, 3.0]),
            Tab::new(
                "Kompozyt zamiast aluminium",
                view([-6.0, 22.0, 30.0], [-4.0, 0.0, 0.0]),
                "Poszycie kadłuba A350 nie jest z blachy aluminiowej, tylko z **kompozytu węglowego**: cienkie włókna węgla ułożone warstwami w różnych kierunkach i zatopione w żywicy. Taki materiał jest bardzo wytrzymały na rozciąganie, lżejszy od aluminium i nie koroduje.

Dzięki temu kabina może mieć wyższą wilgotność powietrza (mniej wysycha śluzówka w nosie i oczy) i nieco wyższe ciśnienie niż w starszych samolotach – po długim locie pasażerowie są mniej zmęczeni.",
            )
            .focus(Part::Fuselage)
            .spot([-4.0, 3.2, 0.0]),
        ],
    }
}

fn wing() -> Module {
    Module {
        id: "skrzydlo",
        title: "Skrzydło",
        summary: "Siła nośna, klapy i sloty, spojlery, lotki i winglety",
        icon: icon::WIND,
        part: Some(Part::Wing),
        tabs: vec![
            Tab::new(
                "Skrzydło od środka",
                view([-6.0, 26.0, 36.0], [8.0, -1.0, 13.0]),
                "Skrzydło A350 ma ok. **32 m** długości od kadłuba do końcówki. Z przodu i z tyłu ma ruchome części, które pilot (albo komputer) wysuwa i chowa zależnie od tego, czy samolot leci szybko, czy wolno.

- z przodu: **sloty** – wysuwane przednie krawędzie,
- z tyłu, bliżej kadłuba: **klapy**,
- nad klapami: **spojlery** – płyty unoszące się do góry,
- na końcu: **lotki** i zagięta do góry końcówka – **winglet**.

Wybierz zakładkę z numerem, żeby zobaczyć każdą z tych części w ruchu.",
            )
            .focus(Part::Wing)
            .auto(Anim::FlapsCycle)
            .spot([0.0, 1.0, 8.0]),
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
            Tab::new(
                "Spojlery",
                view([40.0, 22.0, 18.0], [4.0, -1.5, 12.0]),
                "**Spojlery** to płyty na górze skrzydła, przed klapami. Gdy się unoszą, zaburzają opływ – skrzydło traci część siły nośnej, a samolot zyskuje opór.

W locie służą jako **hamulce aerodynamiczne** (szybsze schodzenie bez przyspieszania) i pomagają lotkom przechylać samolot. Po przyziemieniu wszystkie wyskakują naraz: samolot przestaje „pływać” nad pasem, cały ciężar przechodzi na koła i hamulce działają skutecznie.",
            )
            .focus(Part::Wing)
            .ctl(Ctl::Slider { field: Field::Spoilers, label: "Wychylenie spojlerów", min: 0.0, max: 1.0, unit: "°", scale: 50.0 })
            .ctl(Ctl::Play { label: "Przyziemienie", anim: Anim::Touchdown })
            .spot([10.0, 0.6, 9.0]),
            Tab::new(
                "Lotki i przechylanie",
                view([74.0, 10.0, 22.0], [2.0, -1.0, 0.0]),
                "**Lotki** to wąskie klapki przy końcach skrzydeł. Pracują na zmianę: gdy lewa idzie w dół, prawa idzie w górę. Skrzydło z lotką opuszczoną dostaje więcej siły nośnej i unosi się, drugie opada – samolot się **przechyla**.

Przechylenie to sposób na zakręt: siła nośna pochyla się razem ze skrzydłami i ciągnie samolot w bok, po łuku. Na A350 lotkom pomagają spojlery na skrzydle, które ma opaść.",
            )
            .focus(Part::Wing)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
                p.roll = 0.6;
            })
            .ctl(Ctl::Slider { field: Field::Roll, label: "Drążek w bok (przechylenie w prawo +)", min: -1.0, max: 1.0, unit: "°", scale: 25.0 })
            .spot([13.0, 0.6, 25.5]),
            Tab::new(
                "Winglet i wiry",
                view([72.0, 12.0, 52.0], [22.0, 0.0, 26.0]),
                "Pod skrzydłem ciśnienie jest wyższe niż nad nim, więc na końcu skrzydła powietrze ucieka dookoła krawędzi – z dołu do góry. Za samolotem powstają dwa potężne **wiry**, które kosztują energię (to tzw. opór indukowany) i są groźne dla samolotów lecących z tyłu.

Zagięta w górę końcówka – **winglet** – osłabia ten przepływ wokół krawędzi. Skrzydło działa wtedy, jakby było dłuższe, a samolot spala kilka procent mniej paliwa.",
            )
            .focus(Part::Wing)
            .spot([31.0, 1.5, 32.0]),
        ],
    }
}

fn engine() -> Module {
    Module {
        id: "silnik",
        title: "Silnik",
        summary: "Turbowentylator: wentylator, rdzeń, ciąg i rozruch",
        icon: icon::FAN,
        part: Some(Part::Engine),
        tabs: vec![
            Tab::new(
                "Turbowentylator pod skrzydłem",
                view([-22.0, -1.0, 22.0], [-5.0, -3.4, 10.6]),
                "Silnik wisi na **pylonie** – wysięgniku przykręconym do skrzydła. Zewnętrzna osłona to **gondola**: w środku jest wentylator, a za nim rdzeń, czyli właściwy silnik odrzutowy.

Silnik jest wysunięty daleko przed skrzydło – jego masa z przodu tłumi drgania skrzydła, a gorące spaliny nie owiewają klap.",
            )
            .focus(Part::Engine)
            .plane(|p| p.thrust = 0.25)
            .spot([-7.0, -1.2, 10.6]),
            Tab::new(
                "Skąd się bierze ciąg",
                view([-1.0, 1.2, 21.0], [-4.0, -3.4, 10.6]),
                "Silnik działa jak bardzo mocna dmuchawa: zasysa powietrze z przodu i wyrzuca je do tyłu znacznie szybciej. Skoro pcha powietrze do tyłu, powietrze pcha silnik – a z nim samolot – **do przodu**. To trzecia zasada dynamiki Newtona.

Każdej sekundy przy starcie przez jeden silnik przepływa ponad **1 tona powietrza**. Przesuń dźwignię ciągu i zobacz, jak przyspiesza wentylator.

Lewy silnik jest pokazany **w przekroju**. Za wentylatorem widać rdzeń: najpierw **sprężarkę** – kilkanaście wieńców coraz krótszych łopatek, które ściskają powietrze – potem miedzianą **komorę spalania**, a za nią złote **turbiny**, które odbierają energię gorącym spalinom i przez wał kręcą sprężarką i wentylatorem.",
            )
            .focus(Part::Engine)
            .plane(|p| p.thrust = 0.4)
            .cutaway()
            .ctl(Ctl::Slider { field: Field::Thrust, label: "Dźwignia ciągu", min: 0.0, max: 1.0, unit: "%", scale: 100.0 })
            .spot([-9.0, -1.6, 10.6]),
            Tab::new(
                "Wielki wentylator – bypass",
                view([-12.0, -3.0, 12.6], [-8.0, -3.4, 10.6]),
                "Tylko mała część powietrza (ok. jednej dziesiątej) wpada do rdzenia, gdzie jest sprężana, mieszana z paliwem i spalana. Reszta płynie **obok rdzenia** – stąd angielska nazwa bypass, czyli obejście – i daje większość ciągu.

Lepiej przyspieszyć dużo powietrza trochę niż mało powietrza bardzo mocno: zużywa się mniej paliwa, a silnik jest dużo cichszy. Dlatego wentylatory nowoczesnych samolotów są tak ogromne – w A350 ma średnicę **3 m**.",
            )
            .focus(Part::Engine)
            .plane(|p| p.thrust = 0.3)
            .cutaway()
            .spot([-8.5, -2.0, 10.6]),
            Tab::new(
                "Rozruch silnika",
                view([-20.0, -3.6, 20.0], [-5.0, -3.4, 10.6]),
                "Silnika odrzutowego nie da się odpalić jak samochodu. Najpierw sprężone powietrze z **APU** kręci **rozrusznik**, a ten – wał rdzenia. Gdy rdzeń zassie dość powietrza, komputer silnika podaje paliwo i włącza **zapłon**.

Spalanie przyspiesza turbinę, turbina – sprężarkę i wentylator. Po ok. minucie silnik sam utrzymuje **bieg jałowy**. Uruchom rozruch przyciskiem.",
            )
            .focus(Part::Engine)
            .cutaway()
            .ctl(Ctl::Play { label: "Uruchom silniki", anim: Anim::EngineStart })
            .spot([-4.0, -1.4, 10.6]),
        ],
    }
}

fn tail() -> Module {
    Module {
        id: "usterzenie",
        title: "Usterzenie",
        summary: "Stateczniki i stery, trzy osie obrotu samolotu",
        icon: icon::ARROWS_OUT_CARDINAL,
        part: Some(Part::Tail),
        tabs: vec![
            Tab::new(
                "Usterzenie w ruchu",
                view([60.0, 30.0, 30.0], [25.0, 3.0, 9.0]),
                "Samolotem kieruje się, obracając go wokół **trzech osi**. Każdą obsługuje inny ster:

**lotki** na skrzydłach – przechylanie na boki, **ster wysokości** na usterzeniu poziomym – nos w górę i w dół, **ster kierunku** na stateczniku pionowym – nos w lewo i w prawo.

Animacja pokazuje wszystkie po kolei. W A350 pilot nie porusza nimi linkami: ruch bocznego drążka trafia do komputerów, a te sterują siłownikami (to tzw. **fly-by-wire**, czyli sterowanie „po kablu”).",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
            })
            .auto(Anim::ControlsCycle)
            .spot([30.0, 6.0, 0.0]),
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
                "Statecznik poziomy",
                view([46.0, 12.0, 20.0], [30.0, 1.0, 4.0]),
                "Środek ciężkości samolotu leży przed miejscem, w którym działa siła nośna skrzydeł, więc samolot ma naturalną skłonność do opadania nosem. **Statecznik poziomy** z tyłu lekko dociska ogon w dół i równoważy tę skłonność – jak ciężarek na drugim końcu huśtawki.

Cały statecznik może się powoli przestawiać (tzw. trymowanie), żeby utrzymać równowagę, gdy zmienia się rozkład masy – np. ubywa paliwa. **Ster wysokości** na jego tylnej krawędzi służy do szybkich zmian.",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
            })
            .ctl(Ctl::Slider { field: Field::Pitch, label: "Ster wysokości (nos w górę +)", min: -1.0, max: 1.0, unit: "°", scale: 25.0 })
            .spot([32.0, 1.6, 5.0]),
            Tab::new(
                "Statecznik pionowy",
                view([58.0, 14.0, -18.0], [30.0, 6.0, 0.0]),
                "Wysoki **statecznik pionowy** działa jak lotka strzały: gdy samolot zaczyna obracać się nosem w bok, napływające powietrze naciska na płetwę i ustawia samolot z powrotem.

**Ster kierunku** jest najważniejszy, gdy jeden silnik przestanie działać – drugi, pracujący, ciągnie samolot w bok, a ster kierunku to równoważy. Dlatego statecznik dwusilnikowego samolotu jest tak duży.",
            )
            .focus(Part::Tail)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
            })
            .ctl(Ctl::Slider { field: Field::Yaw, label: "Ster kierunku (nos w lewo +)", min: -1.0, max: 1.0, unit: "°", scale: 30.0 })
            .spot([30.0, 9.0, 0.0]),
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
                "Chowanie i wypuszczanie",
                view([20.0, -3.2, 30.0], [-6.0, -3.6, 1.5]),
                "Zaraz po starcie pilot chowa podwozie – wystające koła i nogi stawiałyby ogromny opór. Golenie główne składają się **do środka**, pod kadłub, a przednia – **do przodu**. Wnęki zamykają się klapami.

Przed lądowaniem podwozie wypuszcza się kilka kilometrów przed pasem. Gdyby zawiodła hydraulika, koła opadną same pod własnym ciężarem, a pęd powietrza dopchnie je do zablokowania.",
            )
            .focus(Part::Gear)
            .ctl(Ctl::Slider { field: Field::GearUp, label: "Podwozie (0 – wypuszczone, 1 – schowane)", min: 0.0, max: 1.0, unit: "%", scale: 100.0 })
            .ctl(Ctl::Play { label: "Schowaj i wypuść", anim: Anim::GearCycle })
            .spot([-2.0, -3.6, 2.0]),
            Tab::new(
                "Koła i hamulce",
                view([-6.0, -4.6, 12.0], [1.3, -5.3, 4.75]),
                "Opony mają ok. **1,4 m** średnicy i są pompowane azotem do ciśnienia ok. **15 barów** – ponad sześć razy więcej niż w samochodzie. Azot nie zawiera wilgoci ani tlenu, więc opona nie zapali się od gorących hamulców.

Hamulce są w każdym kole głównym: pakiet tarcz z węgla, który przy hamowaniu po lądowaniu rozgrzewa się do kilkuset stopni. **Autobrake** – automatyczne hamowanie – sam dobiera siłę hamowania do wybranego przez pilota poziomu.",
            )
            .focus(Part::Gear)
            .spot([1.3, -4.6, 4.0]),
        ],
    }
}

fn doors() -> Module {
    Module {
        id: "drzwi",
        title: "Drzwi i ewakuacja",
        summary: "Drzwi typu korek, otwieranie, zjeżdżalnie i ewakuacja w 90 sekund",
        icon: icon::DOOR_OPEN,
        part: Some(Part::Doors),
        tabs: vec![
            Tab::new(
                "Drzwi pasażerskie",
                view([-22.0, 0.6, 12.0], [-29.0, -0.2, 2.8]),
                "A350-1000 ma po każdej stronie **cztery pary drzwi** – razem osiem. Te same drzwi służą na co dzień do wsiadania i obsługi (catering, sprzątanie), a w razie wypadku – do ewakuacji. Każde mają okienko, przez które załoga przed otwarciem sprawdza, czy na zewnątrz nie ma ognia albo wody.

Drzwi są szersze od zwykłych drzwi w domu (ok. **1 m**) i ważą ponad 100 kg, ale otwiera się je jedną ręką – ciężar równoważą sprężyny i siłowniki.",
            )
            .focus(Part::Doors)
            .spot([-30.4, 1.2, 3.0]),
            Tab::new(
                "Jak otwierają się drzwi",
                view([-23.0, 0.4, 13.0], [-30.0, -0.2, 3.2]),
                "Drzwi samolotu to tzw. **drzwi korkowe**: są odrobinę większe od otworu i od środka opierają się o framugę. Żeby je otworzyć, trzeba je najpierw **unieść i lekko wciągnąć do środka** – wtedy wychodzą z zaczepów. Dopiero potem wysuwają się na zewnątrz i obracają do przodu, wzdłuż kadłuba.

Uruchom otwieranie albo przesuwaj suwakiem i obserwuj kolejne etapy.",
            )
            .focus(Part::Doors)
            .ctl(Ctl::Play { label: "Otwórz i zamknij drzwi", anim: Anim::DoorCycle })
            .ctl(Ctl::Slider { field: Field::Door, label: "Otwarcie drzwi", min: 0.0, max: 1.0, unit: "%", scale: 100.0 })
            .spot([-29.6, -1.2, 3.1]),
            Tab::new(
                "Drzwi w locie",
                view([-40.0, 6.0, 22.0], [-28.0, -0.5, 0.0]),
                "W locie drzwi **nie da się otworzyć**, nawet siłą kilku osób. Powietrze w kabinie ma wyższe ciśnienie niż na zewnątrz i dociska drzwi do framugi z siłą kilku ton – tak jak korek wciskany od środka w butelkę. Żeby wyjść, trzeba by najpierw wciągnąć drzwi do środka, a na to ciśnienie nie pozwala.

Dodatkowo komputer blokuje klamki, gdy samolot jest w powietrzu albo kabina jest pod ciśnieniem.",
            )
            .focus(Part::Doors)
            .plane(|p| {
                p.air = 1.0;
                p.gear_up = 1.0;
            })
            .spot([-27.0, 2.0, 2.0]),
            Tab::new(
                "Zjeżdżalnia i ewakuacja",
                view([-6.0, 26.0, 42.0], [-6.0, -4.0, 4.0]),
                "Każde drzwi mają w dolnej części złożoną **zjeżdżalnię**. Przed odjazdem od rękawa załoga ją **uzbraja** – przypina do podłogi. Gdy drzwi uzbrojone otworzy się w razie wypadku, zjeżdżalnia wypada na zewnątrz i w kilka sekund napełnia się gazem z butli.

Przepisy wymagają, żeby wszyscy pasażerowie mogli opuścić samolot w **90 sekund**, korzystając tylko z połowy wyjść. Każdy nowy typ samolotu musi to udowodnić w prawdziwej próbie, z setkami ochotników.

Na zwykłym postoju załoga zjeżdżalnię **rozbraja** – dlatego słychać komunikat „drzwi rozbroić, sprawdzić”.",
            )
            .focus(Part::Doors)
            .spot([-16.4, 1.2, 3.0]),
        ],
    }
}

fn lights() -> Module {
    Module {
        id: "swiatla",
        title: "Światła zewnętrzne",
        summary: "Pozycyjne, migające ostrzegawcze, reflektory – nocą",
        icon: icon::LIGHTBULB,
        part: Some(Part::Lights),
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
            })
            .ctl(Ctl::Toggle { field: Field::Nav, label: "Pozycyjne (NAV)" })
            .ctl(Ctl::Toggle { field: Field::Beacon, label: "Beacon – czerwone migające" })
            .ctl(Ctl::Toggle { field: Field::Strobe, label: "Stroboskopy – białe błyski" })
            .ctl(Ctl::Toggle { field: Field::Landing, label: "Reflektory lądowania" })
            .ctl(Ctl::Toggle { field: Field::Night, label: "Noc" })
            .spot([-2.0, 4.0, 0.0]),
            Tab::new(
                "Światła pozycyjne",
                view([-90.0, 12.0, 8.0], [10.0, 0.0, 0.0]),
                "Na końcu **lewego** skrzydła świeci **czerwone**, na końcu **prawego** – **zielone**, a na ogonie **białe**. To jak na statkach: patrząc na samolot, od razu wiesz, czy leci w twoją stronę (czerwone po twojej prawej), czy od ciebie (widzisz białe).

Światła pozycyjne świecą bez przerwy, od przygotowania samolotu do lotu aż do wyłączenia na postoju.",
            )
            .focus(Part::Lights)
            .night()
            .plane(|p| p.nav = true)
            .ctl(Ctl::Toggle { field: Field::Nav, label: "Pozycyjne (NAV)" })
            .spot([4.3, 0.6, 31.5]),
            Tab::new(
                "Beacon i stroboskopy",
                view([-26.0, 24.0, 60.0], [2.0, -1.0, 0.0]),
                "**Beacon** to czerwone światło migające na grzbiecie i pod brzuchem. Załoga włącza je tuż przed uruchomieniem silników i wypychaniem – to sygnał dla obsługi na płycie: „uwaga, silniki zaraz ruszą”.

**Stroboskopy** to bardzo jasne białe błyski. Włącza się je przy wjeździe na pas startowy i świecą przez cały lot – widać je z kilkudziesięciu kilometrów.",
            )
            .focus(Part::Lights)
            .night()
            .plane(|p| {
                p.nav = true;
                p.beacon = true;
                p.strobe = true;
            })
            .ctl(Ctl::Toggle { field: Field::Beacon, label: "Beacon" })
            .ctl(Ctl::Toggle { field: Field::Strobe, label: "Stroboskopy" })
            .spot([-2.0, 3.6, 0.0]),
            Tab::new(
                "Kiedy które światła",
                view([-40.0, 14.0, 50.0], [0.0, -1.0, 0.0]),
                "Załoga włącza światła w ustalonej kolejności, zawsze tak samo – na lotnisku od razu widać, co samolot zaraz zrobi. Uruchom sekwencję od postoju do startu.",
            )
            .focus(Part::Lights)
            .night()
            .ctl(Ctl::Play { label: "Od postoju do startu", anim: Anim::LightsSequence })
            .spot([-20.0, 2.0, 4.0]),
        ],
    }
}

fn apu() -> Module {
    Module {
        id: "apu",
        title: "APU",
        summary: "Mały silnik w ogonie: prąd i powietrze na ziemi",
        icon: icon::LIGHTNING,
        part: Some(Part::Apu),
        tabs: vec![
            Tab::new(
                "APU w stożku ogonowym",
                view([44.0, 3.0, 10.0], [34.0, 0.5, 0.0]),
                "**APU** (ang. Auxiliary Power Unit – pomocniczy zespół napędowy) to mały silnik turbinowy schowany w końcówce kadłuba, za ścianą ogniową. Uruchamia go akumulator, a potem pracuje na paliwie z tych samych zbiorników co duże silniki.

Daje dwie rzeczy: **prąd** z własnego generatora i **sprężone powietrze** – do klimatyzacji kabiny na postoju i do rozruchu głównych silników.",
            )
            .focus(Part::Apu)
            .spot([35.5, 1.2, 0.6]),
            Tab::new(
                "Po co samolotowi APU",
                view([46.0, 26.0, 40.0], [10.0, -0.5, 2.0]),
                "Bez APU samolot na postoju byłby zdany na zasilanie z lotniska, a rozruch silników wymagałby wózka ze sprężarką. Z APU może samodzielnie obsłużyć się na odległym lotnisku.

W locie APU zwykle stoi. Gdyby jednak zawiódł generator silnika, APU można uruchomić i w powietrzu – daje wtedy zapasowy prąd.",
            )
            .focus(Part::Apu)
            .spot([20.0, 3.0, 0.0]),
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
