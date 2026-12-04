//! Moduł „Kokpit”: stanowisko pilotów od środka – sześć ekranów (PFD, ND, ECAM), sidestick, panel
//! autopilota, panel górny i pulpit z dźwigniami, każdy w działaniu.

use crate::ck::CkMode;
use crate::lesson::{view, Ctl, Element, Field, Module, Tab, View, EP};
use crate::model::a350::Part;
use crate::model::cockpit::ck;
use crate::ui::theme::icon;

const fn e(k: EP) -> Field {
    Field::E(k)
}

const PFD_SCN: &[(&str, f32)] = &[("start z pasa", 0.0), ("zakręt w przelocie", 1.0), ("podejście i lądowanie", 2.0)];
const ECAM_SCN: &[(&str, f32)] = &[("uruchamianie silników", 0.0), ("pożar silnika w locie", 1.0)];

fn run() -> Ctl {
    Ctl::Run { field: e(EP::Run), label: "Rozpocznij", label_on: "Zatrzymaj" }
}

/// Ujęcie w układzie kokpitu (kamera w środku samolotu).
fn cv(eye: [f32; 3], tgt: [f32; 3]) -> View {
    let (a, b) = (ck(eye[0], eye[1], eye[2]), ck(tgt[0], tgt[1], tgt[2]));
    let mut v = view(a.to_array(), b.to_array());
    v.inside = true;
    v
}

fn sp(x: f32, y: f32, z: f32) -> [f32; 3] {
    ck(x, y, z).to_array()
}

fn tab(title: &'static str, eye: [f32; 3], tgt: [f32; 3], text: &'static str, m: CkMode) -> Tab {
    let mut t = Tab::new(title, cv(eye, tgt), text);
    t.ck = Some(m);
    t.plane(|p| {
        p.air = 1.0;
        p.gear_up = 1.0;
        p.thrust = 0.6;
    })
    .focus(Part::Cockpit)
}

fn elements() -> Vec<Element> {
    let efis = crate::model::cockpit::glare_spots(-1.0);
    let el = |name, desc, at: [f32; 3]| Element { name, desc, at: ck(at[0], at[1], at[2]) };
    vec![
        el("panel główny – sześć ekranów", "Przed pilotami jest sześć jednakowych ekranów: PFD i ND przed każdym pilotem, ECAM pośrodku, ekrany dokumentacji (OIT) na skrajach i wspólna mapa niżej.", [-0.44, 0.9, -0.76]),
        el("panel autopilota (FCU)", "Na osłonie nad ekranami: okienka prędkości, kursu, wysokości i prędkości pionowej oraz przyciski AP1, AP2 i A/THR.", [0.0, 1.1, -0.6]),
        el("panel górny", "Przełączniki wszystkich systemów: prąd, APU, powietrze, paliwo, ogrzewanie, gaszenie silników, światła i napisy w kabinie.", [0.0, 1.72, 0.0]),
        el("pulpit środkowy", "Dźwignie ciągu, klap i hamulców aerodynamicznych, przełączniki ENG MASTER i klawiatury z kulką (KCCU).", [0.0, 0.5, -0.1]),
        el("sidestick", "Joystick zamiast wolantu – jego ruchy trafiają do komputerów sterowania lotem (fly-by-wire). Czerwony przycisk pod kciukiem wyłącza autopilota i daje pierwszeństwo, spust z przodu włącza radio.", [-0.89, 0.74, -0.37]),
        el("dźwignie ciągu", "Po jednej na silnik; stałe położenia TOGA, FLX, CL i IDLE. W locie stoją w CL, a moc ustawia autociąg.", [0.0, 0.62, -0.3]),
        el("fotele pilotów", "Kapitan siedzi po lewej, pierwszy oficer po prawej. Fotele przesuwają się, żeby oczy pilota były zawsze w tym samym punkcie.", [-0.53, 1.1, 0.5]),
        el("ekran OIT", "Skrajny ekran przy burcie: elektroniczna dokumentacja – mapy lotnisk, listy kontrolne, obliczenia osiągów. Zastępuje papierowe teczki.", [-0.84, 0.86, -0.72]),
        el("ECAM", "Środkowy ekran: obroty i temperatury silników, paliwo, ostrzeżenia i lista czynności przy usterce.", [0.0, 0.84, -0.79]),
        el("dolny ekran – mapa", "Wspólny ekran na czole pulpitu: mapa trasy z pogodą albo strony komputera nawigacyjnego (FMS).", [0.0, 0.6, -0.68]),
        el("panel EFIS", "Po jednym na pilota, obok panelu autopilota: pokrętła trybu i zasięgu mapy ND, ciśnienie do wysokościomierza i przyciski warstw (lotniska, radiolatarnie, pogoda, ruch).", efis.0),
        el("MASTER WARN / CAUT", "Duże lampki przed oczami pilota: czerwona – zagrożenie, trzeba działać od razu; bursztynowa – usterka, wymaga uwagi. Naciśnięcie gasi lampkę i dźwięk.", efis.1),
        el("dźwignia podwozia", "Na panelu środkowym, z okrągłą rączką jak koło: w górę – podwozie się chowa, w dół – wysuwa. Nad nią pokrętło hamowania automatycznego (AUTO BRK).", [0.225, 0.69, -0.75]),
        el("klawiatura z kulką (KCCU)", "Po jednej na pilota: klawiatura i kulka jak w myszce. Tym piloci wpisują trasę i obsługują ekrany – A350 nie ma dotykowych ekranów.", [-0.25, 0.43, -0.38]),
        el("panel radiowy (RMP)", "Wybór częstotliwości radia i głośności odsłuchu – osobny dla każdego pilota.", [0.25, 0.41, -0.2]),
        el("ENG MASTER", "Dwie dźwignie za dźwigniami ciągu – po jednej na silnik. ON: paliwo i zapłon, silnik może ruszyć; OFF: silnik gaśnie.", [0.0, 0.43, -0.13]),
        el("dźwignia klap", "Z prawej strony pulpitu: położenia 0, 1, 2, 3 i FULL. Klapy wysuwa się do startu i lądowania, żeby skrzydło niosło przy małej prędkości.", [0.196, 0.5, 0.109]),
        el("hamulce aerodynamiczne", "Z lewej strony pulpitu (SPEED BRAKE): podnosi spojlery na skrzydłach, żeby szybciej zwolnić albo zejść niżej.", [-0.196, 0.49, 0.108]),
        el("tiller", "Mała kierownica przy burcie: skręca przednim kołem na ziemi, przy kołowaniu po lotnisku.", [-0.95, 0.6, -0.52]),
        el("pedały", "Wciskane stopami: w locie – ster kierunku, na ziemi – skręt przedniego koła; wciśnięte czubkami – hamulce kół.", [-0.53, 0.32, -0.95]),
        el("maska tlenowa", "W skrzynce przy burcie, pod ręką pilota. Zakłada się ją jednym ruchem przy spadku ciśnienia w kabinie albo dymie.", [-1.0, 0.7, 0.15]),
    ]
}

pub fn cockpit() -> Module {
    Module {
        id: "kokpit",
        title: "Kokpit",
        summary: "Stanowisko pilotów od środka: sześć ekranów (PFD, ND, ECAM), sidestick, panel autopilota, panel górny i pulpit z dźwigniami – każdy w działaniu",
        icon: icon::STEERING_WHEEL,
        part: Some(Part::Cockpit),
        elements: elements(),
        tabs: vec![
            tab(
                "Kokpit A350",
                [0.0, 1.48, 0.85],
                [0.0, 0.7, -0.6],
                "Tak wygląda miejsce pracy pilotów Airbusa A350. Kapitan siedzi po lewej, pierwszy oficer po prawej. Przed nimi jest **panel główny** z sześcioma dużymi ekranami, nad ekranami – **osłona przeciwsłoneczna** z panelem autopilota, a nad głowami – **panel górny** z przełącznikami wszystkich systemów. Między fotelami stoi **pulpit środkowy** z dźwigniami ciągu, klapami i klawiaturami.

Nie ma tu wolantów. Każdy pilot ma z boku mały **sidestick**, jak joystick – jego ruchy trafiają do komputerów, a dopiero te poruszają sterami. To tzw. **fly-by-wire** (sterowanie „po drucie”).

Kokpit jest zbudowany według zasady **„ciemnego kokpitu”**: gdy wszystko działa normalnie, lampki na przyciskach nie świecą. Zapalona lampka znaczy, że coś jest włączone nietypowo albo się zepsuło – od razu widać, gdzie patrzeć.

Kliknij podpis, żeby przeczytać, do czego służy dana część. Numery prowadzą do kolejnych zakładek.",
                CkMode::Home,
            )
            .spot(sp(0.53, 1.25, 0.4)),
            tab(
                "Sześć ekranów",
                [0.0, 1.17, 0.46],
                [0.0, 0.69, -0.74],
                "Dawniej kokpit był pełen okrągłych zegarów – w starszych samolotach kilkadziesiąt. Dziś wszystko jest na kilku dużych ekranach. W A350 jest ich sześć, wszystkie jednakowe i poziome. W górnym rzędzie: na skrajach ekrany **OIT** z dokumentacją, przed każdym pilotem ekran z **PFD** i **ND** obok siebie, a pośrodku górny ekran **ECAM**. Pod ND jest pasek **VD** – trasa widziana z boku, a pod PFD skrzynka wiadomości z kontrolą ruchu (**ATC MAILBOX**). Środkowy ekran dzieli się na dwie części: z lewej **ECAM** (silniki, ostrzeżenia i schemat systemu), z prawej ograniczenia i notatki **MEMO**. Szósty ekran leży niżej, na pochyłym czole pulpitu: wspólna **mapa** trasy z obrazem pogody.

Układ jest symetryczny – każdy pilot ma przed sobą to samo i może sam prowadzić samolot. Ekrany na środku są wspólne. Gdy jeden ekran się zepsuje, jego obraz można przenieść na sąsiedni.

Każdy ekran ma podpis. Ekrany pokazują lot w przelocie na wysokości ok. 11 km.",
                CkMode::Screens,
            )
            .wide(80.0)
            .spot(sp(0.0, 0.79, -0.75)),
            tab(
                "PFD – główny ekran lotu",
                [-0.533, 1.0, 0.02],
                [-0.533, 0.79, -0.785],
                "**PFD** (Primary Flight Display) to ekran, na który pilot patrzy najczęściej. Na środku jest **sztuczny horyzont**: niebieskie niebo i brązowa ziemia. Żółty znaczek pośrodku to samolot – gdy nos idzie w górę, horyzont schodzi w dół, a gdy samolot się przechyla, horyzont się pochyla.

Po lewej jest pionowa taśma **prędkości** (w węzłach – 100 węzłów to ok. 185 km/h), po prawej – taśma **wysokości** (w stopach – 1000 stóp to ok. 300 m) i wskaźnik wznoszenia. Na dole – **kurs**, czyli kierunek lotu. U góry pasek **FMA** mówi, co w tej chwili robi autopilot i autociąg.

Wybierz scenariusz – przebieg rusza sam. Gdy pilot coś przełącza, kamera podjeżdża do tego przycisku w kokpicie.",
                CkMode::Pfd,
            )
            .ctl(Ctl::Choice { field: e(EP::CkScn), label: "Scenariusz", options: PFD_SCN })
            .ctl(run())
            .spot(sp(-0.533, 0.76, -0.75)),
            tab(
                "ND – ekran nawigacyjny",
                [-0.345, 1.0, 0.02],
                [-0.345, 0.79, -0.785],
                "**ND** (Navigation Display) to mapa widziana z góry. Na dole ekranu jest symbol samolotu, a przed nim wycinek mapy: **zaplanowana trasa** (zielona), punkty, przez które przelatuje, i odległości. W rogach – prędkość względem ziemi i **wiatr** (skąd wieje i jak mocno).

Pokrętłem na panelu EFIS pilot zmienia **zasięg** mapy – od kilku do kilkuset mil morskich (1 mila morska to 1852 m). Na tym samym ekranie można włączyć obraz **radaru pogodowego** i inne samoloty w pobliżu. Na ziemi ND pokazuje plan lotniska: drogi kołowania i pasy.

Pilot zmienia zasięg mapy, a potem samolot skręca na nowy kurs – zobacz, jak obraca się mapa.",
                CkMode::Nd,
            )
            .ctl(run())
            .spot(sp(-0.345, 0.76, -0.75)),
            tab(
                "ECAM – silniki i alarmy",
                [0.05, 1.12, -0.05],
                [0.0, 0.68, -0.72],
                "**ECAM** to dwa ekrany pośrodku. Górny pokazuje **silniki**: ciąg (THR) i obroty wentylatora (N1), temperaturę spalin (EGT) i paliwo. Pod spodem pojawiają się komunikaty i **ostrzeżenia**. Dolny ekran pokazuje schematy **systemów** – silników, prądu, paliwa, drzwi i innych.

Gdy coś się psuje, ECAM nie tylko mówi *co*, ale też *co zrobić*: pod czerwonym albo bursztynowym tytułem wyświetla niebieską listę czynności. Piloci wykonują je po kolei, a wykonane polecenia same znikają z listy. Przy poważnym zagrożeniu miga też czerwona lampka **MASTER WARN** na osłonie przed pilotami.

Wybierz scenariusz – przebieg rusza sam.",
                CkMode::Ecam,
            )
            .ctl(Ctl::Choice { field: e(EP::CkScn), label: "Scenariusz", options: ECAM_SCN })
            .ctl(run())
            .spot(sp(-0.09, 0.79, -0.75)),
            tab(
                "Sidestick",
                [-0.3, 1.2, -0.05],
                [-0.89, 0.62, -0.36],
                "W Airbusie nie ma wolantu. Pilot steruje **sidestickiem** – małym joystickiem na konsoli z boku: kapitan lewą ręką, pierwszy oficer prawą. Sidestick nie jest połączony ze sterami linkami. Mierzy tylko, jak bardzo pilot go wychylił, a **komputery sterowania** decydują, jak poruszyć sterami, żeby samolot zrobił to, czego chce pilot. Sidesticki obu pilotów nie są ze sobą połączone i nie ruszają się razem.

Uchwyt jest wyprofilowany pod dłoń i stoi w gumowej osłonie. Pod kciukiem jest **czerwony przycisk**: krótkie naciśnięcie wyłącza autopilota, a przytrzymanie daje temu pilotowi **pierwszeństwo** – sidestick drugiego pilota przestaje działać (po ok. 40 s przytrzymania – aż do ponownego naciśnięcia). Pod palcem wskazującym z przodu jest **spust radia**: wciśnięty – pilot mówi do kontroli ruchu.

Dzięki komputerom Airbus lata inaczej niż samochód. Wychylenie sidesticka w bok znaczy „przechylaj się”, a puszczony sidestick – „zostań tak, jak jest”. Samolot sam trzyma przechylenie i kąt wznoszenia, bez stałego dociskania. Komputery pilnują też **granic**: nie pozwolą przechylić się bardziej niż o 67°, zadrzeć nosa za wysoko ani zwolnić tak, że skrzydło przestanie nieść.

Patrz na sidestick i na PFD w kokpicie.",
                CkMode::Stick,
            )
            .ctl(run())
            .spot(sp(-0.89, 0.77, -0.37)),
            tab(
                "Panel autopilota (FCU)",
                [0.0, 1.2, -0.05],
                [0.0, 1.0, -0.6],
                "Na osłonie nad ekranami jest **FCU** (Flight Control Unit) – panel autopilota. Ma cztery okienka z pokrętłami: **prędkość**, **kurs**, **wysokość** i **prędkość pionową**. Pośrodku są przyciski **AP1** i **AP2** (dwa niezależne autopiloty) oraz **A/THR** – autociąg, który sam ustawia moc silników.

Pokrętła działają na dwa sposoby. **Pociągnięte** – samolot leci według wartości, którą ustawił pilot (np. kurs 140°). **Wciśnięte** – według planu z komputera nawigacyjnego; wtedy w okienku są kreski i kropka. Na PFD pasek u góry (FMA) zawsze mówi, w którym trybie jest autopilot.

Pilot włącza autopilota, wybiera nową wysokość, nowy kurs, a na koniec nową prędkość.",
                CkMode::Fcu,
            )
            .ctl(run())
            .spot(sp(0.15, 1.07, -0.56)),
            tab(
                "Panel górny",
                [0.0, 0.98, 0.7],
                [0.0, 1.62, 0.0],
                "Nad głowami pilotów jest **panel górny** z przełącznikami systemów, pogrupowanymi w bloki: **ELEC** (prąd), **APU**, **AIR** (powietrze i klimatyzacja), **FUEL** (pompy paliwa), **ANTI ICE** (ogrzewanie przeciw oblodzeniu), **ENG FIRE** (gaszenie silników), **EXT LT** (światła zewnętrzne) i **SIGNS** (napisy w kabinie).

W locie piloci prawie go nie dotykają – większość systemów pracuje sama. Panel górny jest najważniejszy przed lotem, gdy kokpit „budzi się” do życia, i przy usterkach.

Samolot stoi „zimny i ciemny”, bez prądu. Zobacz, w jakiej kolejności piloci go uruchamiają i jak zapalają się ekrany.",
                CkMode::Overhead,
            )
            .ctl(run())
            .spot(sp(0.25, 1.62, 0.2)),
            tab(
                "Pulpit środkowy",
                [0.12, 1.35, 0.55],
                [0.0, 0.48, -0.25],
                "Między fotelami stoi **pulpit środkowy**. Na przodzie są dwie **dźwignie ciągu** – po jednej na silnik. W Airbusie dźwignie mają stałe położenia (zapadki): TOGA, FLX, CL i IDLE. W locie stoją zwykle w CL i się nie ruszają, bo moc ustawia autociąg.

Obok dźwigni ciągu leżą dwie **klawiatury z kulką** (KCCU) z jasną podpórką dłoni – nimi piloci obsługują ekrany. Tuż za dźwigniami jest panel **ENG** z przełącznikami **ENG MASTER** do uruchamiania silników, za nim panel sterowania ECAM, a po bokach panele radiowe. Dalej z lewej stoi dźwignia **hamulców aerodynamicznych** (SPEED BRAKE) i hamulec postojowy (PARK BRK), z prawej – dźwignia **klap** (FLAPS). Na samym końcu pośrodku są przełączniki transpondera i radaru (SURV), okrągły wskaźnik ciśnienia w hamulcach i pokrętło trymu steru kierunku.

Uruchomienie obu silników, ustawienie klap do startu, a potem start – z ruchem dźwigni, podwozia i klap.",
                CkMode::Pedestal,
            )
            .ctl(run())
            .spot(sp(0.05, 0.55, -0.2)),
        ],
    }
}
