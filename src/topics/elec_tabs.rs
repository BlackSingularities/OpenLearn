//! Moduł „Elektryka”: skąd samolot bierze prąd – zasilanie z płyty, APU, generatory silników, akumulatory,
//! rozdział prądu na szyny i awaryjna turbina wiatrowa RAT.

use glam::Vec3;

use crate::elec::{self, EMode};
use crate::lesson::{view, Ctl, Element, Field, Module, Tab, EP};
use crate::ui::theme::icon;

fn run() -> Ctl {
    Ctl::Run { field: Field::E(EP::Run), label: "Rozpocznij", label_on: "Zatrzymaj" }
}

fn flight(t: Tab) -> Tab {
    t.plane(|p| {
        p.air = 1.0;
        p.gear_up = 1.0;
    })
}

fn elements() -> Vec<Element> {
    let g = elec::gen_at(-1.0);
    let el = |name, desc, at| Element { name, desc, at };
    let e = elec::EBAY;
    let s = elec::ext_socket();
    let h = elec::rat_hinge();
    let gp = elec::gpu_pos();
    vec![
        el("generatory na silniku (2 × ok. 100 kVA)", "Każdy silnik napędza przez skrzynkę kół zębatych dwa generatory. Częstotliwość ich prądu zmienia się z obrotami silnika – urządzenia w samolocie są do tego przystosowane, a dzięki temu generator nie potrzebuje skomplikowanej przekładni.", g + Vec3::new(0.0, -0.35, -0.6)),
        el("generator APU", "APU w ogonie napędza swój generator. Na ziemi zasila samolot, gdy nie ma wózka GPU, a w locie jest zapasowym źródłem prądu.", elec::APU_GEN + Vec3::new(0.0, 0.7, -0.6)),
        el("gniazdo zasilania z płyty", "Podwójne gniazdo w spodzie kadłuba pod nosem. Na postoju wkłada się tu wtyczkę z wózka z agregatem (GPU) albo z instalacji przy rękawie – to najtańsze i najcichsze źródło prądu na ziemi.", s + Vec3::new(0.0, -0.3, -0.3)),
        el("wózek zasilania (GPU)", "Lotniskowy agregat prądotwórczy: silnik diesla z generatorem, na wózku z dyszlem. Gruby kabel prowadzi prąd do gniazda pod nosem samolotu.", gp + Vec3::new(0.0, 1.9, 0.0)),
        el("akumulatory litowo-jonowe", "Cztery akumulatory w przedziale awioniki pod kokpitem: dwa główne (BAT 1 i BAT 2) i dwa awaryjne (BAT EMER 1 i BAT EMER 2). Stoją parami w dwóch miejscach: jedna para przy luku w spodzie kadłuba, druga przy ładowni przedniej – mechanik dochodzi do nich z zewnątrz albo z ładowni. Zasilają samolot, gdy „budzi się” rano, i podtrzymują najważniejsze urządzenia, gdy zawiodą wszystkie generatory. Mają szczelne obudowy: gdyby ogniwo się przegrzało, gazy uchodzą rurą na zewnątrz samolotu przez płytkę bezpieczeństwa w poszyciu.", e + Vec3::new(0.55, -0.45, -0.7)),
        el("RAT – turbina awaryjna", "RAT (z ang. Ram Air Turbine) to mała turbina wiatrowa schowana pod kadłubem. Wysuwa się sama, gdy samolot straci prąd ze wszystkich generatorów. Pęd powietrza kręci jej śmigłem, a ono – awaryjnym generatorem i pompą hydrauliczną.", Vec3::new(elec::RAT_X, h.y - 0.45, elec::RAT_Z - 0.6)),
        el("centra rozdziału (przedział awioniki)", "Pod podłogą kokpitu stoją szafy rozdzielcze i komputery sterujące siecią elektryczną. Decydują, które źródło zasila którą szynę, i same przełączają zasilanie przy awarii.", e + Vec3::new(-0.4, 0.75, -0.9)),
        el("przewody zasilające", "Grube przewody biegną od generatorów przez pylony, wzdłuż skrzydeł i pod podłogą kabiny do szaf rozdzielczych. Kadłub A350 jest z kompozytu, który słabo przewodzi prąd, więc w kadłubie biegnie osobna sieć przewodów powrotnych i siatka chroniąca przed piorunami.", Vec3::new(-12.0, -1.6, -1.6)),
        el("szyny AC, DC i ESS", "Szyny to główne linie zasilające. Szyny AC (prąd przemienny) zasilają duże urządzenia, szyny DC (prąd stały) – elektronikę. Najważniejsze urządzenia są na szynach awaryjnych ESS, które można zasilić niemal z każdego źródła.", e + Vec3::new(-0.4, -0.6, 0.9)),
        el("kuchnie i kabina", "Kuchnie (piekarniki, ekspresy, chłodziarki), oświetlenie kabiny i rozrywka pokładowa to największe odbiorniki w kabinie. Przy niedoborze mocy wyłączają się jako pierwsze.", Vec3::new(8.6, 0.6, -1.4)),
        el("podgrzewane szyby i czujniki", "Szyby kokpitu i czujniki prędkości i kąta natarcia są ogrzewane prądem – lód na nich byłby groźny. W A350 na prąd działają też zapasowe pompy hydrauliczne i część siłowników sterów.", Vec3::new(-31.4, 0.9, -1.6)),
    ]
}

pub fn elec() -> Module {
    let e = crate::model::a350::engine_origin();
    Module {
        id: "elektryka",
        title: "Elektryka",
        summary: "Skąd samolot bierze prąd: zasilanie z lotniska, APU, generatory silników, akumulatory, rozdział prądu i awaryjna turbina wiatrowa RAT",
        icon: icon::LIGHTNING,
        part: None,
        elements: elements(),
        tabs: vec![
            Tab::new(
                "Prąd w samolocie",
                view([-48.0, 2.5, -26.0], [-18.0, -3.0, -2.0]),
                "Prawie wszystko w samolocie działa na prąd: ekrany i komputery w kokpicie, sterowanie, pompy paliwa, światła, kuchnie, ogrzewanie szyb. A350 zużywa go dużo – w przelocie jego sieć elektryczna daje tyle mocy, co kilkadziesiąt domów naraz.

Skąd bierze się prąd? W locie dają go **generatory** na silnikach – po dwa na każdym. Na ziemi – **APU** w ogonie albo **zasilanie z lotniska** (wózek z agregatem, nazywany GPU). Do tego są **akumulatory** i awaryjna turbina wiatrowa **RAT**. Prąd płynie do szaf rozdzielczych pod kokpitem, a stamtąd do wszystkich urządzeń.

Samolot stoi na płycie i jest zasilany z wózka GPU. Strona **ELEC** na ekranie ECAM w kokpicie pokazuje źródła prądu i „szyny” (główne linie zasilające). Zielone znaczy: jest prąd.",
            )
            .elec(EMode::Home)
            .spot([-28.6, -0.8, -1.2]),
            Tab::new(
                "Zasilanie z płyty",
                view([-44.0, 2.0, -22.0], [-28.0, -3.0, -1.0]),
                "Jak „budzi się” samolot rano? Przebieg rusza sam. Najpierw mechanik włącza **akumulatory** – zasilają tylko najważniejsze urządzenia. Potem pod nos podjeżdża wózek z agregatem prądotwórczym (**GPU**), gruby kabel trafia do gniazda pod kadłubem i cały samolot dostaje prąd: zapalają się światła i ekrany, ruszają wentylatory.",
            )
            .elec(EMode::Gpu)
            .ctl(run())
            .spot([-31.5, -4.3, -2.6]),
            Tab::new(
                "Generator APU",
                view([44.0, 4.0, -18.0], [32.0 + crate::model::a350::AFT, 0.8, 0.0]),
                "Przed odlotem samolot musi stać się niezależny od lotniska. **APU** w ogonie rusza na prądzie z akumulatora, jego generator przejmuje zasilanie całego samolotu – bez nawet chwilowej przerwy – a wózek GPU odjeżdża.",
            )
            .elec(EMode::Apu)
            .ctl(run())
            .spot([32.6 + crate::model::a350::AFT, 1.8, -0.6]),
            Tab::new(
                "Generatory silników",
                view([e.x - 9.0, e.y + 2.0, -e.z - 10.0], [e.x + 1.0, e.y, -e.z]),
                "W locie prąd dają **generatory na silnikach** – po dwa na każdym. Napędza je silnik przez przekładnię (ten sam generator zobaczysz w module silnika). Silniki ruszają, ich generatory włączają się do sieci, a APU można wyłączyć.",
            )
            .elec(EMode::Eng)
            .ctl(run())
            .spot((elec::gen_at(-1.0) + Vec3::new(0.0, -0.3, -0.4)).to_array()),
            flight(Tab::new(
                "Szyny i odbiorniki",
                view([-22.0, 1.0, -9.0], [-28.6, -2.1, 0.0]),
                "Prąd z generatorów nie płynie prosto do urządzeń. Najpierw trafia na **szyny** – główne linie zasilające, coś jak rozdzielnia w bloku. Są szyny prądu przemiennego (AC, jak w gniazdku, tylko o innym napięciu i częstotliwości) i prądu stałego (DC, jak z akumulatora, dla elektroniki). Najważniejsze urządzenia wiszą na szynach **awaryjnych** (ESS), które można zasilić niemal z każdego źródła. Zobaczysz, co zasila każda szyna i co się dzieje, gdy jeden generator się zepsuje.",
            ))
            .elec(EMode::Dist)
            .ctl(run())
            .spot([-28.6, -1.4, 1.2]),
            flight(Tab::new(
                "RAT – turbina awaryjna",
                view([-20.0, 6.0, -36.0], [-6.0, -1.0, 0.0]),
                "Co, jeśli zgasną oba silniki? To niezwykle rzadkie, ale samolot jest na to przygotowany. Generatory przestają dawać prąd, przez chwilę najważniejsze urządzenia zasilają **akumulatory**, a spod kadłuba wysuwa się **RAT** – mała turbina wiatrowa. Pęd powietrza kręci jej śmigłem, a ona napędza awaryjny generator. Daje dość prądu na ekrany, sterowanie i radio, żeby bezpiecznie wylądować.",
            ))
            .elec(EMode::Rat)
            .ctl(run())
            .spot([-9.2, -5.2, -1.9]),
        ],
    }
}
