struct Post {
    settings: vec4<f32>,
    size: vec4<f32>,
}

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var scene_sampler: sampler;
@group(0) @binding(2) var<uniform> post: Post;

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOut {
    let x = f32((index << 1u) & 2u);
    let y = f32(index & 2u);
    var out: VertexOut;
    out.uv = vec2<f32>(x, 1.0 - y);
    out.clip = vec4<f32>(x * 2.0 - 1.0, y * 2.0 - 1.0, 0.0, 1.0);
    return out;
}

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

@fragment
fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    let threshold = post.settings.x;
    let bloom_strength = post.settings.y;
    let vignette_strength = post.settings.z;
    let saturation = post.settings.w;
    let radius_scale = post.size.z;
    let contrast = post.size.w;
    let base = textureSampleLevel(scene, scene_sampler, input.uv, 0.0).rgb;
    var glow = vec3<f32>(0.0);
    for (var i = 0u; i < 16u; i++) {
        let t = f32(i) + 0.5;
        let radius = sqrt(t / 16.0) * 14.0 * radius_scale;
        let angle = t * 2.39996323;
        let offset = vec2<f32>(cos(angle), sin(angle)) * radius * post.size.xy;
        let c = textureSampleLevel(scene, scene_sampler, input.uv + offset, 0.0).rgb;
        glow = glow + c * max(luma(c) - threshold, 0.0);
    }
    glow = glow / 16.0;
    var color = base + glow * bloom_strength;
    let d = input.uv - vec2<f32>(0.5, 0.5);
    color = color * (1.0 - vignette_strength * 2.0 * dot(d, d));
    color = mix(vec3<f32>(luma(color)), color, saturation);
    color = (color - vec3<f32>(0.5)) * contrast + vec3<f32>(0.5);
    return vec4<f32>(max(color, vec3<f32>(0.0)), 1.0);
}
