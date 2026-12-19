//! Tekstury wszyte w program (format `OLTX` z narzędzia `tools/tekstury`): faktury materiałów (tablica warstw),
//! atlas naklejek i atlas lic paneli w BC7 oraz mapy normalnych w BC5 – z gotowymi mipmapami.
//!
//! Po przejściu na A320 program nie ma jeszcze własnych tekstur (kokpit i kabina A350 poszły do kosza):
//! wszystkie faktury są neutralne, a naklejek i lic paneli nie widać. Czytnik formatu zostaje – przyda się,
//! gdy powstaną tekstury A320.

/// Najwięcej naklejek (rozmiar tablicy w shaderze).
pub const MAX_STICKERS: usize = 32;

/// Prostokąty naklejek w atlasie (u0, v0, u1, v1). Kokpit i kabina A320 dostaną własny atlas.
pub const RECTS: [[f32; 4]; 0] = [];

/// Najwięcej lic paneli (rozmiar tablicy w shaderze).
pub const MAX_PANELS: usize = 16;

/// Prostokąty lic paneli w atlasie paneli (u0, v0, u1, v1).
pub const PANEL_RECTS: [[f32; 4]; 0] = [];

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
    /// Atlas wyłożenia kabiny pasażerskiej.
    pub cabin: wgpu::TextureView,
    /// Numer mapy normalnych każdej warstwy faktur plus 1 (0 – warstwa płaska).
    pub nrm_layer: [f32; MAX_LAYERS],
    pub sampler: wgpu::Sampler,
    /// Średni kolor każdej warstwy faktur (liniowo) – shader dzieli przez niego, więc faktura zmienia
    /// tylko jasność wokół koloru materiału, a nie sam kolor.
    pub means: [[f32; 4]; MAX_LAYERS],
}

#[allow(dead_code)] // czytnik tekstur czeka na atlasy A320
struct Img<'a> {
    w: u32,
    h: u32,
    layers: u32,
    mips: u32,
    means: Vec<[f32; 3]>,
    data: &'a [u8],
}

#[allow(dead_code)] // czytnik tekstur czeka na atlasy A320
fn u32_at(b: &[u8], o: &mut usize) -> u32 {
    let v = u32::from_le_bytes(b[*o..*o + 4].try_into().unwrap());
    *o += 4;
    v
}

#[allow(dead_code)] // czytnik tekstur czeka na atlasy A320
fn level_bytes(w: u32, h: u32, l: u32) -> usize {
    let (w, h) = ((w >> l).max(1), (h >> l).max(1));
    (w.div_ceil(4) * h.div_ceil(4) * 16) as usize
}

#[allow(dead_code)] // czytnik tekstur czeka na atlasy A320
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

#[allow(dead_code)] // czytnik tekstur czeka na atlasy A320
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

/// Atlas tekstur kokpitu A320 (pięć plików JPEG modelu kokpitu) z mipmapami liczonymi tutaj (średnia 2×2).
fn cockpit_atlas(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
    use crate::model::a320_ckmesh::{ATLAS, IMAGES};
    let (w, h) = (ATLAS[0] as usize, ATLAS[1] as usize);
    let mut px = vec![0u8; w * h * 4];
    for &(bytes, x0, y0, s) in &IMAGES {
        let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg).expect("tekstura kokpitu").to_rgba8();
        let img = if img.width() != s { image::imageops::resize(&img, s, s, image::imageops::FilterType::Triangle) } else { img };
        for y in 0..s as usize {
            let src = &img.as_raw()[y * s as usize * 4..(y + 1) * s as usize * 4];
            let o = ((y0 as usize + y) * w + x0 as usize) * 4;
            px[o..o + s as usize * 4].copy_from_slice(src);
        }
    }
    let levels = 7;
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("atlas kokpitu"),
        size: wgpu::Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let (mut lw, mut lh) = (w, h);
    for l in 0..levels {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: l, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            &px,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(lw as u32 * 4), rows_per_image: Some(lh as u32) },
            wgpu::Extent3d { width: lw as u32, height: lh as u32, depth_or_array_layers: 1 },
        );
        if l + 1 == levels {
            break;
        }
        // następny poziom: średnia czterech pikseli w przestrzeni liniowej (przybliżenie potęgą 2)
        let (nw, nh) = (lw / 2, lh / 2);
        let mut next = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                for c in 0..4 {
                    let at = |xx: usize, yy: usize| px[(yy * lw + xx) * 4 + c] as f32 / 255.0;
                    let q = [at(2 * x, 2 * y), at(2 * x + 1, 2 * y), at(2 * x, 2 * y + 1), at(2 * x + 1, 2 * y + 1)];
                    let v = if c == 3 { q.iter().sum::<f32>() / 4.0 } else { (q.iter().map(|v| v * v).sum::<f32>() / 4.0).sqrt() };
                    next[(y * nw + x) * 4 + c] = (v * 255.0 + 0.5) as u8;
                }
            }
        }
        px = next;
        lw = nw;
        lh = nh;
    }
    tex.create_view(&wgpu::TextureViewDescriptor::default())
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
    // faktury neutralne, normalne płaskie
    let flat = [128, 128, 255, 255];
    let lin = wgpu::TextureFormat::Rgba8Unorm;
    Tex {
        mats: plain(device, queue, [255; 4], true),
        stickers: plain(device, queue, [0; 4], false),
        panels: plain(device, queue, [154, 168, 182, 255], false),
        nmats: plain_fmt(device, queue, flat, true, lin),
        npanels: plain_fmt(device, queue, flat, false, lin),
        cabin: cockpit_atlas(device, queue),
        nrm_layer: [0.0; MAX_LAYERS],
        sampler,
        means: [[1.0; 4]; MAX_LAYERS],
    }
}
