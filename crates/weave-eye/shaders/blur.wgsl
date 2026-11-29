@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var depth_map: texture_depth_2d;
@group(0) @binding(2) var<uniform> frame_blur: Frame;

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let x = f32((index << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(index & 2u) * 2.0 - 1.0;
    return vec4<f32>(x, y, 0.0, 1.0);
}

fn linear_depth(depth: f32) -> f32 {
    return -frame_blur.proj[3][2] / (depth + frame_blur.proj[2][2]);
}

@fragment
fn fs_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<i32>(textureDimensions(source));
    let full = vec2<i32>(frame_blur.viewport.xy);
    let pixel = vec2<i32>(position.xy);
    let center_depth = textureLoad(depth_map, clamp(pixel * 2, vec2<i32>(0, 0), full - vec2<i32>(1, 1)), 0);
    let center_z = linear_depth(min(center_depth, 0.999999));
    var sum = 0.0;
    var weight_sum = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let tap = clamp(pixel + vec2<i32>(x, y), vec2<i32>(0, 0), size - vec2<i32>(1, 1));
            let tap_depth = textureLoad(depth_map, clamp(tap * 2, vec2<i32>(0, 0), full - vec2<i32>(1, 1)), 0);
            let tap_z = linear_depth(min(tap_depth, 0.999999));
            let spatial = exp(-f32(x * x + y * y) / 2.0);
            let similarity = exp(-abs(tap_z - center_z) / (0.04 * abs(center_z) + 0.0001));
            let weight = spatial * similarity;
            sum = sum + textureLoad(source, tap, 0).r * weight;
            weight_sum = weight_sum + weight;
        }
    }
    let average = sum / max(weight_sum, 0.0001);
    return vec4<f32>(average, average, average, 1.0);
}
