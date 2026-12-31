// Ekrany kokpitu: obraz z atlasu na szybkach ekranów (świeci sam, bez oświetlenia sceny) i mipmapy atlasu.

struct U {
    view_proj: mat4x4<f32>,
};

@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) bright: f32,
};

@vertex
fn vs_screen(@location(0) p: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) b: f32) -> VOut {
    var o: VOut;
    o.clip = u.view_proj * vec4<f32>(p, 1.0);
    o.uv = uv;
    o.bright = b;
    return o;
}

@fragment
fn fs_screen(f: VOut) -> @location(0) vec4<f32> {
    let c = textureSample(atlas, samp, f.uv).rgb;
    // zgaszony ekran: prawie czarna szyba
    let l = mix(vec3<f32>(0.0006, 0.0007, 0.0009), c, f.bright);
    // obraz sceny egui czyta jeszcze raz jako sRGB – bez tego kodowania barwy ekranów wychodziły za ciemne
    let g = select(1.055 * pow(l, vec3<f32>(1.0 / 2.4)) - 0.055, l * 12.92, l <= vec3<f32>(0.0031308));
    return vec4<f32>(g, 1.0);
}
