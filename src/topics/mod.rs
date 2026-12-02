//! Rejestr modeli. Nowy model = moduł z funkcją `topic()` zwracającą `lesson::Topic` i wpis w `all()`.

pub mod airliner;
pub mod ck_tabs;
pub mod cy_tabs;
pub mod elec_tabs;
pub mod elements;
pub mod fus_tabs;
pub mod radar_tabs;
pub mod rec_tabs;
pub mod engine_tabs;

use crate::lesson::Topic;

pub fn all() -> Vec<Topic> {
    vec![airliner::topic()]
}

/// Modele zapowiedziane na stronie głównej (kolejne etapy przenoszenia do wersji natywnej).
pub struct Upcoming {
    pub title: &'static str,
    pub summary: &'static str,
    pub color: [u8; 3],
    pub glyph: &'static str,
}

pub const UPCOMING: &[Upcoming] = &[
    Upcoming { title: "Wulkan", summary: "Komora magmowa, erupcja i rodzaje wulkanów w przekroju 3D.", color: [224, 102, 43], glyph: crate::ui::theme::icon::MOUNTAINS },
    Upcoming { title: "Elektrownia wiatrowa", summary: "Turbina 4,5 MW: łopaty, gondola z przekładnią, droga prądu do sieci.", color: [13, 148, 136], glyph: crate::ui::theme::icon::WIND },
    Upcoming { title: "Elektrownia jądrowa", summary: "Reaktor w przekroju, reakcja łańcuchowa i bierne chłodzenie.", color: [2, 132, 199], glyph: crate::ui::theme::icon::ATOM },
    Upcoming { title: "Elektrownia wodna", summary: "Zapora, turbina Francisa i elektrownia szczytowo-pompowa.", color: [8, 145, 178], glyph: crate::ui::theme::icon::DROP },
    Upcoming { title: "Elektrownia węglowa", summary: "Kocioł, turbina, chłodnia kominowa i oczyszczanie spalin.", color: [180, 83, 9], glyph: crate::ui::theme::icon::FACTORY },
    Upcoming { title: "Komputer osobisty", summary: "Procesor od tranzystora, pamięć, dyski i karta graficzna.", color: [124, 58, 237], glyph: crate::ui::theme::icon::DESKTOP_TOWER },
    Upcoming { title: "Router Wi-Fi", summary: "Fale radiowe w mieszkaniu, pakiety, szyfrowanie i mesh.", color: [37, 99, 235], glyph: crate::ui::theme::icon::WIFI_HIGH },
];
