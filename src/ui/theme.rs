//! Wygląd jak w Grani: ciemne, lekko przezroczyste szkło nad sceną 3D, jeden niebieski akcent,
//! ikony Phosphor, Segoe UI z systemu.

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Sense, Stroke, TextStyle, Visuals};

pub use egui_phosphor::regular as icon;

pub const INK_0: Color32 = Color32::from_rgb(16, 18, 22);
pub const INK_1: Color32 = Color32::from_rgb(26, 29, 35);
pub const INK_2: Color32 = Color32::from_rgb(34, 38, 45);
pub const INK_3: Color32 = Color32::from_rgb(46, 51, 60);
pub const INK_4: Color32 = Color32::from_rgb(62, 68, 78);
pub const PAPER: Color32 = Color32::from_rgb(236, 239, 244);
pub const PAPER_2: Color32 = Color32::from_rgb(190, 196, 206);
pub const PAPER_3: Color32 = Color32::from_rgb(140, 147, 158);
/// Akcent programu.
pub const BRASS: Color32 = Color32::from_rgb(122, 176, 255);
pub const BRASS_DIM: Color32 = Color32::from_rgb(37, 60, 96);
pub const ON_ACCENT: Color32 = Color32::from_rgb(8, 20, 38);
/// Szkło nad sceną.
pub const GLASS_FILL: Color32 = Color32::from_rgba_premultiplied(20, 23, 29, 214);
pub const GLASS_EDGE: Color32 = Color32::from_rgba_premultiplied(30, 30, 30, 30);
pub const POPUP_FILL: Color32 = Color32::from_rgba_premultiplied(22, 25, 31, 246);

pub const TOP_BAR_H: f32 = 52.0;
pub const SIDEBAR_W: f32 = 440.0;

/// Rodzina pogrubiona (Segoe UI Semibold, jeśli jest w systemie).
pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn apply(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    let win = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let dir = std::path::Path::new(&win).join("Fonts");
    let load = |f: &str| std::fs::read(dir.join(f)).ok().map(|d| std::sync::Arc::new(egui::FontData::from_owned(d)));
    let mut bold_fam: Vec<String> = Vec::new();
    if let Some(d) = load("segoeui.ttf") {
        fonts.font_data.insert("segoe".into(), d);
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "segoe".into());
    }
    if let Some(d) = load("seguisb.ttf") {
        fonts.font_data.insert("segoe-sb".into(), d);
        bold_fam.push("segoe-sb".into());
    }
    // reszta jak w zwykłym piśmie: brakujące znaki i ikony
    bold_fam.extend(fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
    fonts.families.insert(bold(), bold_fam);
    for f in ["seguisym.ttf", "seguiemj.ttf"] {
        if let Some(d) = load(f) {
            fonts.font_data.insert(f.into(), d);
            for fam in [FontFamily::Proportional, bold()] {
                fonts.families.entry(fam).or_default().push(f.into());
            }
        }
    }
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.set_visuals_of(egui::Theme::Dark, visuals());
    ctx.style_mut(|s| {
        s.wrap_mode = Some(egui::TextWrapMode::Truncate);
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(12.0, 7.0);
        s.spacing.slider_width = 220.0;
        s.spacing.scroll = egui::style::ScrollStyle { floating: true, bar_width: 8.0, floating_width: 4.0, floating_allocated_width: 12.0, dormant_handle_opacity: 0.22, active_handle_opacity: 0.45, interact_handle_opacity: 0.85, dormant_background_opacity: 0.0, active_background_opacity: 0.0, interact_background_opacity: 0.12, ..egui::style::ScrollStyle::floating() };
        s.text_styles.insert(TextStyle::Heading, FontId::new(24.0, bold()));
        s.text_styles.insert(TextStyle::Body, FontId::new(15.0, FontFamily::Proportional));
        s.text_styles.insert(TextStyle::Button, FontId::new(14.5, FontFamily::Proportional));
        s.text_styles.insert(TextStyle::Small, FontId::new(12.5, FontFamily::Proportional));
        s.text_styles.insert(TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace));
    });
}

fn visuals() -> Visuals {
    let mut v = Visuals::dark();
    v.panel_fill = INK_1;
    v.window_fill = POPUP_FILL;
    v.extreme_bg_color = INK_0;
    v.faint_bg_color = INK_2;
    v.override_text_color = Some(PAPER);
    v.hyperlink_color = BRASS;
    v.selection.bg_fill = BRASS_DIM;
    v.selection.stroke = Stroke::new(1.0_f32, BRASS);
    v.window_corner_radius = CornerRadius::same(16);
    v.menu_corner_radius = CornerRadius::same(12);
    v.window_stroke = Stroke::new(1.0_f32, GLASS_EDGE);
    v.window_shadow = egui::Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(110) };
    v.popup_shadow = egui::Shadow { offset: [0, 6], blur: 22, spread: 0, color: Color32::from_black_alpha(100) };
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, INK_3);
    v.widgets.noninteractive.bg_fill = INK_1;
    v.widgets.inactive.bg_fill = INK_3;
    v.widgets.inactive.weak_bg_fill = Color32::from_white_alpha(10);
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.hovered.bg_fill = INK_4;
    v.widgets.hovered.weak_bg_fill = Color32::from_white_alpha(20);
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.active.bg_fill = BRASS_DIM;
    v.widgets.active.weak_bg_fill = BRASS_DIM;
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = CornerRadius::same(10);
    }
    v.slider_trailing_fill = true;
    v
}

/// Logo programu jako tekstura (wczytywane raz).
pub fn logo(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::new("logo");
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return t;
    }
    let img = match image::load_from_memory(include_bytes!("../../assets/icon.png")) {
        Ok(i) => {
            let rgba = i.to_rgba8();
            egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw())
        }
        Err(_) => egui::ColorImage::from_rgba_unmultiplied([1, 1], &[0, 0, 0, 0]),
    };
    let t = ctx.load_texture("logo", img, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

pub fn focus_ring(ui: &egui::Ui, resp: &egui::Response, rect: egui::Rect, radius: f32) {
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.expand(1.0), radius, Stroke::new(2.0_f32, BRASS), egui::StrokeKind::Outside);
    }
}

/// Mały nagłówek sekcji.
pub fn kicker(text: &str) -> egui::RichText {
    egui::RichText::new(text.to_uppercase()).size(11.5).color(PAPER_3).family(bold()).extra_letter_spacing(0.6)
}

/// Główny przycisk akcji.
pub fn primary(text: &str) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text.to_string()).color(ON_ACCENT).family(bold())).fill(BRASS).min_size(egui::vec2(110.0, 36.0))
}

/// Szklana powierzchnia unosząca się nad sceną.
pub fn glass() -> egui::Frame {
    egui::Frame::new()
        .fill(GLASS_FILL)
        .stroke(Stroke::new(1.0_f32, GLASS_EDGE))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::same(8))
}

/// Okrągły przycisk z samą ikoną.
pub fn icon_button(ui: &mut egui::Ui, glyph: &str, on: bool, hint: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(38.0, 38.0), Sense::click());
    focus_ring(ui, &resp, rect, 10.0);
    let p = ui.painter();
    let bg = if on {
        BRASS_DIM
    } else if resp.is_pointer_button_down_on() {
        Color32::from_white_alpha(30)
    } else if resp.hovered() {
        Color32::from_white_alpha(16)
    } else {
        Color32::TRANSPARENT
    };
    p.rect_filled(rect, 10.0, bg);
    p.text(rect.center(), egui::Align2::CENTER_CENTER, glyph, FontId::proportional(19.0), if on { BRASS } else { PAPER });
    resp.on_hover_text(hint)
}

/// Wiersz listy na całą szerokość: ikona/numer, podpis i opcjonalny opis.
pub fn row(ui: &mut egui::Ui, lead: &str, text: &str, sub: Option<&str>, on: bool) -> egui::Response {
    let h = if sub.is_some() { 52.0 } else { 36.0 };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), Sense::click());
    focus_ring(ui, &resp, rect, 10.0);
    let p = ui.painter();
    let bg = if on {
        BRASS_DIM
    } else if resp.hovered() {
        Color32::from_white_alpha(14)
    } else {
        Color32::TRANSPARENT
    };
    p.rect_filled(rect, 10.0, bg);
    let color = if on { BRASS } else { PAPER };
    p.text(rect.left_center() + egui::vec2(20.0, 0.0), egui::Align2::CENTER_CENTER, lead, FontId::proportional(17.0), color);
    let clip = ui.painter_at(rect.shrink2(egui::vec2(4.0, 0.0)));
    match sub {
        Some(s) => {
            clip.text(rect.left_top() + egui::vec2(42.0, 9.0), egui::Align2::LEFT_TOP, text, FontId::new(14.5, bold()), color);
            clip.text(rect.left_bottom() + egui::vec2(42.0, -9.0), egui::Align2::LEFT_BOTTOM, s, FontId::proportional(12.0), PAPER_3);
        }
        None => {
            clip.text(rect.left_center() + egui::vec2(42.0, 0.0), egui::Align2::LEFT_CENTER, text, FontId::proportional(14.5), color);
        }
    }
    resp
}

/// Przełącznik: podpis po lewej, suwak po prawej.
pub fn switch(ui: &mut egui::Ui, value: &mut bool, text: &str) -> egui::Response {
    let (rect, mut resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 34.0), Sense::click());
    focus_ring(ui, &resp, rect, 8.0);
    if resp.clicked() {
        *value = !*value;
        resp.mark_changed();
    }
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, 8.0, Color32::from_white_alpha(12));
    }
    p.text(rect.left_center() + egui::vec2(8.0, 0.0), egui::Align2::LEFT_CENTER, text, FontId::proportional(14.5), PAPER);
    let k = ui.ctx().animate_bool(resp.id, *value);
    let track = egui::Rect::from_center_size(rect.right_center() - egui::vec2(26.0, 0.0), egui::vec2(36.0, 20.0));
    p.rect_filled(track, 10.0, INK_4.lerp_to_gamma(BRASS, k));
    let x = egui::lerp(track.left() + 10.0..=track.right() - 10.0, k);
    p.circle_filled(egui::pos2(x, track.center().y), 8.0, PAPER_2.lerp_to_gamma(ON_ACCENT, k));
    resp
}

/// Przełącznik segmentowy (np. położenie klap): zwraca wybrany indeks po kliknięciu.
pub fn segments(ui: &mut egui::Ui, labels: &[&str], sel: Option<usize>) -> Option<usize> {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 34.0), Sense::hover());
    ui.painter().rect_filled(rect, 10.0, Color32::from_white_alpha(8));
    let n = labels.len().max(1) as f32;
    let cw = w / n;
    let mut out = None;
    for (i, l) in labels.iter().enumerate() {
        let r = egui::Rect::from_min_size(rect.min + egui::vec2(cw * i as f32, 0.0), egui::vec2(cw, 34.0)).shrink(3.0);
        let resp = ui.interact(r, ui.id().with(("seg", i)), Sense::click());
        let on = sel == Some(i);
        let p = ui.painter();
        if on {
            p.rect_filled(r, 8.0, BRASS);
        } else if resp.hovered() {
            p.rect_filled(r, 8.0, Color32::from_white_alpha(14));
        }
        p.text(r.center(), egui::Align2::CENTER_CENTER, *l, FontId::new(13.5, bold()), if on { ON_ACCENT } else { PAPER_2 });
        if resp.clicked() {
            out = Some(i);
        }
    }
    out
}

/// Kolor z tablicy RGB.
pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Powiadomienie na pasku przyklejonym do dołu sceny: tytuł w kolorze akcentu (z numerem kroku), tekst,
/// po prawej opcjonalnie zegar, a na górnej krawędzi pasek postępu kroków.
pub struct Note<'a> {
    pub title: Option<String>,
    pub body: &'a str,
    pub accent: Color32,
    /// Liczba kroków, bieżący krok i jego wypełnienie (0–1).
    pub progress: Option<(usize, usize, f32)>,
    /// Tekst po prawej stronie tytułu (np. zegar).
    pub right: Option<String>,
    /// Krycie całego paska (zanikanie).
    pub alpha: f32,
}

impl<'a> Note<'a> {
    pub fn text(body: &'a str) -> Self {
        Self { title: None, body, accent: BRASS, progress: None, right: None, alpha: 1.0 }
    }
}

fn note_key() -> egui::Id {
    egui::Id::new("dolny-pasek-powiadomien")
}

/// Wysokość paska powiadomień zajęta w tej klatce (0 – pasek ukryty).
pub fn note_height(ctx: &egui::Context) -> f32 {
    let f = ctx.cumulative_frame_nr();
    ctx.data(|d| d.get_temp::<(u64, f32)>(note_key())).filter(|(n, _)| *n == f).map_or(0.0, |(_, h)| h)
}

/// Rysuje powiadomienie na pasku u dołu sceny `scene` (na całą szerokość, bez marginesów). Kilka powiadomień
/// w jednej klatce układa się jedno nad drugim. Gdy nic nie jest pokazywane, paska nie ma.
pub fn bottom_note(p: &egui::Painter, scene: egui::Rect, n: Note) -> egui::Rect {
    let ctx = p.ctx().clone();
    let used = note_height(&ctx);
    let a = n.alpha.clamp(0.0, 1.0);
    let pad = egui::vec2(24.0, 12.0);
    let wrap = (scene.width() - 2.0 * pad.x).max(120.0);
    let title = n.title.as_ref().map(|t| p.layout_no_wrap(t.clone(), FontId::new(15.0, bold()), n.accent.gamma_multiply(a)));
    let right = n.right.as_ref().map(|t| p.layout_no_wrap(t.clone(), FontId::new(15.0, bold()), BRASS.gamma_multiply(a)));
    let body = (!n.body.is_empty()).then(|| p.layout(n.body.to_string(), FontId::proportional(14.0), PAPER_2.gamma_multiply(a), wrap));
    let th = title.as_ref().map_or(0.0, |g| g.size().y + 4.0).max(right.as_ref().map_or(0.0, |g| g.size().y + 4.0));
    let h = pad.y * 2.0 + th + body.as_ref().map_or(0.0, |g| g.size().y) + if n.progress.is_some() { 4.0 } else { 0.0 };
    let b = egui::Rect::from_min_max(egui::pos2(scene.left(), scene.bottom() - used - h), egui::pos2(scene.right(), scene.bottom() - used));
    // niewidoczne (przezroczyste albo poza obszarem rysowania – np. opis etapu, gdy kamera jest w kokpicie)
    // nie zajmuje miejsca: następne powiadomienie leży wtedy przy samym dole
    if a <= 0.01 || !p.clip_rect().intersects(b) {
        return b;
    }
    p.rect_filled(b, 0.0, Color32::from_rgb(20, 23, 29).gamma_multiply(0.94 * a));
    // górna krawędź: cienka linia w kolorze akcentu albo pasek postępu kroków
    match n.progress {
        Some((cnt, cur, fill)) if cnt > 0 => {
            let sw = b.width() / cnt as f32;
            for i in 0..cnt {
                let s = egui::Rect::from_min_size(egui::pos2(b.left() + i as f32 * sw, b.top()), egui::vec2(sw - 2.0, 4.0));
                p.rect_filled(s, 0.0, Color32::from_white_alpha(28).gamma_multiply(a));
                let f = if i < cur { 1.0 } else if i == cur { fill.clamp(0.0, 1.0) } else { 0.0 };
                if f > 0.0 {
                    p.rect_filled(egui::Rect::from_min_size(s.min, egui::vec2(s.width() * f, 4.0)), 0.0, n.accent.gamma_multiply(a));
                }
            }
        }
        _ => {
            p.line_segment([b.left_top(), b.right_top()], Stroke::new(1.5_f32, n.accent.gamma_multiply(0.7 * a)));
        }
    }
    let top = b.top() + pad.y + if n.progress.is_some() { 4.0 } else { 0.0 };
    if let Some(g) = title {
        p.galley(egui::pos2(b.left() + pad.x, top), g, PAPER);
    }
    if let Some(g) = right {
        p.galley(egui::pos2(b.right() - pad.x - g.size().x, top), g, PAPER);
    }
    if let Some(g) = body {
        p.galley(egui::pos2(b.left() + pad.x, top + th), g, PAPER_2);
    }
    let f = ctx.cumulative_frame_nr();
    ctx.data_mut(|d| d.insert_temp(note_key(), (f, used + h)));
    b
}
