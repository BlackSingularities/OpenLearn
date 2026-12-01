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
};

// węzły jednego modelu i jego ustawienia: odbicie lustrzane (x), przesunięcie numerów części (y), przekrój (z)
struct NodeBlock {
    m: array<mat4x4<f32>, 96>,
    extra: vec4<f32>,
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var<uniform> nb: NodeBlock;
@group(0) @binding(2) var shadow_map: texture_depth_2d;
@group(0) @binding(3) var shadow_cmp: sampler_comparison;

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
};

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
}

@vertex
fn vs_mesh(v: VIn) -> VOut {
    let m = nb.m[min((v.part >> 16u) & 127u, 95u)];
    let w = m * vec4<f32>(v.pos, 1.0);
    var o: VOut;
    o.clip = g.view_proj * w;
    o.world = w.xyz;
    o.nrm = (m * vec4<f32>(v.nrm, 0.0)).xyz;
    o.col = v.col;
    o.part = v.part;
    return o;
}

@vertex
fn vs_shadow(v: VIn) -> @builtin(position) vec4<f32> {
    // bez przekroju w cieniu – i tak niewiele zmienia, a przekrój działa z każdej strony
    let m = nb.m[min((v.part >> 16u) & 127u, 95u)];
    return g.light_vp * (m * vec4<f32>(v.pos, 1.0));
}

/// Cień rzucany (PCF 5×5) – 1 w pełnym słońcu, 0 w cieniu.
fn shadow(world: vec3<f32>, n: vec3<f32>) -> f32 {
    let lp = g.light_vp * vec4<f32>(world + n * 0.04, 1.0);
    let uv = vec2<f32>(lp.x * 0.5 + 0.5, 0.5 - lp.y * 0.5);
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || lp.z > 1.0) {
        return 1.0;
    }
    let texel = 1.0 / vec2<f32>(textureDimensions(shadow_map));
    var s = 0.0;
    for (var y = -2; y <= 2; y++) {
        for (var x = -2; x <= 2; x++) {
            s += textureSampleCompareLevel(shadow_map, shadow_cmp, uv + vec2<f32>(f32(x), f32(y)) * texel * 1.2, lp.z - 0.0008);
        }
    }
    return s / 25.0;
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
    let sd = max(dot(dir, normalize(g.sun.xyz)), 0.0);
    c += vec3<f32>(1.0, 0.92, 0.78) * (pow(sd, 900.0) * 6.0 + pow(sd, 12.0) * 0.12) * g.sun.w * (1.0 - g.p0.w);
    return c;
}

/// Tone mapping (ACES, przybliżenie Narkowicza).
fn tonemap(c: vec3<f32>) -> vec3<f32> {
    let a = c * 0.9;
    return clamp((a * (2.51 * a + 0.03)) / (a * (2.43 * a + 0.59) + 0.14), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn shade(world: vec3<f32>, n0: vec3<f32>, base: vec3<f32>, gloss: f32, flags: u32, facing: bool) -> vec3<f32> {
    var n = normalize(n0);
    let v = normalize(g.eye.xyz - world);
    if (!facing) {
        n = -n;
    }
    let l = normalize(g.sun.xyz);
    let metal = (flags & 1u) != 0u;
    let sh = mix(1.0, shadow(world, n), g.p1.x);
    let ndl = max(dot(n, l), 0.0);
    // otoczenie: niebo z góry, odbita ziemia z dołu
    var hemi = mix(vec3<f32>(0.32, 0.30, 0.28), g.sky_top.rgb * 0.9 + vec3<f32>(0.1), n.y * 0.5 + 0.5);
    if (g.misc.z > 0.5) {
        hemi = mix(vec3<f32>(0.22, 0.22, 0.24), vec3<f32>(0.85, 0.86, 0.9), n.y * 0.5 + 0.5);
    }
    let night = g.p0.w;
    let amb = hemi * mix(0.55, 0.2, night) + vec3<f32>(0.03, 0.04, 0.07) * night;
    let diff_col = select(base, base * 0.35, metal);
    var c = diff_col * (amb + vec3<f32>(1.0, 0.96, 0.9) * ndl * sh * g.sun.w * (1.0 - night * 0.92));
    // połysk: rozbłysk słońca i odbicie nieba (Fresnel)
    let hv = normalize(l + v);
    let spec_pow = exp2(2.0 + gloss * 9.0);
    let f0 = select(vec3<f32>(0.04), base, metal);
    let fres = f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - max(dot(n, v), 0.0), 5.0);
    let spec = pow(max(dot(n, hv), 0.0), spec_pow) * (spec_pow + 8.0) / 50.0;
    c += fres * spec * sh * g.sun.w * gloss * (1.0 - night);
    let r = reflect(-v, n);
    // metale odbijają otoczenie studyjne (wyraźne refleksy), lakier – niebo
    var env = sky(r);
    if (metal || g.misc.z > 0.5) {
        env = studio_env(r);
    }
    let refl = select(0.55, 1.0, metal);
    c += fres * env * gloss * refl * mix(1.0, 0.15, night);
    // światło konturowe od tyłu i lampa od strony kamery w studiu (wnętrze przekroju nie ginie w cieniu)
    if (g.p2.x > 0.5) {
        c += diff_col * select(0.3, 0.5, g.misc.z > 0.5) * pow(max(dot(n, v), 0.0), 1.5);
    }
    if (g.misc.z > 0.5) {
        let rim = pow(1.0 - max(dot(n, v), 0.0), 3.0) * max(dot(n, normalize(vec3<f32>(0.5, 0.4, -0.75))), 0.0);
        c += vec3<f32>(0.45, 0.52, 0.65) * rim;
    }
    return c;
}

@fragment
fn fs_mesh(f: VOut, @builtin(front_facing) facing0: bool) -> @location(0) vec4<f32> {
    // odbicie lustrzane odwraca kolejność wierzchołków – strona przednia też się odwraca
    let facing = select(facing0, !facing0, nb.extra.x > 0.5);
    let flags = (f.part >> 8u) & 255u;
    let part = select(0u, (f.part & 255u) + u32(nb.extra.y), (f.part & 255u) != 0u);
    let cut_on = g.cut.w > 0.0 && nb.extra.z > 0.5;
    // widoczne tylko z zewnątrz (maska szyb): z kokpitu przez nią widać
    if ((flags & 32u) != 0u && g.p2.y > 0.5) {
        discard;
    }
    // przekrój samolotu płaszczyzną symetrii
    if (g.p2.z != 0.0 && f.world.z * g.p2.z < -0.01) {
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
    // przekrój: ćwiartka poszycia lewego silnika (góra, strona zewnętrzna) znika
    if (cut_on && (flags & 8u) != 0u) {
        let d = f.world - g.cut.xyz;
        // ćwiartka (góra, strona kamery) albo – przy osprzęcie – cała dolna połowa
        let lower_half = g.misc.w < 0.0 && d.y < 0.0;
        if ((lower_half || (g.misc.w > 0.0 && d.y > 0.0 && d.z > 0.0)) && abs(d.x) < g.cut.w) {
            discard;
        }
    }
    // rentgen: poszycie rysowane rzadkim rastrem (przezroczystość bez sortowania)
    if (g.misc.x > 0.5 && (flags & 8u) != 0u) {
        let q = vec2<u32>(f.clip.xy);
        if (((q.x + q.y * 2u) % 4u) != 0u) {
            discard;
        }
    }
    let base = srgb_to_linear(f.col.rgb);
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
    var c = shade(f.world, f.nrm, base, f.col.a, flags, facing);
    // wnętrze przekroju doświetlone (inaczej ginie w cieniu gondoli i skrzydła)
    if (cut_on && length((f.world - g.cut.xyz).yz) < 1.9 && f.world.z > g.cut.z - 0.1) {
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
        let pulse = select(0.75 + 0.25 * sin(g.p0.x * 3.0), 1.0, hover);
        let glow = vec3<f32>(0.49, 0.83, 0.99);
        c = mix(c, c * 0.8 + glow * 0.2, select(0.12, 0.3, hover) * pulse) + glow * rim * select(0.45, 0.9, hover) * pulse;
    }
    var alpha = 1.0;
    if ((flags & 4u) != 0u) {
        alpha = 0.5;
    }
    // mgła powietrzna z odległością
    let d = length(g.eye.xyz - f.world);
    let fog = 1.0 - exp(-d / g.p1.w);
    c = mix(c, g.sky_hor.rgb, fog * 0.8);
    return vec4<f32>(tonemap(c), alpha);
}

/* ---------------- płyta lotniska ---------------- */

struct GOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
};

@vertex
fn vs_ground(@builtin(vertex_index) i: u32) -> GOut {
    let q = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
    let p = vec3<f32>(q[i].x * 3000.0, g.p1.z, q[i].y * 3000.0);
    var o: GOut;
    o.clip = g.view_proj * vec4<f32>(p, 1.0);
    o.world = p;
    return o;
}

fn hash2(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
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
    let n = vec3<f32>(0.0, 1.0, 0.0);
    let sh = mix(1.0, shadow(f.world, n), g.p1.x);
    let night = g.p0.w;
    let l = normalize(g.sun.xyz);
    var c = base * (vec3<f32>(0.5, 0.53, 0.58) * mix(0.75, 0.1, night) + vec3<f32>(1.0, 0.96, 0.9) * max(l.y, 0.0) * sh * g.sun.w * (1.0 - night * 0.93));
    let fog = 1.0 - exp(-d / (g.p1.w * 0.6));
    let dir = normalize(f.world - g.eye.xyz);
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
