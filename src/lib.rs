//! Open Learn – modele 3D prawdziwych rzeczy rozbierane na części krok po kroku.
//! Natywny program (Rust, wgpu, egui): własny renderer, modele budowane z równań i lekcje jako dane.

pub mod anim;
pub mod app;
pub mod camera;
pub mod flight;
pub mod geom;
pub mod glyph;
pub mod lesson;
pub mod model;
pub mod render;
pub mod gl;
pub mod ll;
pub mod ap;
pub mod dr;
pub mod fu;
pub mod wx;
pub mod rc;
pub mod el;
pub mod ck;
pub mod story;
pub mod tl;
pub mod topics;
pub mod ui;
pub mod updater;
pub mod wl;

pub fn run() -> eframe::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info,wgpu_core=warn,wgpu_hal=warn,naga=warn")).init();
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).unwrap_or_default();
    // zrzuty (OPENLEARN_SHOT) – okno poza ekranem, bez ramki, bez miejsca na pasku zadań i bez zabierania klawiatury
    let hidden = std::env::var_os("OPENLEARN_SHOT").is_some();
    let place = |v: eframe::egui::ViewportBuilder| if hidden { v.with_position([-20000.0, -20000.0]).with_decorations(false).with_taskbar(false).with_active(false) } else { v };
    let options = eframe::NativeOptions {
        viewport: place(eframe::egui::ViewportBuilder::default())
            .with_title("Open Learn")
            .with_app_id("openlearn")
            .with_inner_size([1480.0, 920.0])
            .with_min_inner_size([1100.0, 680.0])
            .with_icon(icon),
        renderer: eframe::Renderer::Wgpu,
        persist_window: !hidden,
        wgpu_options: wgpu_config(),
        ..Default::default()
    };
    eframe::run_native("Open Learn", options, Box::new(|cc| Ok(Box::new(app::App::new(cc)))))
}

/// Grafika: najpierw DirectX 12, potem Vulkan; karta oddzielna przed zintegrowaną.
fn wgpu_config() -> eframe::egui_wgpu::WgpuConfiguration {
    use eframe::egui_wgpu::{self, WgpuSetup, WgpuSetupCreateNew};
    let mut setup = WgpuSetupCreateNew::default();
    // bez warstw walidacji i debugowania także w wersji deweloperskiej (spowalniają każde wywołanie grafiki,
    // obraz ten sam); w razie potrzeby włącza je WGPU_VALIDATION=1 / WGPU_DEBUG=1
    setup.instance_descriptor.flags = wgpu::InstanceFlags::empty().with_env();
    // model samolotu ze wszystkimi wnętrzami może mieć kilka milionów wierzchołków – bufor większy niż
    // domyślne 256 MB, w granicach tego, na co pozwala karta
    setup.device_descriptor = std::sync::Arc::new(|adapter: &wgpu::Adapter| {
        let base = if adapter.get_info().backend == wgpu::Backend::Gl { wgpu::Limits::downlevel_webgl2_defaults() } else { wgpu::Limits::default() };
        wgpu::DeviceDescriptor {
            label: Some("openlearn"),
            // tekstury kokpitu są w BC7 – włączone, jeśli karta je zna (na komputerach stacjonarnych zawsze)
            required_features: adapter.features() & wgpu::Features::TEXTURE_COMPRESSION_BC,
            required_limits: wgpu::Limits { max_texture_dimension_2d: 8192, max_buffer_size: adapter.limits().max_buffer_size.max(base.max_buffer_size), ..base },
            ..Default::default()
        }
    });
    setup.native_adapter_selector = Some(std::sync::Arc::new(|adapters: &[wgpu::Adapter], surface: Option<&wgpu::Surface<'_>>| {
        let score = |a: &wgpu::Adapter| {
            let info = a.get_info();
            let kind = match info.device_type {
                wgpu::DeviceType::DiscreteGpu => 3,
                wgpu::DeviceType::IntegratedGpu => 2,
                wgpu::DeviceType::VirtualGpu => 1,
                _ => 0,
            };
            let backend = match info.backend {
                wgpu::Backend::Dx12 => 2,
                wgpu::Backend::Vulkan => 1,
                _ => 0,
            };
            (kind, backend)
        };
        let best = adapters
            .iter()
            .filter(|a| surface.is_none_or(|s| a.is_surface_supported(s)))
            .max_by_key(|a| score(a))
            .cloned()
            .ok_or_else(|| "brak karty graficznej zgodnej z oknem".to_string())?;
        let info = best.get_info();
        log::info!("GPU: {} ({:?})", info.name, info.backend);
        Ok(best)
    }));
    egui_wgpu::WgpuConfiguration { wgpu_setup: WgpuSetup::CreateNew(setup), ..Default::default() }
}
