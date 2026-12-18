//! Renderer sceny 3D (wgpu): mapa cieni słońca, przebieg główny z MSAA ×4 i odwróconą głębią
//! (dokładność także z bliska, np. w kokpicie), niebo, płyta lotniska, szyby z przezroczystością.
//! Obraz trafia do tekstury, którą egui rysuje jak zwykły obrazek pod interfejsem.

mod environment;
pub mod screens;
pub mod streaks;
pub mod tex;

use std::num::NonZeroU64;

use eframe::egui;
use eframe::egui_wgpu::RenderState;
use glam::{Mat4, Vec3, Vec4};
use wgpu::util::DeviceExt;

use crate::geom::{Vertex, F_FLAME, F_GLASS};

const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const SAMPLES: u32 = 4;
const SHADOW_SIZE: u32 = 4096;
/// Reflektory rzucające cień (najmocniejsze zapalone) i rozmiar ich map cieni.
pub const SPOT_SHADOWS: usize = 8;
const SPOT_SIZE: u32 = 1024;
/// Odstęp macierzy reflektorów w buforze (wyrównanie przesunięć dynamicznych).
const SPOT_STRIDE: u64 = 256;
pub const MAX_NODES: usize = 512;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Globals {
    view_proj: [[f32; 4]; 4],
    inv_view_proj: [[f32; 4]; 4],
    light_vp: [[f32; 4]; 4],
    eye: [f32; 4],
    sun: [f32; 4],
    sky_top: [f32; 4],
    sky_hor: [f32; 4],
    p0: [f32; 4],
    p1: [f32; 4],
    cut: [f32; 4],
    misc: [f32; 4],
    p2: [f32; 4],
    p3: [f32; 4],
    apt: [f32; 4],
    /// Średni kolor warstw faktur (liniowo).
    tex_mean: [[f32; 4]; tex::MAX_LAYERS],
    /// Prostokąty naklejek w atlasie.
    stick: [[f32; 4]; tex::MAX_STICKERS],
    /// Prostokąty lic paneli w atlasie paneli.
    prect: [[f32; 4]; tex::MAX_PANELS],
    /// Warstwy faktur: powtórzenia na metr (x), siła (y), numer mapy normalnych + 1 (z), siła wypukłości (w).
    tex_par: [[f32; 4]; tex::MAX_LAYERS],
    /// Źródła światła: po trzy wektory (położenie i zasięg, kierunek i cos kąta stożka, kolor i natężenie).
    lights: [[f32; 4]; 3 * MAX_LIGHTS],
    /// Liczba źródeł światła (x).
    nlight: [f32; 4],
    /// Rzut z reflektorów rzucających cień.
    spot_vp: [[[f32; 4]; 4]; SPOT_SHADOWS],
    /// Warstwa mapy cieni każdego źródła światła + 1 (0 – bez cienia), po cztery w wektorze.
    lshadow: [[f32; 4]; MAX_LIGHTS / 4],
}

/// Najwięcej źródeł światła w klatce (reflektory i lampy samolotu).
pub const MAX_LIGHTS: usize = 48;

/// Blok węzłów jednego modelu w klatce: macierze i ustawienia (odbicie lustrzane, przesunięcie numerów części, przekrój).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct NodeBlock {
    m: [[f32; 16]; MAX_NODES],
    extra: [f32; 4],
    /// Rozmycie ruchu: numer próbki (x) z ilu (y) – próbka rysuje tylko swoje piksele.
    blur: [f32; 4],
}

/// Odstęp kolejnych bloków węzłów w buforze (wyrównanie przesunięć dynamicznych).
const BLOCK_STRIDE: u64 = (std::mem::size_of::<NodeBlock>() as u64).div_ceil(256) * 256;
/// Ile modeli można narysować w jednej klatce.
pub const MAX_DRAWS: usize = 24;

/// Jeden model w klatce: siatka z gniazda `mesh` w położeniu węzłów `nodes`.
#[derive(Clone)]
pub struct Draw {
    pub mesh: usize,
    pub nodes: Vec<Mat4>,
    /// Odbicie lustrzane (prawy silnik) – odwraca stronę przednią trójkątów.
    pub mirror: bool,
    /// Dodawane do numerów części tej siatki (rozróżnienie części samolotu i silnika).
    pub part_base: u32,
    /// Przekrój (ćwiartka albo dolna połowa) dotyczy tej siatki.
    pub cut: bool,
    /// Jasność płomieni tej siatki (0 – zgaszone, 1 – pełna moc).
    pub flame: f32,
    /// Rozmycie ruchu wirników: (numer próbki, liczba próbek); (0, 1) – bez rozmycia.
    pub blur: (u32, u32),
    /// Ugięcie końca skrzydła (m) – tylko siatka samolotu (węzeł 255 to wtedy macierz świata).
    pub flex: f32,
    /// Siatka cała mimo przekroju samolotu płaszczyzną symetrii (kontenery w ładowni przeciętego samolotu).
    pub whole: bool,
}

/// Wszystko, co zmienia się z klatki na klatkę.
pub struct Frame {
    pub view_proj: Mat4,
    pub eye: Vec3,
    /// Modele w klatce.
    pub draws: Vec<Draw>,
    pub time: f32,
    pub hover: u32,
    pub focus: u32,
    /// 0 – dzień, 1 – noc.
    pub night: f32,
    pub ground: bool,
    pub shadows: f32,
    /// Przekrój silnika: środek osi i połowa długości wycinanego odcinka.
    pub cut: Option<(Vec3, f32)>,
    /// Rentgen: poszycie (gondola, osłony) prawie przezroczyste.
    pub xray: bool,
    /// Rentgen poszycia samolotu za podanym x (otwarte usterzenie: ogon i stożek ogonowy).
    pub xray_x: Option<f32>,
    /// Lampa od strony kamery (wnętrze przekroju nie ginie w cieniu).
    pub fill: bool,
    /// Kamera w środku samolotu (kokpit) – maska szyb widoczna tylko z zewnątrz znika.
    pub inside: bool,
    /// Sam szkielet kadłuba: wyposażenie kabiny i ładowni (części 11 i 12, kontenery) nie jest rysowane.
    pub bare: bool,
    /// Przekrój całego samolotu płaszczyzną symetrii: 1 – zdjęta prawa połowa (z < 0), −1 – lewa, 0 – brak.
    pub half: f32,
    /// Załadunek: kontenery widoczne w ładowni przedniej do x i w tylnej od x.
    pub cargo: (f32, f32),
    /// Plaster: widoczne tylko to, co leży między z0 a z1 (zakładki na przekroju skrzydła).
    pub slab: Option<(f32, f32)>,
    /// Wycinana ćwiartka od dołu (osprzęt pod silnikiem).
    pub cut_lower: bool,
    /// Tło i oświetlenie studyjne (scena silnika).
    pub studio: bool,
    /// Lotnisko zamiast płyty postojowej: położenie samolotu (u, v), kurs (rad) i wysokość (m).
    pub airport: Option<[f32; 4]>,
    /// Ekrany kokpitu: wycinki atlasu na szybkach (puste – ekrany nie są rysowane).
    pub screens: Vec<screens::Quad>,
    /// Wyróżniona część poświatą ciągłą (np. część, w której jest porcja powietrza).
    pub glow: u32,
    /// Źródła światła w układzie świata: położenie, kierunek (stożek), kolor, natężenie, kąt stożka (°, 0 – punktowe), zasięg.
    pub lights: Vec<SceneLight>,
    /// Cząsteczki (wstęgi smug) w układzie świata i piksele na punkt egui (grubość wstęg).
    pub streaks: streaks::Batch,
    pub ppp: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct SceneLight {
    pub pos: Vec3,
    pub dir: Vec3,
    pub rgb: [f32; 3],
    pub power: f32,
    pub cone: f32,
    pub range: f32,
}

struct Mesh {
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    opaque: u32,
    glass: u32,
    flame: u32,
    /// Nieprzezroczyste trójkąty ułożone według węzła: (węzeł, początek, koniec) w indeksach. Węzły schowane
    /// (macierz bez części liniowej – wszystkie punkty w jednym miejscu) pomija się przy rysowaniu.
    nodes: Vec<(u16, u32, u32)>,
}

/// Węzeł zapisany w numerze części (jak `node_of` w shaderze).
fn node_of(part: u32) -> usize {
    (((part >> 16) & 255) | (((part >> 28) & 1) << 8)) as usize
}

/// Węzeł niewidoczny: macierz ściąga wszystkie punkty do jednego (np. zgaszona lampa, schowana część,
/// nieruchome części w próbkach rozmycia wirnika).
fn hidden(m: &Mat4) -> bool {
    m.x_axis.truncate() == Vec3::ZERO && m.y_axis.truncate() == Vec3::ZERO && m.z_axis.truncate() == Vec3::ZERO
}

/// Zakresy indeksów nieprzezroczystych trójkątów do narysowania przy węzłach `nodes` (sąsiednie złączone).
fn spans(m: &Mesh, nodes: &[Mat4]) -> Vec<std::ops::Range<u32>> {
    let mut out: Vec<std::ops::Range<u32>> = Vec::new();
    for &(n, a, b) in &m.nodes {
        if nodes.get(n as usize).is_some_and(hidden) {
            continue;
        }
        match out.last_mut() {
            Some(r) if r.end == a => r.end = b,
            _ => out.push(a..b),
        }
    }
    out
}

fn upload(device: &wgpu::Device, verts: &[Vertex], idx: &[u32]) -> Mesh {
    let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); 512];
    let mut glass_idx = Vec::new();
    let mut flame_idx = Vec::new();
    for t in idx.chunks(3) {
        let part = verts[t[0] as usize].part;
        let fl = part & F_FLAME;
        if fl == F_FLAME {
            flame_idx.extend_from_slice(t)
        } else if fl & F_GLASS != 0 {
            glass_idx.extend_from_slice(t)
        } else {
            buckets[node_of(part)].extend_from_slice(t)
        }
    }
    let mut opaque_idx = Vec::with_capacity(idx.len());
    let mut nodes = Vec::new();
    for (n, b) in buckets.into_iter().enumerate() {
        if !b.is_empty() {
            let a = opaque_idx.len() as u32;
            opaque_idx.extend(b);
            nodes.push((n as u16, a, opaque_idx.len() as u32));
        }
    }
    let opaque = opaque_idx.len() as u32;
    let glass = glass_idx.len() as u32;
    let flame = flame_idx.len() as u32;
    opaque_idx.extend(glass_idx);
    opaque_idx.extend(flame_idx);
    if opaque_idx.is_empty() {
        opaque_idx.extend_from_slice(&[0, 0, 0]);
    }
    let vb: &[u8] = if verts.is_empty() { &[0u8; std::mem::size_of::<Vertex>()] } else { bytemuck::cast_slice(verts) };
    let vbuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("wierzchołki"), contents: vb, usage: wgpu::BufferUsages::VERTEX });
    let ibuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("indeksy"), contents: bytemuck::cast_slice(&opaque_idx), usage: wgpu::BufferUsages::INDEX });
    Mesh { vbuf, ibuf, opaque, glass, flame, nodes }
}

struct Target {
    size: [u32; 2],
    msaa: wgpu::TextureView,
    depth: wgpu::TextureView,
    resolve: wgpu::TextureView,
    output: wgpu::TextureView,
    ao_bind: wgpu::BindGroup,
    id: egui::TextureId,
}

pub struct Renderer {
    ao_pipe: wgpu::RenderPipeline,
    mesh_pipe: wgpu::RenderPipeline,
    glass_pipe: wgpu::RenderPipeline,
    flame_pipe: wgpu::RenderPipeline,
    shadow_pipe: wgpu::RenderPipeline,
    ground_pipe: wgpu::RenderPipeline,
    sky_pipe: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    nodes: wgpu::Buffer,
    bind: wgpu::BindGroup,
    shadow_bind: wgpu::BindGroup,
    shadow_view: wgpu::TextureView,
    spot_pipe: wgpu::RenderPipeline,
    spot_layers: Vec<wgpu::TextureView>,
    spot_buf: wgpu::Buffer,
    spot_bind: wgpu::BindGroup,
    meshes: Vec<Mesh>,
    /// Cele: 0 – scena, 1 – drugi ekran (pulpit kokpitu w okienku).
    target: [Option<Target>; 2],
    /// Ekrany kokpitu (atlas obrazu), tworzone przy pierwszym użyciu.
    screens: Option<screens::Screens>,
    /// Cząsteczki – potok tworzony przy pierwszym użyciu.
    streaks: Option<streaks::Streaks>,
    tex_mean: [[f32; 4]; tex::MAX_LAYERS],
    nrm_layer: [f32; tex::MAX_LAYERS],
}

impl Renderer {
    pub fn new(rs: &RenderState, verts: &[Vertex], idx: &[u32]) -> Self {
        let device = &rs.device;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("scena"), source: wgpu::ShaderSource::Wgsl(include_str!("scene.wgsl").into()) });
        let globals = device.create_buffer(&wgpu::BufferDescriptor { label: Some("globals"), size: std::mem::size_of::<Globals>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let nodes = device.create_buffer(&wgpu::BufferDescriptor { label: Some("węzły"), size: BLOCK_STRIDE * MAX_DRAWS as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });

        let shadow_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("mapa cieni"),
            size: wgpu::Extent3d { width: SHADOW_SIZE, height: SHADOW_SIZE, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let shadow_view = shadow_tex.create_view(&Default::default());
        // mapy cieni reflektorów: jedna warstwa na reflektor
        let spot_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("mapy cieni reflektorów"),
            size: wgpu::Extent3d { width: SPOT_SIZE, height: SPOT_SIZE, depth_or_array_layers: SPOT_SHADOWS as u32 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let spot_view = spot_tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
        let spot_layers: Vec<wgpu::TextureView> = (0..SPOT_SHADOWS as u32)
            .map(|l| spot_tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2), base_array_layer: l, array_layer_count: Some(1), ..Default::default() }))
            .collect();
        let dummy_arr = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cienie reflektorów-zaślepka"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let dummy_arr_view = dummy_arr.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
        // osobny pusty cień do przebiegu cieni (nie można czytać i pisać tej samej tekstury naraz)
        let dummy = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cień-zaślepka"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let cmp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("porównanie cieni"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scena"),
            entries: &[
                wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: NonZeroU64::new(std::mem::size_of::<Globals>() as u64) }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: NonZeroU64::new(std::mem::size_of::<NodeBlock>() as u64) }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 2, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 3, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison), count: None },
                wgpu::BindGroupLayoutEntry { binding: 4, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 5, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 6, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
                wgpu::BindGroupLayoutEntry { binding: 7, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 8, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 9, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 10, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 11, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 12, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::Cube, multisampled: false }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 13, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
            ],
        });
        let env = environment::create(device, &rs.queue);
        let env_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let tx = tex::load(device, &rs.queue);
        let make_bind = |view: &wgpu::TextureView, spots: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("scena"),
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: globals.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &nodes, offset: 0, size: NonZeroU64::new(std::mem::size_of::<NodeBlock>() as u64) }) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(view) },
                    wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&cmp) },
                    wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&tx.mats) },
                    wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(&tx.stickers) },
                    wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::Sampler(&tx.sampler) },
                    wgpu::BindGroupEntry { binding: 7, resource: wgpu::BindingResource::TextureView(&tx.panels) },
                    wgpu::BindGroupEntry { binding: 8, resource: wgpu::BindingResource::TextureView(&tx.nmats) },
                    wgpu::BindGroupEntry { binding: 9, resource: wgpu::BindingResource::TextureView(&tx.npanels) },
                    wgpu::BindGroupEntry { binding: 10, resource: wgpu::BindingResource::TextureView(&tx.cabin) },
                    wgpu::BindGroupEntry { binding: 11, resource: wgpu::BindingResource::TextureView(spots) },
                    wgpu::BindGroupEntry { binding: 12, resource: wgpu::BindingResource::TextureView(&env) },
                    wgpu::BindGroupEntry { binding: 13, resource: wgpu::BindingResource::Sampler(&env_sampler) },
                ],
            })
        };
        let bind = make_bind(&shadow_view, &spot_view);
        let shadow_bind = make_bind(&dummy.create_view(&Default::default()), &dummy_arr_view);
        // rzut reflektora rysującego swoją mapę cieni (grupa 1, przesunięcie dynamiczne)
        let spot_buf = device.create_buffer(&wgpu::BufferDescriptor { label: Some("rzut reflektora"), size: SPOT_STRIDE * SPOT_SHADOWS as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let spot_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("reflektor"),
            entries: &[wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::VERTEX, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: NonZeroU64::new(64) }, count: None }],
        });
        let spot_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("reflektor"),
            layout: &spot_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &spot_buf, offset: 0, size: NonZeroU64::new(64) }) }],
        });
        let spot_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("cienie reflektorów"), bind_group_layouts: &[&layout, &spot_layout], push_constant_ranges: &[] });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("scena"), bind_group_layouts: &[&layout], push_constant_ranges: &[] });

        let vlayout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Unorm8x4, 3 => Uint32],
        };
        let ms = wgpu::MultisampleState { count: SAMPLES, ..Default::default() };
        let depth_main = |write: bool| {
            Some(wgpu::DepthStencilState { format: DEPTH, depth_write_enabled: write, depth_compare: wgpu::CompareFunction::GreaterEqual, stencil: Default::default(), bias: Default::default() })
        };
        let pipe = |label: &str, vs: &str, fs: &str, buffers: &[wgpu::VertexBufferLayout], blend: Option<wgpu::BlendState>, depth: Option<wgpu::DepthStencilState>| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pl),
                vertex: wgpu::VertexState { module: &shader, entry_point: Some(vs), compilation_options: Default::default(), buffers },
                fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some(fs), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format: COLOR, blend, write_mask: wgpu::ColorWrites::ALL })] }),
                primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
                depth_stencil: depth,
                multisample: ms,
                multiview: None,
                cache: None,
            })
        };
        let mesh_pipe = pipe("siatki", "vs_mesh", "fs_mesh", std::slice::from_ref(&vlayout), None, depth_main(true));
        let glass_pipe = pipe("szyby", "vs_mesh", "fs_mesh", std::slice::from_ref(&vlayout), Some(wgpu::BlendState::ALPHA_BLENDING), depth_main(false));
        // płomienie: dodawane do obrazu (świecą), bez zapisu głębi – zasłania je tylko to, co stoi przed nimi
        let add = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
        let flame_pipe = pipe("płomienie", "vs_mesh", "fs_flame", std::slice::from_ref(&vlayout), Some(wgpu::BlendState { color: add, alpha: add }), depth_main(false));
        let ground_pipe = pipe("płyta", "vs_ground", "fs_ground", &[], None, depth_main(true));
        let sky_pipe = pipe("niebo", "vs_sky", "fs_sky", &[], None, depth_main(false));
        let shadow_pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cienie"),
            layout: Some(&pl),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_shadow"), compilation_options: Default::default(), buffers: std::slice::from_ref(&vlayout) },
            fragment: None,
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: wgpu::DepthBiasState { constant: 2, slope_scale: 2.0, clamp: 0.0 },
            }),
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });

        let spot_pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cienie reflektorów"),
            layout: Some(&spot_pl),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_spot"), compilation_options: Default::default(), buffers: std::slice::from_ref(&vlayout) },
            fragment: None,
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: wgpu::DepthBiasState { constant: 4, slope_scale: 2.5, clamp: 0.0 },
            }),
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        let meshes = vec![upload(device, verts, idx)];
        log::info!("scena: {} wierzchołków, {} trójkątów", verts.len(), idx.len() / 3);
        let ao = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("SSAO"), source: wgpu::ShaderSource::Wgsl(include_str!("ao.wgsl").into()),
        });
        let ao_pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("SSAO"), layout: None,
            vertex: wgpu::VertexState { module: &ao, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState { module: &ao, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[Some(COLOR.into())] }),
            primitive: Default::default(), depth_stencil: None, multisample: Default::default(), multiview: None, cache: None,
        });
        Self { ao_pipe, mesh_pipe, glass_pipe, flame_pipe, shadow_pipe, ground_pipe, sky_pipe, globals, nodes, bind, shadow_bind, shadow_view, spot_pipe, spot_layers, spot_buf, spot_bind, meshes, target: [None, None], screens: None, streaks: None, tex_mean: tx.means, nrm_layer: tx.nrm_layer }
    }

    /// Wstawia albo podmienia siatkę w gnieździe `slot` (np. silnik przebudowany po zmianie parametrów).
    pub fn set_mesh(&mut self, rs: &RenderState, slot: usize, verts: &[Vertex], idx: &[u32]) {
        let m = upload(&rs.device, verts, idx);
        while self.meshes.len() <= slot {
            self.meshes.push(upload(&rs.device, &[], &[]));
        }
        self.meshes[slot] = m;
    }

    fn ensure_target(&mut self, rs: &RenderState, slot: usize, size: [u32; 2]) -> egui::TextureId {
        if let Some(t) = &self.target[slot] {
            if t.size == size {
                return t.id;
            }
        }
        let device = &rs.device;
        let mk = |label: &str, format: wgpu::TextureFormat, samples: u32, usage: wgpu::TextureUsages| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: samples,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let msaa = mk("obraz msaa", COLOR, SAMPLES, wgpu::TextureUsages::RENDER_ATTACHMENT);
        let depth = mk("głębia", DEPTH, SAMPLES, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING);
        let resolve = mk("obraz", COLOR, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING);
        let output = mk("obraz po SSAO", COLOR, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING);
        let ao_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("SSAO"), layout: &self.ao_pipe.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.globals.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&resolve) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&depth) },
            ],
        });
        let mut r = rs.renderer.write();
        let id = match self.target[slot].take() {
            Some(old) => {
                r.update_egui_texture_from_wgpu_texture(device, &output, wgpu::FilterMode::Linear, old.id);
                old.id
            }
            None => r.register_native_texture(device, &output, wgpu::FilterMode::Linear),
        };
        self.target[slot] = Some(Target { size, msaa, depth, resolve, output, ao_bind, id });
        id
    }

    /// Maluje obraz ekranów kokpitu (prymitywy egui we współrzędnych atlasu) do atlasu.
    pub fn paint_screens(&mut self, rs: &RenderState, prims: &[egui::ClippedPrimitive]) {
        self.screens.get_or_insert_with(|| screens::Screens::new(rs)).paint(rs, prims);
    }

    /// Rysuje klatkę do tekstury o rozmiarze `size` (piksele) i zwraca jej identyfikator w egui.
    pub fn render(&mut self, rs: &RenderState, size: [u32; 2], f: &Frame) -> egui::TextureId {
        self.render_to(rs, 0, size, f)
    }

    /// Drugi ekran (pulpit kokpitu w okienku): osobny cel, bez cząsteczek; rysowany po scenie.
    pub fn render_inset(&mut self, rs: &RenderState, size: [u32; 2], f: &Frame) -> egui::TextureId {
        self.render_to(rs, 1, size, f)
    }

    fn render_to(&mut self, rs: &RenderState, slot: usize, size: [u32; 2], f: &Frame) -> egui::TextureId {
        let size = [size[0].clamp(1, 8192), size[1].clamp(1, 8192)];
        let id = self.ensure_target(rs, slot, size);
        let night = f.night.clamp(0.0, 1.0);
        let sun_dir = environment::sun();
        // słońce: rzut prostokątny obejmujący samolot (rozpiętość 65 m) z zapasem
        let light_view = Mat4::look_at_rh(sun_dir * 120.0 + Vec3::new(0.0, -2.0, 0.0), Vec3::new(0.0, -2.0, 0.0), Vec3::Y);
        let light_proj = Mat4::orthographic_rh(-46.0, 46.0, -46.0, 46.0, 1.0, 260.0);
        let light_vp = light_proj * light_view;
        // reflektory rzucające cień: najmocniejsze zapalone stożki, każdy z własną mapą głębi
        let mut order: Vec<usize> = (0..f.lights.len().min(MAX_LIGHTS)).filter(|&i| f.lights[i].cone > 0.0).collect();
        order.sort_by(|&a, &b| f.lights[b].power.total_cmp(&f.lights[a].power));
        order.truncate(SPOT_SHADOWS);
        let spot_vps: Vec<Mat4> = order
            .iter()
            .map(|&i| {
                let l = &f.lights[i];
                let up = if l.dir.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
                let fov = (2.0 * l.cone * 1.15 + 4.0).min(170.0).to_radians();
                Mat4::perspective_rh(fov, 1.0, 0.12, l.range.max(1.0)) * Mat4::look_to_rh(l.pos, l.dir, up)
            })
            .collect();
        let day_top = Vec3::new(0.16, 0.36, 0.72);
        let day_hor = Vec3::new(0.62, 0.74, 0.86);
        let night_top = Vec3::new(0.004, 0.007, 0.02);
        let night_hor = Vec3::new(0.02, 0.03, 0.06);
        let g = Globals {
            view_proj: f.view_proj.to_cols_array_2d(),
            inv_view_proj: f.view_proj.inverse().to_cols_array_2d(),
            light_vp: light_vp.to_cols_array_2d(),
            eye: f.eye.extend(1.0).to_array(),
            sun: sun_dir.extend(1.25).to_array(),
            sky_top: day_top.lerp(night_top, night).extend(1.0).to_array(),
            sky_hor: day_hor.lerp(night_hor, night).extend(1.0).to_array(),
            p0: [f.time, f.hover as f32, f.focus as f32, night],
            p1: [f.shadows, if f.ground { 1.0 } else { 0.0 }, crate::model::a320::GROUND - f.airport.map(|a| a[3]).unwrap_or(0.0), if f.airport.is_some() { 3200.0 } else { 900.0 }],
            cut: f.cut.map(|(c, l)| [c.x, c.y, c.z, l]).unwrap_or([0.0; 4]),
            misc: [if f.xray_x.is_some() { 2.0 } else if f.xray { 1.0 } else { 0.0 }, f.glow as f32, if f.studio { 1.0 } else { 0.0 }, if f.cut_lower { -1.0 } else { 1.0 }],
            p2: [if f.bare { 2.0 } else if f.fill || f.studio { 1.0 } else { 0.0 }, if f.inside { 1.0 } else { 0.0 }, f.half, f.xray_x.unwrap_or(0.0)],
            p3: [f.cargo.0, f.cargo.1, f.slab.map(|s| s.0).unwrap_or(0.0), f.slab.map(|s| s.1).unwrap_or(-1.0)],
            apt: f.airport.map(|a| [a[0], a[1], a[2], 1.0]).unwrap_or([0.0; 4]),
            tex_mean: self.tex_mean,
            stick: std::array::from_fn(|i| tex::RECTS.get(i).copied().unwrap_or([0.0; 4])),
            prect: std::array::from_fn(|i| tex::PANEL_RECTS.get(i).copied().unwrap_or([0.0; 4])),
            tex_par: std::array::from_fn(|i| { let p = tex::LAYER_PARAMS[i]; [p[0], p[1], self.nrm_layer[i], p[2]] }),
            lights: {
                let mut a = [[0.0f32; 4]; 3 * MAX_LIGHTS];
                for (i, l) in f.lights.iter().take(MAX_LIGHTS).enumerate() {
                    let cos = if l.cone > 0.0 { l.cone.to_radians().cos() } else { -2.0 };
                    a[3 * i] = [l.pos.x, l.pos.y, l.pos.z, l.range];
                    a[3 * i + 1] = [l.dir.x, l.dir.y, l.dir.z, cos];
                    a[3 * i + 2] = [l.rgb[0], l.rgb[1], l.rgb[2], l.power];
                }
                a
            },
            nlight: [f.lights.len().min(MAX_LIGHTS) as f32, 0.0, 0.0, 0.0],
            spot_vp: std::array::from_fn(|k| spot_vps.get(k).copied().unwrap_or(Mat4::IDENTITY).to_cols_array_2d()),
            lshadow: {
                let mut a = [[0.0f32; 4]; MAX_LIGHTS / 4];
                for (k, &i) in order.iter().enumerate() {
                    a[i / 4][i % 4] = (k + 1) as f32;
                }
                a
            },
        };
        let queue = &rs.queue;
        queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(&g));
        for (k, m) in spot_vps.iter().enumerate() {
            queue.write_buffer(&self.spot_buf, k as u64 * SPOT_STRIDE, bytemuck::cast_slice(&m.to_cols_array()));
        }
        let draws: Vec<&Draw> = f.draws.iter().filter(|d| d.mesh < self.meshes.len()).take(MAX_DRAWS).collect();
        for (k, d) in draws.iter().enumerate() {
            let mut b = NodeBlock { m: [Mat4::IDENTITY.to_cols_array(); MAX_NODES], extra: [if d.mirror { 1.0 } else { 0.0 }, d.part_base as f32, if d.cut { 1.0 } else { 0.0 }, d.flame], blur: [d.blur.0 as f32, d.blur.1 as f32, d.flex, if d.whole { 1.0 } else { 0.0 }] };
            for (i, m) in d.nodes.iter().take(MAX_NODES).enumerate() {
                b.m[i] = m.to_cols_array();
            }
            queue.write_buffer(&self.nodes, k as u64 * BLOCK_STRIDE, bytemuck::bytes_of(&b));
        }

        if let Some(sc) = self.screens.as_mut() {
            sc.set(queue, f.view_proj, &f.screens);
        }
        if slot == 0 && (!f.streaks.i.is_empty() || self.streaks.is_some()) {
            self.streaks.get_or_insert_with(|| streaks::Streaks::new(rs)).set(rs, f.view_proj, size, f.ppp, &f.streaks);
        }
        // zakresy trójkątów do narysowania: bez węzłów schowanych (w próbkach rozmycia wirnika – cała reszta
        // silnika, w samolocie – zgaszone lampy i części innych zakładek)
        let vis: Vec<Vec<std::ops::Range<u32>>> = draws.iter().map(|d| spans(&self.meshes[d.mesh], &d.nodes)).collect();
        let t = self.target[slot].as_ref().expect("cel renderowania");
        let mut enc = rs.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("klatka") });
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cienie"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_view,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            if f.shadows > 0.0 {
                pass.set_pipeline(&self.shadow_pipe);
                // cień wirnika – z jednej próbki rozmycia
                for (k, d) in draws.iter().enumerate().filter(|(_, d)| d.blur.0 == 0) {
                    pass.set_bind_group(0, &self.shadow_bind, &[(k as u64 * BLOCK_STRIDE) as u32]);
                    let m = &self.meshes[d.mesh];
                    pass.set_vertex_buffer(0, m.vbuf.slice(..));
                    pass.set_index_buffer(m.ibuf.slice(..), wgpu::IndexFormat::Uint32);
                    for r in &vis[k] {
                        pass.draw_indexed(r.clone(), 0, 0..1);
                    }
                }
            }
        }
        // mapy cieni reflektorów
        for k in 0..spot_vps.len() {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cień reflektora"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.spot_layers[k],
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.spot_pipe);
            pass.set_bind_group(1, &self.spot_bind, &[(k as u64 * SPOT_STRIDE) as u32]);
            for (j, d) in draws.iter().enumerate().filter(|(_, d)| d.blur.0 == 0) {
                pass.set_bind_group(0, &self.shadow_bind, &[(j as u64 * BLOCK_STRIDE) as u32]);
                let m = &self.meshes[d.mesh];
                pass.set_vertex_buffer(0, m.vbuf.slice(..));
                pass.set_index_buffer(m.ibuf.slice(..), wgpu::IndexFormat::Uint32);
                for r in &vis[j] {
                    pass.draw_indexed(r.clone(), 0, 0..1);
                }
            }
        }
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scena"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &t.msaa,
                    resolve_target: Some(&t.resolve),
                    depth_slice: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Discard },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &t.depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.bind, &[0]);
            pass.set_pipeline(&self.sky_pipe);
            pass.draw(0..3, 0..1);
            if f.ground {
                pass.set_pipeline(&self.ground_pipe);
                pass.draw(0..6, 0..1);
            }
            pass.set_pipeline(&self.mesh_pipe);
            for (k, d) in draws.iter().enumerate() {
                pass.set_bind_group(0, &self.bind, &[(k as u64 * BLOCK_STRIDE) as u32]);
                let m = &self.meshes[d.mesh];
                pass.set_vertex_buffer(0, m.vbuf.slice(..));
                pass.set_index_buffer(m.ibuf.slice(..), wgpu::IndexFormat::Uint32);
                for r in &vis[k] {
                    pass.draw_indexed(r.clone(), 0, 0..1);
                }
            }
            // obraz ekranów kokpitu (przed szybami: widać go przez okna i szyby)
            if let Some(sc) = self.screens.as_ref() {
                sc.draw(&mut pass);
            }
            // szyby na końcu (przezroczyste, bez zapisu głębi)
            pass.set_pipeline(&self.glass_pipe);
            for (k, d) in draws.iter().enumerate() {
                let m = &self.meshes[d.mesh];
                if m.glass > 0 {
                    pass.set_bind_group(0, &self.bind, &[(k as u64 * BLOCK_STRIDE) as u32]);
                    pass.set_vertex_buffer(0, m.vbuf.slice(..));
                    pass.set_index_buffer(m.ibuf.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(m.opaque..m.opaque + m.glass, 0, 0..1);
                }
            }
            pass.set_pipeline(&self.flame_pipe);
            for (k, d) in draws.iter().enumerate() {
                let m = &self.meshes[d.mesh];
                if m.flame > 0 && d.flame > 0.01 {
                    pass.set_bind_group(0, &self.bind, &[(k as u64 * BLOCK_STRIDE) as u32]);
                    pass.set_vertex_buffer(0, m.vbuf.slice(..));
                    pass.set_index_buffer(m.ibuf.slice(..), wgpu::IndexFormat::Uint32);
                    let s = m.opaque + m.glass;
                    pass.draw_indexed(s..s + m.flame, 0, 0..1);
                }
            }
            // cząsteczki na końcu (przezroczyste wstęgi bez zapisu głębi)
            if let Some(st) = self.streaks.as_ref().filter(|_| slot == 0) {
                st.draw(&mut pass);
            }
        }
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("SSAO"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &t.output, resolve_target: None, depth_slice: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None,
            });
            pass.set_pipeline(&self.ao_pipe);
            pass.set_bind_group(0, &t.ao_bind, &[]);
            pass.draw(0..3, 0..1);
        }
        queue.submit(Some(enc.finish()));
        let _ = Vec4::ZERO;
        id
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn finishes_preserve_node_and_texture() {
        use crate::geom::{Finish, Mat, F_METAL, T_DARK, T_SHIFT};
        for finish in [Finish::Paint, Finish::Rubber, Finish::Composite, Finish::Brushed] {
            let mat = Mat::metal(0xcccccc, 0.5).tex(T_DARK).finish(finish);
            let part = mat.flags | crate::model::a320::node::bits(300) | 5;
            assert_eq!(super::node_of(part), 300);
            assert_eq!(part & (15 << T_SHIFT), T_DARK);
            assert_eq!(part & F_METAL, F_METAL);
            assert_eq!(part & 255, 5);
            assert_eq!(part >> 29, finish as u32);
        }
    }

    #[test]
    fn shader_validates() {
        for src in [include_str!("ao.wgsl"), include_str!("screens.wgsl"), include_str!("mips.wgsl")] {
            let m = naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(src)));
            naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&m).unwrap_or_else(|e| panic!("{e:?}"));
        }
        for src in [include_str!("streaks.wgsl")] {
            let m = naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(src)));
            naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&m).unwrap_or_else(|e| panic!("{e:?}"));
        }
        let src = include_str!("scene.wgsl");
        let m = naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(src)));
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&m).unwrap_or_else(|e| panic!("{e:?}"));
    }
}
