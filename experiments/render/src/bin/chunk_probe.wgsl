struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) shade: vec4<f32>,
}

@vertex
fn vertex(@location(0) point: vec3<f32>, @location(1) shade: vec4<f32>) -> VertexOut {
    let clip = vec3<f32>((point.x - 96.0) / 38.0,
        (point.y - 26.0 - (point.z - 80.0) * 0.65) / 28.0,
        0.55 + (point.z - 80.0) * 0.008 - point.y * 0.006);
    return VertexOut(vec4<f32>(clip, 1.0), shade);
}

@fragment
fn fragment(input: VertexOut) -> @location(0) vec4<f32> {
    return input.shade;
}
