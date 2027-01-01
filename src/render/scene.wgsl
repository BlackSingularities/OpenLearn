// Scena: siatki modelu (węzły ruchome, cienie, połysk, podświetlenie części), płyta lotniska i niebo.

struct Globals {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    light_vp: mat4x4<f32>,
    eye: vec4<f32>,
    // kierunek DO słońca (xyz), natężenie (w)
    sun: vec4<f32>,
    sky_top: vec4<f32>,
    sky_hor: vec4<f32>,
    // czas, część pod kursorem, część wyróżniona w zakładce, noc 0–1
    p0: vec4<f32>,
    // siła cieni, widać ziemię (0/1), wysokość ziemi, mgła (m)
    p1: vec4<f32>,
    // przekrój lewego silnika: oś silnika (xyz), włączony (w > 0.5)
    cut: vec4<f32>,
    // rentgen (x), część z ciągłą poświatą (y)
    misc: vec4<f32>,
    // lampa od strony kamery (x), kamera w środku (y), przekrój połową (z)
    p2: vec4<f32>,
    // załadunek: kontenery do x (ładownia przednia) i od x (tylna)
    p3: vec4<f32>,
    // lotnisko: położenie samolotu (u, v), kurs, włączone (w > 0.5)
    apt: vec4<f32>,
    // średni kolor warstw faktur (liniowo)
    tex_mean: array<vec4<f32>, 8>,
    // prostokąty naklejek w atlasie (u0, v0, u1, v1)
    stick: array<vec4<f32>, 32>,
    // prostokąty lic paneli w atlasie paneli
    prect: array<vec4<f32>, 16>,
    // warstwy faktur: powtórzenia na metr (x), siła (y)
    tex_par: array<vec4<f32>, 8>,
    // źródła światła: położenie i zasięg, kierunek i cos stożka (< −1 – punktowe), kolor i natężenie
    lights: array<vec4<f32>, 144>,
    nlight: vec4<f32>,
    // rzut z reflektorów rzucających cień i warstwa mapy cieni każdego źródła + 1 (0 – bez cienia)
    spot_vp: array<mat4x4<f32>, 8>,
    lshadow: array<vec4<f32>, 12>,
};

@group(0) @binding(11) var spot_maps: texture_depth_2d_array;
// rzut reflektora, którego mapę cieni właśnie rysujemy
@group(1) @binding(0) var<uniform> spot_cur: mat4x4<f32>;

@vertex
fn vs_spot(v: VIn) -> @builtin(position) vec4<f32> {
    let m = nb.m[node_of(v.part)];
    let bent = flex(v.part, (m * vec4<f32>(v.pos, 1.0)).xyz, vec3<f32>(0.0, 1.0, 0.0));
    return spot_cur * vec4<f32>(bent.p, 1.0);
}

/// Cień od reflektora (PCF 3×3) – 1 oświetlone, 0 zasłonięte.
fn spot_shadow(layer: u32, p: vec3<f32>, n: vec3<f32>, dist: f32) -> f32 {
    let c = g.spot_vp[layer] * vec4<f32>(p + n * (0.02 + 0.004 * dist), 1.0);
    if (c.w <= 0.0) {
        return 1.0;
    }
    let lp = c.xyz / c.w;
    let uv = vec2<f32>(lp.x * 0.5 + 0.5, 0.5 - lp.y * 0.5);
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || lp.z > 1.0) {
        return 1.0;
    }
    let texel = 1.0 / vec2<f32>(textureDimensions(spot_maps));
    var s = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            s += textureSampleCompareLevel(spot_maps, shadow_cmp, uv + vec2<f32>(f32(x), f32(y)) * texel, i32(layer), lp.z - 0.000005);
        }
    }
    return s / 9.0;
}

/// Światło reflektorów i lamp samolotu w punkcie `p` o normalnej `n`: rozproszone (rgb) i odbite (połysk).
struct Lit {
    diff: vec3<f32>,
    spec: vec3<f32>,
};

// `soft` – płyta: światło padające prawie poziomo słabnie łagodniej (pierwiastek z cos), żeby plama
// reflektora sięgała tak daleko jak na zdjęciach nocnych
fn lamps_at(p: vec3<f32>, n: vec3<f32>, v: vec3<f32>, rough: f32, f0: vec3<f32>, soft: bool) -> Lit {
    var o: Lit;
    o.diff = vec3<f32>(0.0);
    o.spec = vec3<f32>(0.0);
    let cnt = u32(g.nlight.x);
    for (var i = 0u; i < cnt; i = i + 1u) {
        let a = g.lights[3u * i];
        let b = g.lights[3u * i + 1u];
        let c = g.lights[3u * i + 2u];
        let d = a.xyz - p;
        let dist2 = dot(d, d);
        if (dist2 > a.w * a.w) {
            continue;
        }
        let l = d * inverseSqrt(max(dist2, 1e-6));
        var ndl = dot(n, l);
        if (ndl <= 0.0) {
            continue;
        }
        if (soft) {
            ndl = sqrt(ndl);
        }
        // zanik z odległością łagodniejszy niż 1/d² (oko i aparat nocą dopasowują się do jasności)
        // (przy silnych reflektorach tuż przed lampą jeszcze łagodniej – plama nie przepala się do bieli)
        let near = 0.04 * a.w;
        var k = c.w * pow(dist2 + max(0.25, near * near), -0.75);
        // zanik do zera na granicy zasięgu
        let q = dist2 / (a.w * a.w);
        k *= (1.0 - q * q) * (1.0 - q * q);
        if (b.w > -1.5) {
            // stożek reflektora: najjaśniej w osi, ku krawędzi łagodnie do zera
            let off = acos(clamp(dot(-l, b.xyz), -1.0, 1.0)) / acos(clamp(b.w, -1.0, 1.0));
            k *= smoothstep(0.0, 1.0, 1.0 - off);
        }
        if (k <= 1e-5) {
            continue;
        }
        let sl = u32(g.lshadow[i / 4u][i % 4u]);
        if (sl > 0u) {
            k *= spot_shadow(sl - 1u, p, n, sqrt(dist2));
        }
        let col = c.rgb * k;
        o.diff += col * ndl;
        o.spec += ggx(n, v, l, rough, f0) * col;
    }
    return o;
}

// węzły jednego modelu i jego ustawienia: odbicie lustrzane (x), przesunięcie numerów części (y), przekrój (z)
struct NodeBlock {
    m: array<mat4x4<f32>, 512>,
    extra: vec4<f32>,
    // rozmycie ruchu wirników: numer próbki (x) z ilu (y); ugięcie końca skrzydła w metrach (z)
    blur: vec4<f32>,
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var<uniform> nb: NodeBlock;

// numer węzła wierzchołka: bity 16–23 i dziewiąty bit w bicie 28
fn node_of(part: u32) -> u32 {
    return ((part >> 16u) & 255u) | (((part >> 28u) & 1u) << 8u);
}
@group(0) @binding(2) var shadow_map: texture_depth_2d;
@group(0) @binding(3) var shadow_cmp: sampler_comparison;
// tekstury kokpitu: faktury materiałów (warstwy) i atlas naklejek
@group(0) @binding(4) var mats: texture_2d_array<f32>;
@group(0) @binding(5) var stickers: texture_2d<f32>;
@group(0) @binding(6) var tex_samp: sampler;
@group(0) @binding(7) var panels: texture_2d<f32>;
// mapy normalnych (tylko X i Y, Z odtwarzane): faktur i lic paneli
@group(0) @binding(8) var nmats: texture_2d_array<f32>;
@group(0) @binding(9) var npanels: texture_2d<f32>;
// atlas wyłożenia kabiny pasażerskiej
@group(0) @binding(10) var cabin_tex: texture_2d<f32>;

@group(0) @binding(12) var environment: texture_cube<f32>;
@group(0) @binding(13) var env_sampler: sampler;

struct VIn {
    @location(0) pos: vec3<f32>,
    @location(1) nrm: vec3<f32>,
    @location(2) col: vec4<f32>,
    @location(3) part: u32,
};

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) nrm: vec3<f32>,
    @location(2) col: vec4<f32>,
    @location(3) @interpolate(flat) part: u32,
    // położenie i normalna w układzie modelu (faktury przyklejone do bryły, także ruchomej)
    @location(4) obj: vec3<f32>,
    @location(5) onrm: vec3<f32>,
};

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
}

// stałe skrzydła: burta, koniec skrzydła, wysokość i wznios płaszczyzny skrzydła – jeszcze z A350, do
// przestawienia, gdy powstanie skrzydło A320 (do tego czasu ugięcie jest zerowe)
const W_SIDE: f32 = 2.98;
const W_TIP: f32 = 29.5;
const W_Y0: f32 = -1.55;
const W_DIH_TAN: f32 = 0.0922;

struct Bent {
    p: vec3<f32>,
    n: vec3<f32>,
};

/// Ugięcie skrzydła: w układzie samolotu (odwrotność macierzy świata z węzła 255)
/// przekrój w odległości z od osi unosi się po paraboli i obraca o nachylenie linii ugięcia.
fn flex(part: u32, pw: vec3<f32>, nw: vec3<f32>) -> Bent {
    let d = nb.blur.z;
    let id = part & 255u;
    var b: Bent;
    b.p = pw;
    b.n = nw;
    // skrzydło (2) i światła na nim (9)
    if (d == 0.0 || (id != 2u && id != 9u)) {
        return b;
    }
    let wm = nb.m[255];
    let r = mat3x3<f32>(wm[0].xyz, wm[1].xyz, wm[2].xyz);
    let t = wm[3].xyz;
    let rt = transpose(r);
    let p = rt * (pw - t);
    let az = abs(p.z);
    if (az <= W_SIDE || p.x > 20.0) {
        return b;
    }
    let n = rt * nw;
    let sg = select(-1.0, 1.0, p.z >= 0.0);
    let zc = min(az, W_TIP);
    let l = W_TIP - W_SIDE;
    let s = (zc - W_SIDE) / l;
    let a = -sg * atan(2.0 * d * s / l);
    let yref = W_Y0 + W_DIH_TAN * (zc - W_SIDE);
    let q = vec3<f32>(p.x, p.y - yref, p.z - sg * zc);
    let c = cos(a);
    let sn = sin(a);
    let qr = vec3<f32>(q.x, q.y * c - q.z * sn, q.y * sn + q.z * c);
    let nr = vec3<f32>(n.x, n.y * c - n.z * sn, n.y * sn + n.z * c);
    b.p = r * (qr + vec3<f32>(0.0, yref + d * s * s, sg * zc)) + t;
    b.n = r * nr;
    return b;
}

@vertex
fn vs_mesh(v: VIn) -> VOut {
    let m = nb.m[node_of(v.part)];
    let bent = flex(v.part, (m * vec4<f32>(v.pos, 1.0)).xyz, (m * vec4<f32>(v.nrm, 0.0)).xyz);
    let w = vec4<f32>(bent.p, 1.0);
    var o: VOut;
    o.clip = g.view_proj * w;
    o.world = w.xyz;
    o.nrm = bent.n;
    o.col = v.col;
    o.part = v.part;
    o.obj = v.pos;
    o.onrm = v.nrm;
    return o;
}

/// Faktura rzutem z trzech osi (bez współrzędnych tekstury w wierzchołkach): trzy próbki ważone normalną.
fn triplanar(layer: i32, p: vec3<f32>, n: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>) -> vec3<f32> {
    var w = pow(abs(n), vec3<f32>(4.0));
    w = w / max(w.x + w.y + w.z, 1e-4);
    var c = vec3<f32>(0.0);
    if (w.x > 0.02) {
        c += w.x * textureSampleGrad(mats, tex_samp, p.zy, layer, dx.zy, dy.zy).rgb;
    }
    if (w.y > 0.02) {
        c += w.y * textureSampleGrad(mats, tex_samp, p.xz, layer, dx.xz, dy.xz).rgb;
    }
    if (w.z > 0.02) {
        c += w.z * textureSampleGrad(mats, tex_samp, p.xy, layer, dx.xy, dy.xy).rgb;
    }
    return c / max(w.x * step(0.02, w.x) + w.y * step(0.02, w.y) + w.z * step(0.02, w.z), 1e-4);
}

/// Wektor z mapy normalnych w osiach współrzędnych tekstury (u w prawo, v w dół obrazka), Z na zewnątrz.
fn unpack_nrm(t: vec2<f32>, strength: f32) -> vec3<f32> {
    let xy = (t * 2.0 - 1.0) * vec2<f32>(1.0, -1.0) * strength;
    return vec3<f32>(xy, sqrt(max(1.0 - dot(xy, xy), 0.0)));
}

/// Odbicie lustrzane kafelków (MirrorRepeat) odwraca kierunek spadku w nieparzystych kafelkach.
fn mirror_sign(uv: vec2<f32>) -> vec2<f32> {
    return select(vec2<f32>(1.0), vec2<f32>(-1.0), fract(uv * 0.5) >= vec2<f32>(0.5));
}

/// Normalna z mapy wypukłości rzutem z trzech osi (mieszanie „whiteout”), w układzie modelu.
fn triplanar_nrm(layer: i32, p: vec3<f32>, n: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, k: f32) -> vec3<f32> {
    var w = pow(abs(n), vec3<f32>(4.0));
    w = w / max(w.x + w.y + w.z, 1e-4);
    let tx = unpack_nrm(textureSampleGrad(nmats, tex_samp, p.zy, layer, dx.zy, dy.zy).rg, k) * vec3<f32>(mirror_sign(p.zy), 1.0);
    let ty = unpack_nrm(textureSampleGrad(nmats, tex_samp, p.xz, layer, dx.xz, dy.xz).rg, k) * vec3<f32>(mirror_sign(p.xz), 1.0);
    let tz = unpack_nrm(textureSampleGrad(nmats, tex_samp, p.xy, layer, dx.xy, dy.xy).rg, k) * vec3<f32>(mirror_sign(p.xy), 1.0);
    let nx = vec3<f32>(tx.xy + n.zy, abs(tx.z) * n.x).zyx;
    let ny = vec3<f32>(ty.xy + n.xz, abs(ty.z) * n.y).xzy;
    let nz = vec3<f32>(tz.xy + n.xy, abs(tz.z) * n.z);
    return normalize(nx * w.x + ny * w.y + nz * w.z);
}

@vertex
fn vs_shadow(v: VIn) -> @builtin(position) vec4<f32> {
    // bez przekroju w cieniu – i tak niewiele zmienia, a przekrój działa z każdej strony
    let m = nb.m[node_of(v.part)];
    let bent = flex(v.part, (m * vec4<f32>(v.pos, 1.0)).xyz, vec3<f32>(0.0, 1.0, 0.0));
    return g.light_vp * vec4<f32>(bent.p, 1.0);
}

/// Cień rzucany (PCF 5×5) – 1 w pełnym słońcu, 0 w cieniu.
fn shadow(world: vec3<f32>, n: vec3<f32>) -> f32 {
    let lp = g.light_vp * vec4<f32>(world + n * 0.04, 1.0);
    let uv = vec2<f32>(lp.x * 0.5 + 0.5, 0.5 - lp.y * 0.5);
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || lp.z > 1.0) {
        return 1.0;
    }
    // PCSS: odległość od przeszkody w ortograficznej mapie słońca
    // (zakres głębi 1–260 m, szerokość 92 m, jak w render_to).
    let size = vec2<f32>(textureDimensions(shadow_map));
    let texel = 1.0 / size;
    let receiver = lp.z - 0.00028;
    var blockers = 0.0;
    var separation = 0.0;

    for (var i = 0; i < 8; i++) {
        let angle = f32(i) * 2.399963;
        let dir = vec2<f32>(cos(angle), sin(angle));
        let q = clamp(uv * size + dir * (0.7 * f32(i)), vec2<f32>(0.0), size - 1.0);
        let dz = receiver - textureLoad(shadow_map, vec2<i32>(q), 0);
        if (dz > 0.0) {
            blockers += 1.0;
            separation += dz;
        }
    }
    let distance_m = separation * 259.0 / max(blockers, 1.0);
    let radius = clamp(1.05 + distance_m * 0.015 * size.x / 92.0, 1.05, 8.0);
    var visibility = 0.0;
    for (var i = 0; i < 24; i++) {
        let angle = f32(i) * 2.399963;
        let dir = vec2<f32>(cos(angle), sin(angle));
        let offset = dir * (radius * sqrt((f32(i) + 0.5) / 24.0));
        visibility += textureSampleCompareLevel(shadow_map, shadow_cmp, uv + offset * texel, receiver);
    }
    return visibility / 24.0;
}

/// Hash całkowitoliczbowy (stabilny także daleko od początku układu).
fn ihash(i: vec2<f32>) -> f32 {
    let q = bitcast<vec2<u32>>(vec2<i32>(i));
    var n = (q.x * 1597334673u) ^ (q.y * 3812015801u);
    n = (n ^ (n >> 16u)) * 2246822519u;
    n = n ^ (n >> 13u);
    return f32(n) / 4294967295.0;
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = ihash(i);
    let b = ihash(i + vec2<f32>(1.0, 0.0));
    let c = ihash(i + vec2<f32>(0.0, 1.0));
    let d = ihash(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

/// Otoczenie „studyjne” do odbić metali: jasny sufit, ciemna podłoga, dwa softboxy.
fn studio_env(r: vec3<f32>) -> vec3<f32> {
    var c = mix(vec3<f32>(0.035, 0.038, 0.045), vec3<f32>(0.62, 0.64, 0.68), smoothstep(-0.35, 0.85, r.y));
    c += vec3<f32>(1.6, 1.55, 1.45) * pow(max(dot(r, normalize(vec3<f32>(-0.35, 0.75, 0.55))), 0.0), 24.0);
    c += vec3<f32>(0.55, 0.62, 0.75) * pow(max(dot(r, normalize(vec3<f32>(0.6, 0.3, -0.7))), 0.0), 10.0);
    return c;
}

fn sky(dir: vec3<f32>) -> vec3<f32> {
    if (g.misc.z > 0.5) {
        // tło studia: ciemny gradient z delikatną poświatą u góry
        let t = clamp(dir.y * 0.5 + 0.5, 0.0, 1.0);
        return mix(vec3<f32>(0.035, 0.038, 0.045), vec3<f32>(0.16, 0.17, 0.195), t * t);
    }
    let h = clamp(dir.y, -0.2, 1.0);
    var c = mix(g.sky_hor.rgb, g.sky_top.rgb, pow(max(h, 0.0), 0.55));
    if (h < 0.0) {
        c = mix(g.sky_hor.rgb, g.sky_hor.rgb * 0.55, clamp(-h * 5.0, 0.0, 1.0));
        if (g.p1.y < 0.5 && dir.y < -0.002) {
            // w locie: warstwa chmur kilka kilometrów pod samolotem, przesuwająca się z wiatrem
            let p = dir.xz / -dir.y * 1.6 + vec2<f32>(g.p0.x * 0.04, 0.0);
            var n = 0.0;
            var amp = 0.5;
            var q = p;
            for (var i = 0; i < 5; i++) {
                n += vnoise(q) * amp;
                q = q * 2.03 + vec2<f32>(17.0, 9.0);
                amp *= 0.5;
            }
            let cover = smoothstep(0.38, 0.62, n);
            let land = vec3<f32>(0.20, 0.27, 0.30);
            let cloud = vec3<f32>(0.92, 0.94, 0.97) * (0.75 + 0.25 * n) * (1.0 - g.p0.w * 0.9);
            let below = mix(land * (1.0 - g.p0.w * 0.9), cloud, cover);
            c = mix(below, g.sky_hor.rgb, exp(dir.y * 18.0));
        }
    }
    if (dir.y >= 0.0) {
        let hdr = textureSampleLevel(environment, env_sampler, dir, 0.0).rgb;
        c = mix(hdr, c, g.p0.w);
    }
    let sd = max(dot(dir, normalize(g.sun.xyz)), 0.0);
    c += vec3<f32>(1.0, 0.92, 0.78) * (pow(sd, 900.0) * 6.0 + pow(sd, 12.0) * 0.12) * g.sun.w * (1.0 - g.p0.w);
    return c;
}

/// Tone mapping (ACES, przybliżenie Narkowicza).
fn tonemap(c: vec3<f32>) -> vec3<f32> {
    let a = c * 0.9;
    return clamp((a * (2.51 * a + 0.03)) / (a * (2.43 * a + 0.59) + 0.14), vec3<f32>(0.0), vec3<f32>(1.0));
}

/// Odbicie światła słońca (mikrościanki GGX, Smith, Fresnel Schlicka) – razem z cosinusem padania.
fn ggx(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, rough: f32, f0: vec3<f32>) -> vec3<f32> {
    let h = normalize(l + v);
    let nl = max(dot(n, l), 0.0);
    let nv = max(dot(n, v), 0.001);
    let nh = max(dot(n, h), 0.0);
    let vh = max(dot(v, h), 0.0);
    let a = rough * rough;
    let a2 = a * a;
    let dd = nh * nh * (a2 - 1.0) + 1.0;
    let d = a2 / (3.14159265 * dd * dd);
    let k = (rough + 1.0) * (rough + 1.0) / 8.0;
    let gg = nv / (nv * (1.0 - k) + k) * nl / (nl * (1.0 - k) + k);
    let f = f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - vh, 5.0);
    return min(d * gg / (4.0 * nv * nl + 0.0001), 60.0) * f * nl;
}

// GGX anizotropowy, oś szlifu w przestrzeni poruszającego się elementu.
fn brushed_ggx(n: vec3<f32>, t: vec3<f32>, v: vec3<f32>, l: vec3<f32>, rough: f32, f0: vec3<f32>) -> vec3<f32> {
    let b = cross(n, t);
    let h = normalize(l + v);
    let axes = max(vec2<f32>(0.019), rough * rough * vec2<f32>(2.6, 0.52));
    let hv = vec3<f32>(dot(h, t) / axes.x, dot(h, b) / axes.y, dot(h, n));
    let d = 1.0 / (3.14159265 * axes.x * axes.y * pow(dot(hv, hv), 2.0));
    let nv = max(dot(n, v), 0.001);
    let nl = max(dot(n, l), 0.0);
    let gv = length(vec3<f32>(axes * vec2<f32>(dot(t, v), dot(b, v)), nv));
    let gl = length(vec3<f32>(axes * vec2<f32>(dot(t, l), dot(b, l)), nl));
    let f = f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - clamp(dot(h, v), 0.0, 1.0), 5.0);
    return f * min(60.0, 0.5 * d * nl / max(nl * gv + nv * gl, 0.0001));
}

fn ibl(r: vec3<f32>, rough: f32) -> vec3<f32> {
    if (g.misc.z > 0.5) {
        return mix(studio_env(r), vec3<f32>(0.28), rough * rough);
    }
    var hdr = textureSampleLevel(environment, env_sampler, r, rough * 6.0).rgb;
    if (g.p1.y < 0.5) {
        // W locie dolną półkulę wypełnia warstwa chmur zamiast płyty lotniska.
        hdr = mix(hdr, vec3<f32>(0.62, 0.71, 0.84), smoothstep(0.0, 0.25, -r.y));
    }
    let night = mix(g.sky_hor.rgb, g.sky_top.rgb, max(0.0, r.y));
    return mix(hdr, night, g.p0.w);
}

fn shade(world: vec3<f32>, n0: vec3<f32>, base0: vec3<f32>, gloss: f32, flags: u32, facing: bool, part: u32, obj: vec3<f32>) -> vec3<f32> {
    // Bity 29–31 odpowiadają geom::Finish.
    let finish = part >> 29u;
    let coated = finish == 1u;
    let rubber = finish == 2u;
    let composite = finish == 3u;
    let brushed = finish == 4u;
    var n = normalize(n0);
    let v = normalize(g.eye.xyz - world);
    if (!facing) {
        n = -n;
    }
    let l = normalize(g.sun.xyz);
    let metal = (flags & 1u) != 0u;
    let studio = g.misc.z > 0.5;
    // chropowatość z połysku; metal ma drobną fakturę (szlif, przebarwienia), żeby nie wyglądał jak plastik
    var rough = clamp(1.0 - gloss, 0.06, 1.0);
    var base = base0;
    // Perforacja w układzie gondoli. Przy oddaleniu zanika do średniego
    // pokrycia, żeby siatka otworów nie migotała podczas ruchu kamery.
    if (finish == 7u) {
        let azimuth = atan2(obj.z, obj.y) / 6.2831853;
        let uv = vec2<f32>(obj.x * 140.0, azimuth * 1280.0);
        let cell = fract(uv + vec2<f32>(0.5 * floor(uv.y), 0.0)) - 0.5;
        let holes = 1.0 - smoothstep(0.16, 0.30, length(cell));
        let near = 1.0 - smoothstep(1.2, 4.0, length(g.eye.xyz - world));
        let seam = abs(fract(azimuth * 16.0 + 0.5) - 0.5);
        base *= (1.0 - 0.65 * mix(0.16, holes, near)) * (0.36 + 0.64 * smoothstep(0.002, 0.009, seam));
    }
    if (metal) {
        let q = obj * 23.0;
        let nz = vnoise(q.xy + q.zz * 0.7) * 0.6 + vnoise(q.zy * 3.1) * 0.4;
        rough = clamp(rough + (nz - 0.5) * 0.16, 0.06, 1.0);
        base *= 0.93 + 0.14 * nz;
    }
    if (rubber) { rough = max(0.78, rough); }
    if (composite) { rough = clamp(rough, 0.32, 0.74); }
    if (brushed) { rough = clamp(rough, 0.23, 0.46); }
    var tangent = vec3<f32>(0.0);
    if (brushed) {
        let transform = nb.m[node_of(part)];
        var axis = transform[0].xyz;
        if (abs(dot(normalize(axis), n)) > 0.98) { axis = transform[1].xyz; }
        tangent = normalize(cross(n, axis));
    }
    let sh = mix(1.0, shadow(world, n), g.p1.x);
    let ndl = max(dot(n, l), 0.0);
    let ndv = clamp(dot(n, v), 0.0, 1.0);
    // otoczenie: niebo z góry, odbita ziemia z dołu
    var hemi = mix(vec3<f32>(0.32, 0.30, 0.28), g.sky_top.rgb * 0.9 + vec3<f32>(0.1), n.y * 0.5 + 0.5);
    if (studio) {
        hemi = mix(vec3<f32>(0.22, 0.22, 0.24), vec3<f32>(0.85, 0.86, 0.9), n.y * 0.5 + 0.5);
    }
    let night = g.p0.w;
    if (!studio && g.p1.y > 0.5) {
        let irradiance = textureSampleLevel(environment, env_sampler, n, 7.0).rgb;
        hemi = mix(hemi, irradiance, 0.68 * (1.0 - night));
    }
    // spód skrzydła i komorę APU rozjaśnia słońce odbite od płyty lotniska
    if (!studio && ((part & 255u) == 2u || (part & 255u) == 6u)) {
        hemi += vec3<f32>(0.44, 0.43, 0.40) * max(-n.y, 0.0) * (1.0 - night);
    }
    let amb = hemi * mix(0.52, 0.2, night) + vec3<f32>(0.03, 0.04, 0.07) * night;
    let dielectric = select(select(0.04, 0.026, rubber), 0.055, composite);
    let f0 = select(vec3<f32>(dielectric), base, metal);
    // Fresnel z uwzględnieniem chropowatości (matowe powierzchnie nie lśnią na brzegach)
    let fr = f0 + (max(vec3<f32>(1.0 - rough), f0) - f0) * pow(1.0 - ndv, 5.0);
    let diff_col = select(base * (vec3<f32>(1.0) - fr), vec3<f32>(0.0), metal);
    let sun_col = vec3<f32>(1.0, 0.96, 0.9) * g.sun.w * (1.0 - night * 0.92);
    var spec = ggx(n, v, l, rough, f0);
    let r = reflect(-v, n);
    var reflected = ibl(r, rough);
    if (brushed) {
        spec = brushed_ggx(n, tangent, v, l, rough, f0);
        let spread = tangent * (rough * rough * 2.2);
        reflected = reflected * 0.4 + 0.3 * (ibl(normalize(r + spread), rough * 0.72) + ibl(normalize(r - spread), rough * 0.72));
    }
    let occ = mix(0.52, 1.0, sh);
    let lit = lamps_at(world, n, v, rough, f0, false);
    var c = diff_col * (amb + sun_col * ndl * sh + lit.diff);
    c += spec * sun_col * sh + lit.spec + fr * reflected * occ;
    if (coated) {
        // Lakier bezbarwny: oddzielna warstwa dielektryka, energia przechodząca do pigmentu.
        let strength = 0.78;
        let coat_rough = mix(0.22, 0.095, gloss);
        let fresnel = 0.04 + 0.96 * pow(1.0 - clamp(ndv, 0.0, 1.0), 5.0);
        let transmission = 1.0 - strength * fresnel;
        let coat = ggx(n, v, l, coat_rough, vec3<f32>(0.04)) * sun_col * sh;
        c = c * transmission * transmission + strength * (coat + fresnel * ibl(r, coat_rough) * occ);
    }
    // światło konturowe od tyłu i lampa od strony kamery w studiu (wnętrze przekroju nie ginie w cieniu)
    if (g.p2.x > 0.5) {
        c += max(diff_col, base * 0.25) * select(0.3, 0.5, studio) * pow(ndv, 1.5);
    }
    if (studio) {
        let rim = pow(1.0 - ndv, 3.0) * max(dot(n, normalize(vec3<f32>(0.5, 0.4, -0.75))), 0.0);
        c += vec3<f32>(0.45, 0.52, 0.65) * rim;
    }
    return c;
}

struct MOut {
    @location(0) c: vec4<f32>,
    @builtin(sample_mask) mask: u32,
};

@fragment
fn fs_mesh(f: VOut, @builtin(front_facing) facing0: bool) -> MOut {
    // rozmycie ruchu: wirnik rysowany kilka razy w ułamkach klatki, każda próbka na innych podpróbkach MSAA
    // (rozrzuconych szumem) – po uśrednieniu pikseli zlewa się w smugę szybko kręcących się łopatek
    var mask = 0xffffffffu;
    if (nb.blur.y > 1.5) {
        mask = 0u;
        let q = floor(f.clip.xy) * 2.0;
        for (var s = 0u; s < 4u; s++) {
            let p = q + vec2<f32>(f32(s & 1u), f32(s >> 1u));
            let h = fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
            if (u32(h * nb.blur.y) == u32(nb.blur.x)) {
                mask |= 1u << s;
            }
        }
        if (mask == 0u) {
            discard;
        }
    }
    return MOut(shade_mesh(f, facing0), mask);
}

fn shade_mesh(f: VOut, facing0: bool) -> vec4<f32> {
    // pochodne do faktur liczone na początku (przed odrzucaniem pikseli)
    let tp = f.obj;
    let tdx = dpdx(tp);
    let tdy = dpdy(tp);
    let duv = vec4<f32>(dpdx(f.col.rg), dpdy(f.col.rg));
    let dwx = dpdx(f.world);
    let dwy = dpdy(f.world);
    // wyłożenie kabiny: współrzędne atlasu z 16-bitowych par kanałów koloru (starszy i młodszy bajt)
    let cuv = vec2<f32>(f.col.r * 65280.0 + f.col.g * 255.0, f.col.b * 65280.0 + f.col.a * 255.0) / 65535.0;
    let dcx = dpdx(cuv);
    let dcy = dpdy(cuv);
    // odbicie lustrzane odwraca kolejność wierzchołków – strona przednia też się odwraca
    let facing = select(facing0, !facing0, nb.extra.x > 0.5);
    let flags = (f.part >> 8u) & 255u;
    let part = select(0u, (f.part & 255u) + u32(nb.extra.y), (f.part & 255u) != 0u);
    let cut_on = g.cut.w > 0.0 && nb.extra.z > 0.5;
    // widoczne tylko z zewnątrz (maska szyb): z kokpitu przez nią widać
    if ((flags & 32u) != 0u && g.p2.y > 0.5) {
        discard;
    }
    // przekrój samolotu płaszczyzną symetrii (nie dotyczy siatek oznaczonych jako całe)
    if (g.p2.z != 0.0 && nb.blur.w < 0.5 && f.world.z * g.p2.z < -0.01) {
        discard;
    }
    // sam szkielet: bez wyposażenia kabiny (11), ładowni (12) i kontenerów – tylko siatka samolotu
    if (g.p2.x > 1.5 && nb.extra.y < 0.5 && ((f.part & 255u) == 11u || (f.part & 255u) == 12u || (flags & 64u) != 0u)) {
        discard;
    }
    // plaster skrzydła: widać tylko wąski wycinek między z0 a z1
    if (g.p3.w > g.p3.z && (f.world.z < g.p3.z || f.world.z > g.p3.w)) {
        discard;
    }
    // kontenery w ładowniach: widoczne tylko te już załadowane
    if ((flags & 64u) != 0u && ((f.world.x < -5.0 && f.world.x > g.p3.x) || (f.world.x > -5.0 && f.world.x < g.p3.y))) {
        discard;
    }
    // przekrój: wycinek poszycia lewego silnika od 11:30 do 4:30 (patrząc od przodu, strona zewnętrzna) znika
    // Dolna rama pod osprzętem zostaje przy zdjętej dolnej pokrywie.
    let accessory_frame = (f.part & 255u) == 40u && g.misc.w > 0.0;
    if (cut_on && ((flags & 8u) != 0u || accessory_frame)) {
        let d = f.world - g.cut.xyz;
        // kąt od góry ku stronie kamery: 11:30 = −15°, 4:30 = 135°
        let ang = atan2(d.z, d.y);
        // wycinek (góra, strona kamery) albo – przy osprzęcie – cała dolna połowa
        let lower_half = g.misc.w < 0.0 && d.y < 0.0;
        if ((lower_half || (g.misc.w > 0.0 && ang > -0.2618 && ang < 2.3562)) && abs(d.x) < g.cut.w) {
            discard;
        }
    }
    // rentgen: poszycie rysowane rzadkim rastrem (przezroczystość bez sortowania)
    // 1 – obudowy silnika (osobna siatka), 2 – poszycie samolotu za x = p2.w (otwarte usterzenie)
    let engine_mesh = nb.extra.y > 0.5;
    let xr = (g.misc.x > 0.5 && g.misc.x < 1.5 && engine_mesh) || (g.misc.x > 1.5 && !engine_mesh && f.world.x > g.p2.w);
    if (xr && (flags & 8u) != 0u) {
        let q = vec2<u32>(f.clip.xy);
        if (((q.x + q.y * 2u) % 4u) != 0u) {
            discard;
        }
    }
    // półprzezroczyste (paliwo w zbiorniku): co druga plamka rastra
    if ((flags & 128u) != 0u) {
        let q = vec2<u32>(f.clip.xy);
        if (((q.x + q.y) % 2u) != 0u) {
            discard;
        }
    }
    var base = srgb_to_linear(f.col.rgb);
    var gloss = f.col.a;
    var nrm = f.nrm;
    let tex = (f.part >> 24u) & 15u;
    if (tex == 13u) {
        base = textureSampleGrad(cabin_tex, tex_samp, cuv, dcx, dcy).rgb;
        gloss = 0.25;
    } else if (tex >= 14u) {
        // naklejka (15) albo lico panelu (14): położenie z koloru wierzchołka, numer w kanale niebieskim
        let id = u32(f.col.b * 255.0 + 0.5);
        let r = select(g.prect[min(id, 15u)], g.stick[min(id, 31u)], tex == 15u);
        let k = r.zw - r.xy;
        let uv = r.xy + vec2<f32>(f.col.r, 1.0 - f.col.g) * k;
        let ga = duv.xy * vec2<f32>(k.x, -k.y);
        let gb = duv.zw * vec2<f32>(k.x, -k.y);
        if (tex == 15u) {
            let s = textureSampleGrad(stickers, tex_samp, uv, ga, gb);
            if (s.a < 0.5) {
                discard;
            }
            base = s.rgb;
        } else {
            base = textureSampleGrad(panels, tex_samp, uv, ga, gb).rgb;
            // wypukłości lica: osie tekstury na powierzchni z pochodnych położenia i współrzędnych (bez stycznych w siatce)
            let t = unpack_nrm(textureSampleGrad(npanels, tex_samp, uv, ga, gb).rg, 1.0);
            let n0 = normalize(f.nrm);
            let p2 = cross(dwy, n0);
            let p1 = cross(n0, dwx);
            let tu = p2 * ga.x + p1 * gb.x;
            let tv = p2 * ga.y + p1 * gb.y;
            let s = inverseSqrt(max(max(dot(tu, tu), dot(tv, tv)), 1e-20));
            nrm = normalize(tu * s * t.x + tv * s * t.y + n0 * t.z);
        }
    } else if (tex > 0u) {
        let i = min(tex - 1u, 7u);
        // faktura zmienia jasność wokół koloru materiału (szczegóły wzmocnione, żeby było je widać z fotela)
        let sc = g.tex_par[i].x;
        let d = triplanar(i32(i), tp * sc, normalize(f.onrm), tdx * sc, tdy * sc) / max(g.tex_mean[i].rgb, vec3<f32>(1e-3));
        base = base * clamp(1.0 + (d - 1.0) * g.tex_par[i].y, vec3<f32>(0.25), vec3<f32>(2.0));
        let nl = i32(g.tex_par[i].z + 0.5) - 1;
        if (nl >= 0) {
            let on = triplanar_nrm(nl, tp * sc, normalize(f.onrm), tdx * sc, tdy * sc, g.tex_par[i].w);
            let m = nb.m[node_of(f.part)];
            nrm = (m * vec4<f32>(on, 0.0)).xyz;
        }
    }
    if ((flags & 2u) != 0u) {
        // światło: jasny rdzeń (w nocy prześwietlony do bieli)
        return vec4<f32>(tonemap(base * (2.5 + 4.0 * g.p0.w)), 1.0);
    }
    // zaślepka przekroju: przez wycięcie widać wnętrze bryły (gondoli) – jednolity, jasny przekrój
    if (cut_on && (flags & 16u) != 0u && facing) {
        // przekrój w odcieniu materiału z lekko czerwonym nalotem, płasko oświetlony
        let cap = mix(srgb_to_linear(f.col.rgb), vec3<f32>(0.62, 0.22, 0.2), 0.35) * 0.9 + vec3<f32>(0.03);
        return vec4<f32>(tonemap(cap), 1.0);
    }
    var c = shade(f.world, nrm, base, gloss, flags, facing, f.part, f.obj);
    // lico panelu (np. górnego, patrzącego w dół) doświetlone lampami kokpitu; lica patrzące w górę (pulpit)
    // dostają światło z okien same – bez dodatkowego rozjaśnienia byłyby szare jak na zdjęciach, a nie wyblakłe
    if (tex == 14u) {
        let up = clamp(normalize(f.nrm).y, 0.0, 1.0);
        c += base * 0.35 * (1.0 - 0.85 * up);
        // podświetlenie paneli nocą: białe napisy, kreski i symbole świecą od spodu ciepłym
        // światłem, lakier paneli zostaje ciemny; kolorowe legendy (FAULT, ON) i ekrany – bez zmian
        let night = g.p0.w;
        if (night > 0.0) {
            let lum = dot(base, vec3<f32>(0.2126, 0.7152, 0.0722));
            let sat = max(base.r, max(base.g, base.b)) - min(base.r, min(base.g, base.b));
            let label = smoothstep(0.42, 0.72, lum) * (1.0 - smoothstep(0.12, 0.3, sat));
            c = c * (1.0 - 0.55 * night * (1.0 - label)) + vec3<f32>(1.0, 0.93, 0.8) * label * night * 2.2;
        }
    }
    // wnętrze przekroju doświetlone (inaczej ginie w cieniu gondoli i skrzydła)
    // (tylko w wycinku 11:30–4:30 – poza nim ściana kanału świeciłaby jak jasna płyta za łopatkami)
    let dc = f.world - g.cut.xyz;
    let ac = atan2(dc.z, dc.y);
    let exposed = select(ac > -0.2618 && ac < 2.3562, dc.y < 0.0, g.misc.w < 0.0);
    if (cut_on && length(dc.yz) < 1.9 && exposed) {
        c += base * 0.55;
    }
    // wyróżnienie części: chłodna poświata na krawędziach i lekkie rozjaśnienie
    let hover = u32(g.p0.y) == part && part != 0u;
    let focus = (u32(g.p0.z) == part || u32(g.misc.y) == part) && part != 0u;
    if (hover || focus) {
        let v = normalize(g.eye.xyz - f.world);
        var n = normalize(f.nrm);
        if (!facing) { n = -n; }
        let rim = pow(1.0 - abs(dot(n, v)), 2.0);
        // stała poświata (bez pulsowania – otwarty moduł nie miga)
        let pulse = select(0.75, 1.0, hover);
        let glow = vec3<f32>(0.49, 0.83, 0.99);
        c = mix(c, c * 0.8 + glow * 0.2, select(0.12, 0.3, hover) * pulse) + glow * rim * select(0.45, 0.9, hover) * pulse;
    }
    var alpha = 1.0;
    if ((flags & 4u) != 0u) {
        alpha = 0.5;
        // Przezroczysta osłona reflektora z odbiciem otoczenia pod kątem.
        if ((f.part >> 29u) == 6u) {
            let view = normalize(g.eye.xyz - f.world);
            let normal = normalize(nrm);
            let edge = pow(1.0 - clamp(abs(dot(view, normal)), 0.0, 1.0), 5.0);
            alpha = 0.12 + 0.68 * edge;
            c = mix(c, ibl(reflect(-view, normal), 0.045), 0.62);
        }
        // Dwie warstwy okien pasażerskich. Z kabiny widok na zewnątrz jest jaśniejszy.
        if ((f.part >> 29u) == 5u) {
            let v = normalize(g.eye.xyz - f.world);
            let n = normalize(nrm);
            let edge = pow(1.0 - clamp(abs(dot(v,n)), 0.0, 1.0), 4.0);
            alpha = select(0.42 + 0.41 * edge, 0.09, g.p2.y > 0.5);
            c = mix(c, ibl(reflect(-v, n), 0.12), 0.08 + 0.46 * edge);
        }
        // Szyby kokpitu (Part::Cockpit). Z fotela pilota zachowujemy widoczność pasa.
        if (part == 7u && !engine_mesh) {
            let view = normalize(g.eye.xyz - f.world);
            let normal = normalize(nrm);
            let grazing = pow(1.0 - clamp(abs(dot(view, normal)), 0.0, 1.0), 4.0);
            let reflection = ibl(reflect(-view, normal), 0.035);
            if (g.p2.y > 0.5) {
                alpha = 0.10;
            } else {
                alpha = 0.39 + 0.53 * grazing;
                c = mix(c, reflection * vec3<f32>(0.62, 0.84, 0.95), 0.28 + 0.56 * grazing);
            }
        }
    }
    // mgła powietrzna z odległością
    let d = length(g.eye.xyz - f.world);
    let fog = 1.0 - exp(-d / g.p1.w);
    c = mix(c, g.sky_hor.rgb, fog * 0.8);
    return vec4<f32>(tonemap(c), alpha);
}

/* ---------------- płomienie ---------------- */

fn fbm(p0: vec2<f32>) -> f32 {
    var v = 0.0;
    var a = 0.55;
    var p = p0;
    for (var k = 0; k < 4; k++) {
        v += a * vnoise(p);
        p = p * 2.03 + vec2<f32>(1.7, 9.2);
        a *= 0.5;
    }
    return v;
}

/// Płomień: miękkie brzegi z kąta patrzenia (wygląda na „objętościowy”), języki ognia płynące wzdłuż
/// (szum zawinięty wokół osi), nasada niebieska, dalej biało-żółty, pomarańczowy i ciemnoczerwony koniec.
@fragment
fn fs_flame(f: VOut) -> @location(0) vec4<f32> {
    // płomień podlega tym samym przekrojom co silnik (połowa samolotu, plaster skrzydła) – inaczej widać go
    // w miejscu zdjętego silnika
    if (g.p2.z != 0.0 && f.world.z * g.p2.z < -0.01) {
        discard;
    }
    if (g.p3.w > g.p3.z && (f.world.z < g.p3.z || f.world.z > g.p3.w)) {
        discard;
    }
    let k = nb.extra.w;
    let t = f.col.r;
    let cs = f.col.g * 2.0 - 1.0;
    let sn = f.col.b * 2.0 - 1.0;
    let core = step(0.5, f.col.a);
    let seed = fract(f.col.a * 2.0) * 13.0 + core * 0.6;
    let time = g.p0.x + core * 0.5;
    let v = normalize(g.eye.xyz - f.world);
    let facing = abs(dot(normalize(f.nrm), v));
    let edge = pow(facing, 1.4);
    let q = vec2<f32>(cs, sn) * 1.6;
    let n = fbm(q + vec2<f32>(seed, t * 3.0 - time * 4.6));
    let n2 = fbm(q * 2.2 + vec2<f32>(-seed, t * 6.5 - time * 8.0));
    // przy małym przepływie paliwa płomień jest krótszy
    let body = 1.0 - smoothstep(0.18, 0.5 + 0.5 * k, t + (n - 0.5) * 0.7);
    let flick = 0.65 + 0.7 * n2;
    let a = body * edge * flick * k * mix(1.0, 0.75, core) * smoothstep(0.0, 0.06, t);
    var c = mix(vec3<f32>(0.35, 0.55, 1.0), vec3<f32>(1.0, 0.9, 0.62), smoothstep(0.04, 0.22, t));
    c = mix(c, vec3<f32>(1.0, 0.55, 0.12), smoothstep(0.2, 0.55, t));
    c = mix(c, vec3<f32>(0.8, 0.2, 0.04), smoothstep(0.55, 0.98, t));
    c = mix(c, vec3<f32>(1.0, 0.98, 0.92), core * 0.7 * (1.0 - smoothstep(0.05, 0.6, t)));
    c *= 1.0 + k * 0.3;
    return vec4<f32>(c * a * 0.55, a);
}

/* ---------------- płyta lotniska ---------------- */

struct GOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
};

@vertex
fn vs_ground(@builtin(vertex_index) i: u32) -> GOut {
    let q = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
    let p = vec3<f32>(q[i].x * 9000.0, g.p1.z, q[i].y * 9000.0);
    var o: GOut;
    o.clip = g.view_proj * vec4<f32>(p, 1.0);
    o.world = p;
    return o;
}

fn hash2(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

/* ---------------- lotnisko: nawierzchnie i oznakowanie ---------------- */

/// Pokrycie odcinka [a, b] przez piksel szerokości w (wygładzone krawędzie linii, także z daleka).
fn cov(x: f32, a: f32, b: f32, w: f32) -> f32 {
    return clamp((min(x + w * 0.5, b) - max(x - w * 0.5, a)) / w, 0.0, 1.0);
}
fn rect(p: vec2<f32>, u0: f32, u1: f32, v0: f32, v1: f32, w: vec2<f32>) -> f32 {
    return cov(p.x, u0, u1, w.x) * cov(p.y, v0, v1, w.y);
}
/// Linia o połowie szerokości h w odległości d od osi.
fn stripe(d: f32, h: f32, w: f32) -> f32 {
    return clamp((h - d) / w + 0.5, 0.0, 1.0) * min(1.0, 2.0 * h / w);
}
fn sd_box(p: vec2<f32>, u0: f32, u1: f32, v0: f32, v1: f32) -> f32 {
    let c = vec2<f32>(u0 + u1, v0 + v1) * 0.5;
    let q = abs(p - c) - vec2<f32>(u1 - u0, v1 - v0) * 0.5;
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0);
}
/// Suma dwóch nawierzchni z wyokrąglonym narożnikiem o promieniu r.
fn round_u(a: f32, b: f32, r: f32) -> f32 {
    let q = max(vec2<f32>(r - a, r - b), vec2<f32>(0.0));
    return max(r, min(a, b)) - length(q);
}
fn sd_seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let d = b - a;
    return length(p - a - d * clamp(dot(p - a, d) / dot(d, d), 0.0, 1.0));
}
/// Ćwierć okręgu (linia prowadząca na zakręcie): środek, promień i ćwiartka (znaki).
fn sd_arc(p: vec2<f32>, c: vec2<f32>, r: f32, q: vec2<f32>) -> f32 {
    let d = (p - c) * q;
    return select(1e5, abs(length(d) - r), d.x > 0.0 && d.y > 0.0);
}
/// Cyfry i litery pasa (wysokość 9 m): odległość od kresek.
fn glyph(p: vec2<f32>, k: i32) -> f32 {
    let v = array<vec2<f32>, 8>(vec2(-1.3, 0.4), vec2(1.3, 0.4), vec2(-1.3, 4.5), vec2(1.3, 4.5), vec2(-1.3, 8.6), vec2(1.3, 8.6), vec2(-0.1, 4.5), vec2(1.3, 6.5));
    var d = 1e5;
    if (k == 2) {
        d = min(sd_seg(p, v[4], v[5]), min(sd_seg(p, v[5], v[7]), min(sd_seg(p, v[7], v[0]), sd_seg(p, v[0], v[1]))));
    } else if (k == 7) {
        d = min(sd_seg(p, v[4], v[5]), sd_seg(p, v[5], vec2(-0.4, 0.4)));
    } else if (k == 0) {
        d = min(min(sd_seg(p, v[0], v[4]), sd_seg(p, v[1], v[5])), min(sd_seg(p, v[0], v[1]), sd_seg(p, v[4], v[5])));
    } else if (k == 9) {
        d = min(min(sd_seg(p, v[2], v[4]), sd_seg(p, v[1], v[5])), min(sd_seg(p, v[2], v[3]), min(sd_seg(p, v[4], v[5]), sd_seg(p, v[0], v[1]))));
    } else if (k == 10) {
        d = min(min(sd_seg(p, v[0], v[4]), sd_seg(p, v[4], v[5])), min(sd_seg(p, v[5], v[3]), min(sd_seg(p, v[3], v[2]), sd_seg(p, v[6], v[1]))));
    } else {
        d = min(sd_seg(p, v[0], v[4]), sd_seg(p, v[0], v[1]));
    }
    return d;
}

/// Kolor nawierzchni lotniska w punkcie (u, v); w – wielkość piksela na ziemi.
fn airport(p: vec2<f32>, w: vec2<f32>, d: f32) -> vec3<f32> {
    let wm = max(w.x, w.y);
    let fine = 1.0 - smoothstep(60.0, 260.0, d);
    let n1 = vnoise(p * 0.035) * 0.5 + vnoise(p * 0.11) * 0.3 + vnoise(p * 0.6) * 0.2 * fine + 0.1 * (1.0 - fine);
    let grain = ((vnoise(p * 23.0) - 0.5) * 0.5 + (vnoise(p * 61.0) - 0.5) * 0.5) * (1.0 - smoothstep(12.0, 70.0, d));
    // trawa: plamy i pasy po koszeniu
    var c = mix(vec3<f32>(0.075, 0.125, 0.042), vec3<f32>(0.14, 0.175, 0.07), n1) * (0.95 + 0.1 * step(0.5, fract(p.y / 24.0)));
    c *= 1.0 + grain * 0.6;
    // drogi kołowania: droga równoległa, łącznik A1 i zjazd z pasa, z wyokrąglonymi narożnikami
    let rw = sd_box(p, 0.0, 3000.0, -22.5, 22.5);
    var tw = round_u(sd_box(p, 28.5, 1861.5, -191.5, -168.5), sd_box(p, 28.5, 51.5, -191.5, 0.0), 22.0);
    tw = round_u(tw, sd_box(p, 1838.5, 1861.5, -191.5, 0.0), 22.0);
    let pave = round_u(tw, rw, 24.0);
    let ap = sd_box(p, 1420.0, 1800.0, -320.0, -190.0);
    let apron = round_u(ap, tw, 26.0);
    let shoulder = min(min(rw, tw), pave) - 7.5;
    let asphalt = vec3<f32>(0.088, 0.093, 0.099) * (0.9 + 0.22 * n1 + grain * 0.5);
    c = mix(c, vec3<f32>(0.115, 0.118, 0.122) * (0.9 + 0.2 * n1 + grain * 0.4), clamp(0.5 - shoulder / wm, 0.0, 1.0));
    c = mix(c, asphalt * 1.25, clamp(0.5 - min(pave, tw) / wm, 0.0, 1.0));
    c = mix(c, asphalt, clamp(0.5 - rw / wm, 0.0, 1.0));
    // ślady gumy w strefach przyziemienia
    let ue = min(p.x, 3000.0 - p.x);
    if (rw < 0.0) {
        let rub = smoothstep(250.0, 420.0, ue) * (1.0 - smoothstep(700.0, 1000.0, ue)) * (exp(-pow((abs(p.y) - 4.8) / 2.2, 2.0)) * 0.75);
        c *= 1.0 - rub * (0.75 + 0.25 * vnoise(vec2<f32>(p.x * 0.03, p.y * 3.0)));
    }
    // płyta postojowa: beton w płytach
    let cell = floor(p / 7.5);
    let local = fract(p / 7.5);
    let edge = min(min(local.x, 1.0 - local.x), min(local.y, 1.0 - local.y)) * 7.5;
    let conc = vec3<f32>(0.34, 0.35, 0.345) * (0.93 + 0.07 * ihash(cell)) * (0.92 + 0.12 * n1 + grain * 0.25) * (1.0 - 0.22 * stripe(edge, 0.03, wm));
    c = mix(c, conc, clamp(0.5 - min(ap, apron) / wm, 0.0, 1.0) * step(ap, 26.0) * (1.0 - clamp(0.5 - tw / wm, 0.0, 1.0)));

    // białe znaki pasa
    var white = 0.0;
    let av = abs(p.y);
    if (rw < 0.5) {
        white = max(white, rect(vec2<f32>(p.x, av), 0.0, 3000.0, 21.4, 22.3, w));
        if (ue > 66.0) {
            white = max(white, cov(p.y, -0.45, 0.45, w.y) * cov((p.x - 66.0) - floor((p.x - 66.0) / 50.0) * 50.0, 0.0, 30.0, w.x));
        }
        let k = av - 3.15;
        if (k > 0.0 && k < 21.6 - 1.8) {
            white = max(white, cov(ue, 6.0, 36.0, w.x) * cov(k - floor(k / 3.6) * 3.6, 0.0, 1.8, w.y));
        }
        for (var i = 0; i < 6; i++) {
            let u0 = 150.0 + f32(i) * 150.0;
            let m = 3 - i / 2;
            for (var j = 0; j < m; j++) {
                let v0 = 9.0 + f32(j) * 4.5;
                white = max(white, rect(vec2<f32>(ue, av), u0, u0 + 22.5, v0, v0 + 3.0, w));
            }
        }
        white = max(white, rect(vec2<f32>(ue, av), 400.0, 450.0, 9.0, 17.0, w));
        // oznaczenia pasa: 27 R i 09 L
        if (ue > 38.0 && ue < 64.0 && av < 6.0) {
            let left = p.x < 1500.0;
            let q = vec2<f32>(select(p.y, -p.y, left), ue);
            var g1 = 0.0;
            if (q.y > 51.5) {
                let a = select(0, 2, left);
                let b = select(9, 7, left);
                g1 = min(glyph(q - vec2<f32>(-2.5, 52.5), a), glyph(q - vec2<f32>(2.5, 52.5), b));
            } else {
                g1 = glyph(q - vec2<f32>(0.0, 39.5), select(11, 10, left));
            }
            white = max(white, stripe(g1, 0.42, wm));
        }
    }
    c = mix(c, vec3<f32>(0.8, 0.82, 0.83), white * 0.9);

    // żółte linie: osie dróg, łuki (te same promienie, po których jadą samoloty), krawędzie, stanowisko
    var y = 1e5;
    if (min(tw, ap) < 60.0 || rw < 30.0) {
        y = min(y, sd_seg(p, vec2(80.0, -180.0), vec2(1818.0, -180.0)));
        y = min(y, sd_seg(p, vec2(40.0, -140.0), vec2(40.0, -36.0)));
        y = min(y, sd_seg(p, vec2(1850.0, -148.0), vec2(1850.0, -50.0)));
        y = min(y, sd_arc(p, vec2(80.0, -140.0), 40.0, vec2(-1.0, -1.0)));
        y = min(y, sd_arc(p, vec2(76.0, -36.0), 36.0, vec2(-1.0, 1.0)));
        y = min(y, sd_arc(p, vec2(1800.0, -50.0), 50.0, vec2(1.0, 1.0)));
        y = min(y, sd_arc(p, vec2(1818.0, -148.0), 32.0, vec2(1.0, -1.0)));
        y = min(y, sd_arc(p, vec2(1594.0, -214.0), 34.0, vec2(-1.0, 1.0)));
        y = min(y, sd_arc(p, vec2(1526.0, -214.0), 34.0, vec2(1.0, 1.0)));
        y = min(y, sd_seg(p, vec2(1560.0, -214.0), vec2(1560.0, -303.4)));
        y = min(y, sd_seg(p, vec2(1556.0, -303.4), vec2(1564.0, -303.4)));
    }
    var yel = stripe(y, 0.15, wm);
    // podwójna krawędź dróg kołowania (nie przez płytę i nie przez pas)
    if (tw > -2.0 && tw < 1.0 && apron > -1.0 + 0.0 * tw && rw > 3.0 && ap > 1.5) {
        yel = max(yel, max(stripe(abs(tw + 0.4), 0.075, wm), stripe(abs(tw + 0.75), 0.075, wm)));
    }
    // linia oczekiwania przed pasem: dwie ciągłe od strony drogi, dwie przerywane od strony pasa
    if (abs(p.x - 40.0) < 12.0 && abs(p.y + 90.0) < 4.0) {
        let dash = cov(fract(p.x / 1.8) * 1.8, 0.0, 0.9, w.x);
        yel = max(yel, max(cov(p.y, -91.4, -91.1, w.y), cov(p.y, -90.8, -90.5, w.y)) * cov(p.x, 28.9, 51.1, w.x));
        yel = max(yel, max(cov(p.y, -90.2, -89.9, w.y), cov(p.y, -89.6, -89.3, w.y)) * dash * cov(p.x, 28.9, 51.1, w.x));
    }
    c = mix(c, vec3<f32>(0.78, 0.46, 0.035), yel * 0.95);
    // stanowisko: czerwone granice strefy i białe pola postoju sprzętu
    if (ap < 1.0) {
        let g = vec2<f32>(abs(p.x - 1560.0), p.y);
        let red = max(rect(g, 37.85, 38.15, -318.0, -228.0, w), rect(g, 4.0, 38.15, -313.3, -313.0, w));
        c = mix(c, vec3<f32>(0.6, 0.05, 0.035), red);
        let b = abs(sd_box(g, 42.0, 58.0, -316.0, -300.0));
        c = mix(c, vec3<f32>(0.75), stripe(b, 0.1, wm));
    }
    return c;
}

@fragment
fn fs_ground(f: GOut) -> @location(0) vec4<f32> {
    let p = f.world.xz;
    // płyty betonu 7,5 × 7,5 m z lekko różnym odcieniem i fugami
    let cell = floor(p / 7.5);
    let local = fract(p / 7.5);
    let tone = 0.95 + 0.05 * hash2(cell);
    let d = length(g.eye.xyz - f.world);
    let fw = clamp(d * 0.0009, 0.002, 0.06);
    let joint = 1.0 - 0.1 * (1.0 - smoothstep(60.0, 220.0, d)) * (1.0 - smoothstep(0.0, fw * 2.0, min(min(local.x, 1.0 - local.x), min(local.y, 1.0 - local.y))));
    var base = srgb_to_linear(vec3<f32>(0.63, 0.64, 0.64)) * tone * joint;
    // żółta linia prowadząca pod osią samolotu i czerwona linia stanowiska
    let line_w = 0.075;
    let yellow = 1.0 - smoothstep(line_w, line_w + fw * 3.0, abs(p.y));
    base = mix(base, srgb_to_linear(vec3<f32>(0.95, 0.74, 0.12)), yellow * step(p.x, 120.0));
    let stop = (1.0 - smoothstep(0.1, 0.1 + fw * 3.0, abs(p.x + 36.5))) * step(abs(p.y), 3.0);
    base = mix(base, srgb_to_linear(vec3<f32>(0.85, 0.18, 0.15)), stop);
    // lotnisko: punkt sceny → układ pasa (samolot stoi w środku sceny, porusza się ziemia)
    let cs = cos(g.apt.z);
    let sn = sin(g.apt.z);
    let uv = vec2<f32>(g.apt.x - cs * p.x - sn * p.y, g.apt.y - sn * p.x + cs * p.y);
    let uw = max(fwidth(uv), vec2<f32>(0.004));
    if (g.apt.w > 0.5) {
        base = airport(uv, uw, d);
    }
    let n = vec3<f32>(0.0, 1.0, 0.0);
    let dir0 = normalize(f.world - g.eye.xyz);
    let sh = mix(1.0, shadow(f.world, n), g.p1.x);
    let night = g.p0.w;
    let l = normalize(g.sun.xyz);
    var c = base * (vec3<f32>(0.5, 0.53, 0.58) * mix(0.75, 0.1, night) + vec3<f32>(1.0, 0.96, 0.9) * max(l.y, 0.0) * sh * g.sun.w * (1.0 - night * 0.93));
    // plamy światła reflektorów na płycie (beton – matowy, lekki połysk)
    let lit = lamps_at(f.world, n, -dir0, 0.85, vec3<f32>(0.03), true);
    c += base * lit.diff + lit.spec;
    let fog = 1.0 - exp(-d / (g.p1.w * 0.6));
    let dir = dir0;
    c = mix(c, sky(dir), clamp(fog, 0.0, 1.0));
    return vec4<f32>(tonemap(c), 1.0);
}

/* ---------------- niebo ---------------- */

struct SOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_sky(@builtin(vertex_index) i: u32) -> SOut {
    let p = vec2<f32>(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0);
    var o: SOut;
    o.clip = vec4<f32>(p, 0.0, 1.0);
    o.ndc = p;
    return o;
}

@fragment
fn fs_sky(f: SOut) -> @location(0) vec4<f32> {
    let a = g.inv_view_proj * vec4<f32>(f.ndc, 1.0, 1.0);
    let b = g.inv_view_proj * vec4<f32>(f.ndc, 0.5, 1.0);
    let dir = normalize(a.xyz / a.w - b.xyz / b.w);
    var c = sky(-dir);
    // gwiazdy nocą
    if (g.p0.w > 0.01 && dir.y < 0.0) {
        let s = -dir;
        let q = floor(s.xz / max(s.y, 0.05) * 160.0);
        let star = step(0.9988, hash2(q)) * smoothstep(0.0, 0.3, s.y);
        c += vec3<f32>(star * g.p0.w * 1.5);
    }
    return vec4<f32>(tonemap(c), 1.0);
}
