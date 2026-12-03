//! Pakuje tekstury kokpitu do jednego pliku `assets/kokpit.tex`, który program wszywa w siebie.
//!
//! Wejście: folder z wynikiem `wytnij.py` (faktury `mat_*.png` 1024 × 1024, atlas `naklejki.png`, atlas `panele.png`).
//! Każda tekstura jest zmniejszana na kolejne poziomy mipmap (filtr pudełkowy w przestrzeni liniowej,
//! naklejki ważone przezroczystością) i kompresowana do BC7 – karta graficzna czyta ją bez rozpakowywania.
//!
//! Format (little-endian): `OLTX`, liczba tekstur; dla każdej: szerokość, wysokość, warstwy, poziomy mipmap,
//! potem dla każdej warstwy średni kolor (3 × f32, liniowo), a na końcu bloki BC7 – warstwa po warstwie,
//! w warstwie poziom po poziomie.
//!
//!   cargo run --release -- <folder z PNG> <plik wyjściowy>

use std::io::Write;

fn to_lin(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb(l: f32) -> u8 {
    let l = l.clamp(0.0, 1.0);
    let c = if l <= 0.0031308 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
    (c * 255.0 + 0.5) as u8
}

/// Obraz w przestrzeni liniowej: RGB pomnożone przez alfę i alfa.
struct Lin {
    w: usize,
    h: usize,
    px: Vec<[f32; 4]>,
}

impl Lin {
    fn from_rgba(img: &image::RgbaImage) -> Self {
        let px = img.pixels().map(|p| {
            let a = p[3] as f32 / 255.0;
            [to_lin(p[0]) * a, to_lin(p[1]) * a, to_lin(p[2]) * a, a]
        });
        Self { w: img.width() as usize, h: img.height() as usize, px: px.collect() }
    }

    fn half(&self) -> Self {
        let (w, h) = (self.w / 2, self.h / 2);
        let mut px = vec![[0.0; 4]; w * h];
        for y in 0..h {
            for x in 0..w {
                let mut s = [0.0; 4];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let p = self.px[(2 * y + dy) * self.w + 2 * x + dx];
                    for k in 0..4 {
                        s[k] += p[k] * 0.25;
                    }
                }
                px[y * w + x] = s;
            }
        }
        Self { w, h, px }
    }

    /// Z powrotem do 8 bitów sRGB (kolor bez mnożenia przez alfę). Przezroczyste piksele dostają kolor
    /// sąsiadów, żeby przy filtrowaniu brzegi naklejek nie ciemniały.
    fn to_rgba8(&self) -> Vec<u8> {
        let mut col: Vec<Option<[f32; 3]>> = self.px.iter().map(|p| (p[3] > 0.004).then(|| [p[0] / p[3], p[1] / p[3], p[2] / p[3]])).collect();
        for _ in 0..12 {
            if col.iter().all(Option::is_some) {
                break;
            }
            let prev = col.clone();
            for y in 0..self.h {
                for x in 0..self.w {
                    if prev[y * self.w + x].is_some() {
                        continue;
                    }
                    let (mut s, mut n) = ([0.0; 3], 0.0);
                    for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                        if nx >= 0 && ny >= 0 && (nx as usize) < self.w && (ny as usize) < self.h {
                            if let Some(c) = prev[ny as usize * self.w + nx as usize] {
                                for k in 0..3 {
                                    s[k] += c[k];
                                }
                                n += 1.0;
                            }
                        }
                    }
                    if n > 0.0 {
                        col[y * self.w + x] = Some([s[0] / n, s[1] / n, s[2] / n]);
                    }
                }
            }
        }
        let mut out = Vec::with_capacity(self.w * self.h * 4);
        for (p, c) in self.px.iter().zip(col) {
            let c = c.unwrap_or([0.0; 3]);
            out.extend_from_slice(&[to_srgb(c[0]), to_srgb(c[1]), to_srgb(c[2]), (p[3].clamp(0.0, 1.0) * 255.0 + 0.5) as u8]);
        }
        out
    }
}

/// Wszystkie poziomy mipmap jednej warstwy, skompresowane (do najmniejszego boku 4 px).
fn mips_bc7(img: &image::RgbaImage, alpha: bool) -> (Vec<u8>, u32, [f32; 3]) {
    let settings = if alpha { intel_tex_2::bc7::alpha_slow_settings() } else { intel_tex_2::bc7::opaque_slow_settings() };
    let mut lin = Lin::from_rgba(img);
    let n = lin.px.len() as f32;
    let mean = [0, 1, 2].map(|k| lin.px.iter().map(|p| p[k]).sum::<f32>() / n);
    let mut out = Vec::new();
    let mut levels = 0;
    loop {
        let rgba = lin.to_rgba8();
        let surf = intel_tex_2::RgbaSurface { data: &rgba, width: lin.w as u32, height: lin.h as u32, stride: lin.w as u32 * 4 };
        out.extend(intel_tex_2::bc7::compress_blocks(&settings, &surf));
        levels += 1;
        if lin.w.min(lin.h) <= 4 {
            break;
        }
        lin = lin.half();
    }
    (out, levels, mean)
}

/// Zapisuje jedną teksturę (warstwy jednakowej wielkości) w formacie OLTX.
fn write_tex(f: &mut Vec<u8>, imgs: &[image::RgbaImage], alpha: bool) {
    let layers: Vec<_> = imgs.iter().map(|im| mips_bc7(im, alpha)).collect();
    for v in [imgs[0].width(), imgs[0].height(), imgs.len() as u32, layers[0].1] {
        f.extend_from_slice(&v.to_le_bytes());
    }
    for l in &layers {
        for c in l.2 {
            f.extend_from_slice(&c.to_le_bytes());
        }
    }
    for l in &layers {
        f.extend_from_slice(&l.0);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (dir, out_path) = (std::path::Path::new(&args[1]), &args[2]);
    let load = |name: &str| image::open(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}")).to_rgba8();
    let mut mats: Vec<_> = std::fs::read_dir(dir).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with("mat_") && n.ends_with(".png")).collect();
    mats.sort();
    let mut f = Vec::new();
    f.extend_from_slice(b"OLTX");
    f.extend_from_slice(&3u32.to_le_bytes());
    // faktury materiałów (tablica warstw), atlas naklejek (z przezroczystością), atlas lic paneli
    println!("faktury: {}", mats.join(", "));
    write_tex(&mut f, &mats.iter().map(|n| load(n)).collect::<Vec<_>>(), false);
    println!("naklejki");
    write_tex(&mut f, &[load("naklejki.png")], true);
    println!("panele");
    write_tex(&mut f, &[load("panele.png")], false);
    std::fs::File::create(out_path).unwrap().write_all(&f).unwrap();
    println!("zapisano {out_path}: {} kB", f.len() / 1024);
}
