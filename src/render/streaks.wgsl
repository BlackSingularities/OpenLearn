// Cząsteczki (wstęgi smug) i nakładki w układzie świata: wstęga poszerzana na ekranie do zadanej grubości
// w pikselach, z miękką krawędzią; głowa cząstki to okrągła plamka; trójkąty nakładek – bez poszerzania.

struct U {
    view_proj: mat4x4<f32>,
    // szerokość i wysokość obrazu (piksele), piksele na punkt egui
    vp: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: U;

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) q: vec2<f32>,
    @location(1) half_px: f32,
    @location(2) color: vec4<f32>,
};

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
}

@vertex
fn vs_streak(@location(0) p: vec3<f32>, @location(1) nb: vec3<f32>, @location(2) q: vec2<f32>, @location(3) w: f32, @location(4) c: vec4<f32>) -> VOut {
    var o: VOut;
    var a = u.view_proj * vec4<f32>(p, 1.0);
    let hp = select(0.0, w * 0.5 * u.vp.z + 0.6, w > 0.0);
    if (hp > 0.0) {
        let b = u.view_proj * vec4<f32>(nb, 1.0);
        let half = u.vp.xy * 0.5;
        let sa = a.xy / max(a.w, 1e-4) * half;
        let sb = b.xy / max(b.w, 1e-4) * half;
        var d = sa - sb;
        let l = length(d);
        d = select(vec2<f32>(1.0, 0.0), d / max(l, 1e-6), l > 1e-4);
        let n = vec2<f32>(-d.y, d.x);
        let off = (n * q.x + d * q.y) * hp;
        a = vec4<f32>(a.xy + off / half * a.w, a.z, a.w);
    }
    o.clip = a;
    o.q = q;
    o.half_px = hp;
    o.color = vec4<f32>(to_linear(c.rgb), c.a);
    return o;
}

@fragment
fn fs_streak(f: VOut) -> @location(0) vec4<f32> {
    var a = f.color.a;
    if (f.half_px > 0.0) {
        // miękka krawędź na ostatnim pikselu (wstęga i okrągła głowa)
        let r = length(f.q);
        a = a * clamp((1.0 - r) * f.half_px, 0.0, 1.0);
    }
    return vec4<f32>(f.color.rgb * a, a);
}
