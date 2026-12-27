struct Uniforms {
    dimensions: vec2f,
    cam_center: vec2f,
    cam_zoom: f32,
    alpha: f32,
    r_mul: f32,
}

@group(0) @binding(0) var<storage, read> old_positions: array<vec2f>;
@group(0) @binding(1) var<storage, read> positions: array<vec2f>;
@group(0) @binding(2) var<storage, read> radii: array<f32>;
@group(0) @binding(3) var<storage, read> colors: array<vec4f>;
@group(0) @binding(4) var<uniform> uniforms: Uniforms;

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) color: vec4f,
    @location(1) local_space: vec2f,
};

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) instance_id: u32) -> VertexOutput {
    let old_position = old_positions[instance_id];
    let position = positions[instance_id];
    let radius = radii[instance_id] * uniforms.r_mul;
    let color = colors[instance_id];

    let offset = VERTICES[vertex_index] * radius;
    let world = mix(old_position, position, uniforms.alpha) + offset;
    let ndc: vec2f = world_to_ndc(world, uniforms.cam_center, uniforms.cam_zoom, uniforms.dimensions);

    var out: VertexOutput;
    out.clip_position = vec4f(ndc, 0.0, 1.0);
    out.color = color;
    out.local_space = VERTICES[vertex_index];

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let r = length(in.local_space);
    let pixel_width = fwidth(r);
    let alpha = 1.0 - smoothstep(1.0-pixel_width * 1.5,1.0,r);

    if alpha <= 0.0 {
        discard;
    }

    return vec4<f32>(in.color.rgb, in.color.a * alpha);
}

fn world_to_ndc(world: vec2f, cam_center: vec2f, cam_zoom: f32, resolution: vec2f) -> vec2f {
    return (world - cam_center) * cam_zoom * 2.0 / resolution;
}

const VERTICES = array<vec2<f32>, 6>(
    vec2<f32>(-1.0, -1.0),
    vec2<f32>(-1.0,  1.0),
    vec2<f32>( 1.0,  1.0),
    vec2<f32>( 1.0,  1.0),
    vec2<f32>( 1.0, -1.0),
    vec2<f32>(-1.0, -1.0),
);