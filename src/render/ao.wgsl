// SSAO po rozwiązaniu MSAA. Kamera ma nieskończoną projekcję i odwróconą głębię.
struct Camera {
    vp: mat4x4<f32>,
    inv: mat4x4<f32>,
}
@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var color: texture_2d<f32>;
@group(0) @binding(2) var depth: texture_depth_multisampled_2d;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

// Pozycja względem oka. Próbki tła nigdy nie uczestniczą w okluzji.
fn relative(p: vec2<i32>, size: vec2<i32>) -> vec3<f32> {
    let pixel = clamp(p, vec2<i32>(0), size - 1);
    let z = max(textureLoad(depth, pixel, 0), 0.000001);
    let uv = (vec2<f32>(pixel) + 0.5) / vec2<f32>(size);
    let ray = camera.inv * vec4<f32>(uv * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0), 0.0, 1.0);
    return ray.xyz / (camera.inv[2].w * z);
}
fn shorter(a: vec3<f32>, b: vec3<f32>) -> vec3<f32> {
    return select(a, b, dot(a, a) > dot(b, b));
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<i32>(pos.xy);
    let src = textureLoad(color, p, 0);
    if (textureLoad(depth, p, 0) <= 0.0) { return src; }
    let size = vec2<i32>(textureDimensions(depth));
    let c = relative(p, size);
    let meters = 2.0 * length(c) * length(camera.inv[1].xyz) / f32(size.y);
    if (meters > 0.45) { return src; }
    let dx = vec2<i32>(1, 0);
    let dy = vec2<i32>(0, 1);
    let x = shorter(relative(p + dx, size) - c, c - relative(p - dx, size));
    let y = shorter(relative(p + dy, size) - c, c - relative(p - dy, size));
    let normal = cross(y, x);
    let n = normal * inverseSqrt(max(dot(normal, normal), 1e-22));
    let radius = clamp(19.0 * meters, 0.055, 1.25);
    let pixels = min(radius / meters, 36.0);
    var occlusion = 0.0;
    var dir = vec2<f32>(0.92388, 0.38268);
    for (var i = 0; i < 16; i++) {
        let scale = (f32(i) + 1.0) / 16.0;
        let delta = vec2<i32>(round(dir * (1.0 + scale * scale * pixels)));
        let v = relative(p + delta, size) - c;
        let dist = max(length(v), 0.00001);
        let horizon = max(0.0, (dot(n, v) - meters * 0.12) / dist - 0.085);
        occlusion += horizon * (1.0 - smoothstep(0.15, 1.0, dist / radius));
        dir = vec2<f32>(-0.73737 * dir.x - 0.67549 * dir.y, 0.67549 * dir.x - 0.73737 * dir.y);
    }
    let ao = min(0.43, occlusion * (1.65 / 16.0)) * (1.0 - smoothstep(0.15, 0.45, meters));
    return vec4<f32>(src.rgb * (1.0 - ao), src.a);
}
