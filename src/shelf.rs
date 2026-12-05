use macroquad::math::{IVec3, Vec3, vec3};

pub const BOXES: [(Vec3, Vec3); 2] = [
    (vec3(3., 9., 9.), vec3(13., 11., 16.)),
    (vec3(5., 8., 12.), vec3(11., 9., 16.)),
];

/// Rotate the north-facing model around the center of its block.
pub fn rotate(point: Vec3, facing: IVec3) -> Vec3 {
    match facing {
        IVec3::X => vec3(1. - point.z, point.y, point.x),
        IVec3::Z => vec3(1. - point.x, point.y, 1. - point.z),
        IVec3::NEG_X => vec3(point.z, point.y, 1. - point.x),
        _ => point,
    }
}

pub fn boxes(block: IVec3, facing: IVec3) -> impl Iterator<Item = (Vec3, Vec3)> {
    let origin = block.as_vec3();
    BOXES.into_iter().map(move |(a, b)| {
        let a = rotate(a / 16., facing) + origin;
        let b = rotate(b / 16., facing) + origin;
        (a.min(b), a.max(b))
    })
}
