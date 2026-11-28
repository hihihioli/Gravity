@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> @builtin(position) vec4<f32>{
     let positions = array<vec2<f32>, 3>(
            vec2<f32>(-1.0, -1.0),
            vec2<f32>( 3.0, -1.0),
            vec2<f32>(-1.0,  3.0),
     );

    return vec4f(positions[vertex_index], 0.0, 1.0);
}

@fragment
fn fs_main(@builtin(position) position: vec4f) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(position.xy);
    let color = vec2f(pixel)/1400;
    if (color.x > 1 || color.y > 1) {
        discard;
    }
    return vec4<f32>(color,0.0,1.0);
}