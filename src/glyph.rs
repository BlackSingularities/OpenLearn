//! Kreskowe pismo wspólne dla ekranów kokpitu i napisów na modelu.

/// Kreskowe pismo wyświetlaczy Airbusa (ścięte narożniki): łamane na siatce 4 × 6, punkt = dwie cyfry (x, y w dół).
pub fn glyph(c: char) -> &'static str {
    match c {
        'A' => "0602204246 0444",
        'B' => "06003041423303 3344453606",
        'C' => "4130100105163645",
        'D' => "00062644422000",
        'E' => "40000646 0333",
        'F' => "400006 0333",
        'G' => "41301001051636454323",
        'H' => "0006 4046 0343",
        'I' => "2026",
        'J' => "4045361605",
        'K' => "0006 400346",
        'L' => "000646",
        'M' => "0600234046",
        'N' => "06004640",
        'O' => "103041453616050110",
        'P' => "06003041423303",
        'Q' => "103041453616050110 2446",
        'R' => "06003041423303 2346",
        'S' => "413010010213334445361605",
        'T' => "0040 2026",
        'U' => "000516364540",
        'V' => "002640",
        'W' => "0006234640",
        'X' => "0046 4006",
        'Y' => "002340 2326",
        'Z' => "00400646",
        '0' => "103041453616050110",
        '1' => "112026",
        '2' => "01103041420646",
        '3' => "01103041423313 334445361605",
        '4' => "36300444",
        '5' => "400002324345361605",
        '6' => "4130100105163645443313 1304",
        '7' => "004016",
        '8' => "103041423313020110 1304051636454433",
        '9' => "0516364541301001021333 3342",
        '-' | '–' | '−' => "0343",
        '+' => "0343 2125",
        '.' => "1626",
        ',' => "2517",
        ':' => "2122 2425",
        '/' => "0640",
        '°' => "2031221120",
        '%' => "0640 0010110100 3545463635",
        '(' => "30212536",
        ')' => "10212516",
        '=' => "0242 0444",
        '*' => "0145 4105 2026",
        '<' => "310335",
        '>' => "114315",
        '_' => "0646",
        '[' => "30101636",
        ']' => "10303616",
        'Δ' => "06204606",
        _ => "",
    }
}

/// Napis jako cienkie paski w siatce: wysokość liter `h`, `at(a, b)` – punkt `a` w górę i `b` w prawo (od czytającego)
/// od środka napisu.
pub fn ink(text: &str, h: f32, at: impl Fn(f32, f32) -> glam::Vec3) -> crate::geom::Piece {
    let (gw, adv, w) = (h * 0.60, h * 0.86, h * 0.075);
    let x0 = -0.5 * (text.chars().count() as f32 * adv - (adv - gw));
    let mut q = crate::geom::Piece { pos: Vec::new(), idx: Vec::new(), cols: None };
    for (i, c) in text.chars().enumerate() {
        let o = x0 + i as f32 * adv;
        for run in glyph(c).split_whitespace() {
            let pts: Vec<(f32, f32)> = run.as_bytes().chunks(2).map(|k| (h * (0.5 - (k[1] - b'0') as f32 / 6.0), o + (k[0] - b'0') as f32 / 4.0 * gw)).collect();
            for s in pts.windows(2) {
                let (da, db) = (s[1].0 - s[0].0, s[1].1 - s[0].1);
                let l = da.hypot(db).max(1e-6);
                let (ua, ub) = (da / l * w, db / l * w);
                let n = q.pos.len() as u32;
                for (p, e) in [(s[0], -1.0f32), (s[1], 1.0)] {
                    for v in [-1.0f32, 1.0] {
                        q.pos.push(at(p.0 + ua * e * 0.6 - ub * v, p.1 + ub * e * 0.6 + ua * v));
                    }
                }
                q.idx.extend([n, n + 1, n + 2, n + 2, n + 1, n + 3]);
            }
        }
    }
    q
}
