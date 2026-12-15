//! Liniowa mapa HDR otoczenia lotniska. Kolejne poziomy zawierają splot
//! z rozkładem GGX, ostatni – światło rozproszone (próbki cosinusowe).
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;
use wgpu::util::{DeviceExt, TextureDataOrder};

const SIZE: u32 = 128;
const LEVELS: u32 = 8;

fn direction(face: u32, x: f32, y: f32) -> Vec3 {
    match face {
        0 => Vec3::new(1.0, -y, -x),
        1 => Vec3::new(-1.0, -y, x),
        2 => Vec3::new(x, 1.0, y),
        3 => Vec3::new(x, -1.0, -y),
        4 => Vec3::new(x, -y, 1.0),
        _ => Vec3::new(-x, -y, -1.0),
    }
    .normalize()
}

fn noise(p: Vec2) -> f32 {
    let a = p.floor().as_ivec2();
    let t = p - p.floor();
    let u = t * t * (Vec2::splat(3.0) - 2.0 * t);
    let hash = |x: i32, y: i32| {
        let v = ((a.x + x) as u32).wrapping_mul(0x9e3779b9)
            ^ ((a.y + y) as u32).wrapping_mul(0x85ebca6b);
        (v ^ (v >> 16)).wrapping_mul(0x7feb352d) as f32 / u32::MAX as f32
    };
    let row = |y| hash(0, y) * (1.0 - u.x) + hash(1, y) * u.x;
    row(0) * (1.0 - u.y) + row(1) * u.y
}

fn radiance(d: Vec3, sun: Vec3) -> Vec3 {
    let horizon = Vec3::new(0.65, 0.77, 0.93);
    let apron = Vec3::new(0.235, 0.224, 0.212);
    if d.y < 0.0 {
        return apron.lerp(horizon, (-32.0 * d.y.abs()).exp() * 0.45);
    }
    let sky = horizon.lerp(Vec3::new(0.125, 0.30, 0.66), d.y.sqrt());
    let p = Vec2::new(d.x, d.z) * (3.4 / (d.y + 0.14));
    let cloud = noise(p) * 0.58 + noise(p * 2.3) * 0.29 + noise(p * 5.2) * 0.13;
    let cover = ((cloud - 0.52) * 3.8).clamp(0.0, 1.0) * (d.y * 6.0).min(1.0);
    // Szeroka poświata. Bezpośredni blask tarczy oblicza osobno shader.
    let mu = sun.dot(d).max(0.0);
    sky.lerp(Vec3::new(1.05, 1.09, 1.14), cover * 0.74)
        + Vec3::new(1.0, 0.91, 0.78) * (mu.powi(24) * 0.38 + mu.powi(220) * 3.4)
}

fn filtered(n: Vec3, level: u32, sun: Vec3) -> Vec3 {
    if level == 0 {
        return radiance(n, sun);
    }
    let t = n.any_orthonormal_vector();
    let b = n.cross(t);
    let diffuse = level == LEVELS - 1;
    let a2 = (level as f32 / (LEVELS - 2) as f32).powi(4);
    let count = if level >= 4 { 256 } else { 32 };
    let mut total = Vec3::ZERO;
    let mut weight = 0.0;
    for i in 0..count {
        let u = (i as f32 + 0.5) / count as f32;
        let (s, c) = (TAU * 0.618034 * i as f32).sin_cos();
        let z = if diffuse {
            u.sqrt()
        } else {
            2.0 * (1.0 - u) / (1.0 + (a2 - 1.0) * u) - 1.0
        };
        if z <= 0.0 {
            continue;
        }
        let d = n * z + (t * c + b * s) * (1.0 - z * z).max(0.0).sqrt();
        let w = if diffuse { 1.0 } else { z };
        total += radiance(d, sun) * w;
        weight += w;
    }
    total / weight
}

pub fn sun() -> Vec3 {
    Vec3::new(-0.45, 0.78, 0.43).normalize()
}

pub fn create(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
    let mut pixels = Vec::<u16>::new();
    let sun = sun();
    for face in 0..6 {
        for level in 0..LEVELS {
            let size = SIZE >> level;
            let coord = |i| (i as f32 + 0.5) * 2.0 / size as f32 - 1.0;
            for y in 0..size {
                for x in 0..size {
                    let color = filtered(direction(face, coord(x), coord(y)), level, sun);
                    pixels.extend(
                        color
                            .extend(1.0)
                            .to_array()
                            .map(|v| half::f16::from_f32(v).to_bits()),
                    );
                }
            }
        }
    }
    let tex = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: Some("IBL lotniska"),
            size: wgpu::Extent3d {
                width: SIZE,
                height: SIZE,
                depth_or_array_layers: 6,
            },
            mip_level_count: LEVELS,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        TextureDataOrder::LayerMajor,
        bytemuck::cast_slice(&pixels),
    );
    tex.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::Cube),
        ..Default::default()
    })
}

#[test]
fn hdr_and_roughness() {
    let peak = filtered(sun(), 0, sun());
    assert!(peak.max_element() > 1.0);
    for level in 1..LEVELS {
        let c = filtered(sun(), level, sun());
        assert!(c.is_finite() && c.min_element() > 0.0 && c.max_element() < peak.max_element());
    }
}
