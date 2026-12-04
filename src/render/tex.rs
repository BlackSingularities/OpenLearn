//! Tekstury kokpitu wszyte w program (`assets/kokpit.tex`, przygotowane narzędziem z `tools/tekstury`):
//! faktury materiałów (tablica warstw), atlas naklejek i atlas lic paneli, skompresowane do BC7, oraz mapy
//! normalnych (wypukłości: splot tkaniny, krawędzie bloków i przycisków) w BC5 – wszystko z gotowymi mipmapami.
//! Karta czyta BC7 bez rozpakowywania (4× mniej pamięci niż zwykły obraz). Gdy karta nie zna BC7,
//! faktury są neutralne (jednolity kolor jak dotąd), a naklejek nie widać.

/// Naklejki w atlasie (kolejność = numer w kolorze wierzchołka).
#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub enum Nak {
    PullPedals,
    CautionFeet,
    Exit,
    FireExting,
    OxygenMask,
    LifeVests,
    MaxLoad,
    StowWithCare,
    Lumbar,
    LgPins,
    Gloves,
    Flashlight,
    NoSmoking,
    BreathingHood,
    NoStowage,
    FirstAid,
    /// Świecące legendy przycisków panelu górnego.
    LegOn,
    LegAvail,
    LegFire,
    LegAlign,
}

/// Najwięcej naklejek (rozmiar tablicy w shaderze).
pub const MAX_STICKERS: usize = 32;

/// Prostokąty naklejek w atlasie (u0, v0, u1, v1) – wynik `tools/tekstury/wytnij.py`.
pub const RECTS: [[f32; 4]; 20] = [
    [0.003906, 0.015625, 0.184570, 0.386719],
    [0.192383, 0.015625, 0.347656, 0.375000],
    [0.355469, 0.015625, 0.525391, 0.332031],
    [0.533203, 0.015625, 0.662109, 0.214844],
    [0.003906, 0.417969, 0.367188, 0.613281],
    [0.375000, 0.417969, 0.625000, 0.601562],
    [0.632812, 0.417969, 0.754883, 0.601562],
    [0.003906, 0.644531, 0.290039, 0.792969],
    [0.297852, 0.644531, 0.637695, 0.785156],
    [0.645508, 0.644531, 0.837891, 0.773438],
    [0.845703, 0.644531, 0.989258, 0.773438],
    [0.003906, 0.824219, 0.257812, 0.949219],
    [0.265625, 0.824219, 0.482422, 0.945312],
    [0.490234, 0.824219, 0.795898, 0.945312],
    [0.803711, 0.824219, 0.996094, 0.933594],
    [0.673828, 0.015625, 0.747070, 0.251953],
    [0.755859, 0.015625, 0.814453, 0.109375],
    [0.822266, 0.015625, 0.880859, 0.109375],
    [0.888672, 0.015625, 0.947266, 0.109375],
    [0.755859, 0.140625, 0.814453, 0.234375],
];

/// Lica paneli w atlasie paneli (kolejność = numer w kolorze wierzchołka).
#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub enum Panel {
    /// Panel górny w całości (trzy kolumny bloków z przełącznikami), narysowany według A350.
    Overhead,
    /// Klawiatury z kulką i podpórką dłoni (KCCU) kapitana i pierwszego oficera.
    KccuL,
    KccuR,
    /// Panel radiowy z wyświetlaczem.
    Rmp,
    /// Tylne panele pulpitu po bokach.
    Rear,
    /// Tył środka pulpitu.
    Center,
    /// Płyta sidesticka z gumową osłoną na konsoli bocznej.
    Stick,
    /// Stolik na konsoli bocznej.
    Table,
    /// Panel z przyciskami na konsoli bocznej.
    SideKeys,
    /// Panel sterowania ECAM – tuż za dźwigniami ciągu.
    Ecp,
    /// Panel autopilota na osłonie przeciwsłonecznej.
    Fcu,
    /// Panel EFIS kapitana (QNH od burty, po lewej).
    Efis,
    /// Panel ENG (ENG MASTER 1 i 2, ENG START) za panelem ECAM.
    Eng,
    /// Panel EFIS pierwszego oficera (odbity: QNH od burty, po prawej).
    EfisR,
    /// Tylny panel pulpitu po prawej: FLAPS i drzwi kokpitu (lewy, `Rear` – SPEED BRAKE i PARK BRK).
    RearR,
}

/// Prostokąty lic paneli w atlasie (u0, v0, u1, v1).
pub const PANEL_RECTS: [[f32; 4]; 15] = [
    [0.000000, 0.000000, 0.502441, 0.918945],
    [0.658203, 0.235352, 0.804688, 0.418457],
    [0.808594, 0.235352, 0.955078, 0.418457],
    [0.506348, 0.235352, 0.654297, 0.441162],
    [0.506348, 0.445068, 0.613770, 0.595459],
    [0.729004, 0.445068, 0.883789, 0.583252],
    [0.506348, 0.001953, 0.667480, 0.231445],
    [0.671387, 0.001953, 0.831299, 0.231445],
    [0.835205, 0.001953, 0.997559, 0.231445],
    [0.506348, 0.856689, 0.664551, 0.928223],
    [0.506348, 0.599365, 0.829834, 0.724609],
    [0.506348, 0.728516, 0.735107, 0.852783],
    [0.668457, 0.856689, 0.826660, 0.925781],
    [0.739014, 0.728516, 0.967773, 0.852783],
    [0.617676, 0.445068, 0.725098, 0.595459],
];

/// Najwięcej lic paneli (rozmiar tablicy w shaderze).
pub const MAX_PANELS: usize = 16;

impl Panel {
    /// Proporcje lica (szerokość / długość) – atlas ma 4096 × 4096 px.
    pub fn aspect(self) -> f32 {
        let r = PANEL_RECTS[self as usize];
        (r[2] - r[0]) / (r[3] - r[1])
    }
}

impl Nak {
    /// Proporcje naklejki (szerokość / wysokość) – atlas ma 2048 × 512 px.
    pub fn aspect(self) -> f32 {
        let r = RECTS[self as usize];
        (r[2] - r[0]) * 2048.0 / ((r[3] - r[1]) * 512.0)
    }
}

pub const MAX_LAYERS: usize = 8;

/// Każda warstwa faktur: ile powtórzeń na metr, jak mocno faktura zmienia jasność (1 – jak w oryginale)
/// i siła wypukłości z mapy normalnych. Kolejność jak pliki `mat_*` (lakier, ciemna osłona, tkanina foteli,
/// wyściółka ścian, wykładzina).
pub const LAYER_PARAMS: [[f32; 3]; MAX_LAYERS] = [[1.8, 1.8, 1.0], [1.8, 1.8, 1.0], [6.5, 1.0, 1.0], [1.5, 1.4, 1.0], [8.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, 1.0]];

pub struct Tex {
    pub mats: wgpu::TextureView,
    pub stickers: wgpu::TextureView,
    pub panels: wgpu::TextureView,
    /// Mapy normalnych faktur (tylko warstwy, które je mają) i lic paneli.
    pub nmats: wgpu::TextureView,
    pub npanels: wgpu::TextureView,
    /// Atlas wyłożenia kabiny pasażerskiej (ściany z oknami, schowki, sufit – `assets/kabina.tex`).
    pub cabin: wgpu::TextureView,
    /// Numer mapy normalnych każdej warstwy faktur plus 1 (0 – warstwa płaska).
    pub nrm_layer: [f32; MAX_LAYERS],
    pub sampler: wgpu::Sampler,
    /// Średni kolor każdej warstwy faktur (liniowo) – shader dzieli przez niego, więc faktura zmienia
    /// tylko jasność wokół koloru materiału, a nie sam kolor.
    pub means: [[f32; 4]; MAX_LAYERS],
}

struct Img<'a> {
    w: u32,
    h: u32,
    layers: u32,
    mips: u32,
    means: Vec<[f32; 3]>,
    data: &'a [u8],
}

fn u32_at(b: &[u8], o: &mut usize) -> u32 {
    let v = u32::from_le_bytes(b[*o..*o + 4].try_into().unwrap());
    *o += 4;
    v
}

fn level_bytes(w: u32, h: u32, l: u32) -> usize {
    let (w, h) = ((w >> l).max(1), (h >> l).max(1));
    (w.div_ceil(4) * h.div_ceil(4) * 16) as usize
}

fn parse(b: &[u8]) -> Option<Vec<Img<'_>>> {
    if b.len() < 8 || &b[..4] != b"OLTX" {
        return None;
    }
    let mut o = 4;
    let n = u32_at(b, &mut o);
    let mut out = Vec::new();
    for _ in 0..n {
        let (w, h, layers, mips) = (u32_at(b, &mut o), u32_at(b, &mut o), u32_at(b, &mut o), u32_at(b, &mut o));
        let means = (0..layers).map(|_| [0; 3].map(|_| f32::from_bits(u32_at(b, &mut o)))).collect();
        let size = layers as usize * (0..mips).map(|l| level_bytes(w, h, l)).sum::<usize>();
        out.push(Img { w, h, layers, mips, means, data: b.get(o..o + size)? });
        o += size;
    }
    Some(out)
}

fn upload(device: &wgpu::Device, queue: &wgpu::Queue, img: &Img, label: &str, array: bool, format: wgpu::TextureFormat) -> wgpu::TextureView {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: img.w, height: img.h, depth_or_array_layers: img.layers },
        mip_level_count: img.mips,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let mut o = 0;
    for layer in 0..img.layers {
        for l in 0..img.mips {
            let (w, h) = ((img.w >> l).max(1), (img.h >> l).max(1));
            let n = level_bytes(img.w, img.h, l);
            queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: l, origin: wgpu::Origin3d { x: 0, y: 0, z: layer }, aspect: wgpu::TextureAspect::All },
                &img.data[o..o + n],
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w.div_ceil(4) * 16), rows_per_image: Some(h.div_ceil(4)) },
                wgpu::Extent3d { width: w.div_ceil(4) * 4, height: h.div_ceil(4) * 4, depth_or_array_layers: 1 },
            );
            o += n;
        }
    }
    tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(if array { wgpu::TextureViewDimension::D2Array } else { wgpu::TextureViewDimension::D2 }), ..Default::default() })
}

/// Zastępcza tekstura 1 × 1 (karta bez BC7): biała faktura albo przezroczysta naklejka.
fn plain(device: &wgpu::Device, queue: &wgpu::Queue, px: [u8; 4], array: bool) -> wgpu::TextureView {
    plain_fmt(device, queue, px, array, wgpu::TextureFormat::Rgba8UnormSrgb)
}

fn plain_fmt(device: &wgpu::Device, queue: &wgpu::Queue, px: [u8; 4], array: bool, format: wgpu::TextureFormat) -> wgpu::TextureView {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("faktura zastępcza"),
        size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: if array { MAX_LAYERS as u32 } else { 1 } },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for layer in 0..if array { MAX_LAYERS as u32 } else { 1 } {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: 0, origin: wgpu::Origin3d { x: 0, y: 0, z: layer }, aspect: wgpu::TextureAspect::All },
            &px,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4), rows_per_image: Some(1) },
            wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        );
    }
    tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(if array { wgpu::TextureViewDimension::D2Array } else { wgpu::TextureViewDimension::D2 }), ..Default::default() })
}

/// Atlas kabiny pasażerskiej (BC7 z mipmapami); bez niego wyłożenie jest jasnoszare.
fn cabin_atlas(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
    match parse(include_bytes!("../../assets/kabina.tex")) {
        Some(imgs) if imgs.len() == 1 => upload(device, queue, &imgs[0], "kabina", false, wgpu::TextureFormat::Bc7RgbaUnormSrgb),
        _ => plain(device, queue, [214, 216, 218, 255], false),
    }
}

pub fn load(device: &wgpu::Device, queue: &wgpu::Queue) -> Tex {
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("faktury"),
        // odbicia lustrzane na brzegach – wycinek powtarza się bez widocznych szwów
        address_mode_u: wgpu::AddressMode::MirrorRepeat,
        address_mode_v: wgpu::AddressMode::MirrorRepeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::FilterMode::Linear,
        anisotropy_clamp: 8,
        ..Default::default()
    });
    let mut means = [[1.0; 4]; MAX_LAYERS];
    let imgs = device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC).then(|| parse(include_bytes!("../../assets/kokpit.tex"))).flatten();
    match imgs {
        Some(imgs) if imgs.len() == 5 => {
            for (k, m) in imgs[0].means.iter().take(MAX_LAYERS).enumerate() {
                means[k] = [m[0], m[1], m[2], 1.0];
            }
            // mapy normalnych niosą w miejscu średniego koloru numer warstwy faktur, do której należą
            let mut nrm_layer = [0.0; MAX_LAYERS];
            for (n, m) in imgs[3].means.iter().enumerate() {
                if let Some(slot) = nrm_layer.get_mut(m[0] as usize) {
                    *slot = n as f32 + 1.0;
                }
            }
            let srgb = wgpu::TextureFormat::Bc7RgbaUnormSrgb;
            let rg = wgpu::TextureFormat::Bc5RgUnorm;
            Tex {
                mats: upload(device, queue, &imgs[0], "faktury", true, srgb),
                stickers: upload(device, queue, &imgs[1], "naklejki", false, srgb),
                panels: upload(device, queue, &imgs[2], "panele", false, srgb),
                nmats: upload(device, queue, &imgs[3], "normalne faktur", true, rg),
                npanels: upload(device, queue, &imgs[4], "normalne paneli", false, rg),
                cabin: cabin_atlas(device, queue),
                nrm_layer,
                sampler,
                means,
            }
        }
        _ => {
            log::warn!("karta bez kompresji BC7 – kokpit bez faktur i naklejek");
            // lica paneli w kolorze lakieru, normalne płaskie
            let flat = [128, 128, 255, 255];
            let lin = wgpu::TextureFormat::Rgba8Unorm;
            Tex {
                mats: plain(device, queue, [255; 4], true),
                stickers: plain(device, queue, [0; 4], false),
                panels: plain(device, queue, [154, 168, 182, 255], false),
                nmats: plain_fmt(device, queue, flat, true, lin),
                npanels: plain_fmt(device, queue, flat, false, lin),
                cabin: plain(device, queue, [214, 216, 218, 255], false),
                nrm_layer: [0.0; MAX_LAYERS],
                sampler,
                means,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn atlas_parses() {
        let imgs = super::parse(include_bytes!("../../assets/kokpit.tex")).expect("kokpit.tex");
        assert_eq!(imgs.len(), 5);
        assert!(imgs[0].layers as usize <= super::MAX_LAYERS);
        assert_eq!((imgs[1].w, imgs[1].h), (2048, 512));
        assert_eq!((imgs[2].w, imgs[2].h), (4096, 4096));
        assert_eq!((imgs[4].w, imgs[4].h), (4096, 4096));
        assert!(super::PANEL_RECTS.len() <= super::MAX_PANELS);
        assert!(super::RECTS.len() <= super::MAX_STICKERS);
        let cab = super::parse(include_bytes!("../../assets/kabina.tex")).expect("kabina.tex");
        assert_eq!((cab.len(), cab[0].w, cab[0].h), (1, 2048, 2048));
    }
}
