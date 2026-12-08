use crate::textures;
pub use crate::textures::tile_rect;
use macroquad::miniquad::{
    Backend, BlendFactor, BlendState, BlendValue, BufferId, BufferLayout, BufferSource, BufferType,
    BufferUsage, Comparison, Equation, PassAction, Pipeline, PipelineParams, RenderingBackend,
    ShaderError, ShaderId, ShaderMeta, UniformBlockLayout, UniformsSource, VertexAttribute,
    VertexFormat, gl,
};
use macroquad::prelude::*;
use macroquad::window::get_internal_gl;
use rustcraft::player::Player;
use rustcraft::shelf;
use rustcraft::simulation::{MAX_BREAK_PARTICLES, Simulation};
use rustcraft::world::{
    Block, CHUNK, ChestSide, ComparatorState, LeverState, PistonState, RepeaterState,
    Spider, TorchState, WireSide, World, cauldron_boxes, chest_box, composter_boxes, hash,
};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

const CHUNK_RADIUS: f32 = 11.32;
pub const DEFAULT_DRAW_DISTANCE: f32 = 64.0;
const BUILDS_PER_FRAME: usize = 4;
const MAX_DROP_QUADS: usize = 2048;
const MAX_PISTON_QUADS: usize = 2048;
const AVATAR_HEIGHT: f32 = 32. / 16.;
const AVATAR_BOTTLE_GRIP: Vec3 = vec3(-3.45 / 16., 8.25 / 16., -2.3 / 16.);
const AVATAR_MOUTH: Vec3 = vec3(0., -1.8 / 16., -4.2 / 16.);
const BOTTLE_GRIP: Vec3 = vec3(0., -0.21, 0.);
const BOTTLE_LIP: Vec3 = vec3(0., 0.34, 0.);
const AVATAR_BOTTLE_SCALE: f32 = 0.48;
const POTION_NECK_ROW: usize = 5 * textures::TILE_SIZE / 16;
const VISIBLE_COWS: usize = 48;
const COW_QUADS: usize = 54;
const VISIBLE_SPIDERS: usize = 48;
const SPIDER_QUADS: usize = 72;
const GENERATED_ITEMS: [Block; 43] = [
    Block::Diamond,
    Block::DiamondPickaxe,
    Block::Lava,
    Block::Flint,
    Block::FlintAndSteel,
    Block::RedstoneTorch,
    Block::RedstoneDust,
    Block::RepeaterNorth1,
    Block::LeverFloorNorth,
    Block::ComparatorNorth,
    Block::Cauldron,
    Block::Hopper,
    Block::EmptyBucket,
    Block::MilkBucket,
    Block::GlassBottle,
    Block::SwiftnessPotion,
    Block::SlownessPotion,
    Block::WaterBottle,
    Block::BrewingStand,
    Block::AwkwardPotion,
    Block::MundanePotion,
    Block::StrengthPotion,
    Block::NetherWart,
    Block::Sugar,
    Block::SugarCane,
    Block::BrownMushroom,
    Block::SpiderEye,
    Block::FermentedSpiderEye,
    Block::BlazePowder,
    Block::BlazeRod,
    Block::Arrow,
    Block::Snowball,
    Block::Stick,
    Block::WoodenPickaxe,
    Block::StonePickaxe,
    Block::IronPickaxe,
    Block::Apple,
    Block::Bread,
    Block::Wheat,
    Block::WheatSeeds,
    Block::WoodenHoe,
    Block::Bone,
    Block::BoneMeal,
];
pub const HORIZON: Color = Color::new(0.76, 0.86, 0.80, 1.0);
pub const ZENITH: Color = Color::new(0.28, 0.58, 0.69, 1.0);

struct Face {
    normal: IVec3,
    corners: [[f32; 3]; 4],
    light: f32,
}

const FACES: [Face; 6] = [
    Face {
        normal: IVec3::Y,
        corners: [[0., 1., 0.], [1., 1., 0.], [1., 1., 1.], [0., 1., 1.]],
        light: 1.0,
    },
    Face {
        normal: IVec3::NEG_Y,
        corners: [[0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.]],
        light: 0.58,
    },
    Face {
        normal: IVec3::X,
        corners: [[1., 1., 0.], [1., 1., 1.], [1., 0., 1.], [1., 0., 0.]],
        light: 0.82,
    },
    Face {
        normal: IVec3::NEG_X,
        corners: [[0., 1., 1.], [0., 1., 0.], [0., 0., 0.], [0., 0., 1.]],
        light: 0.74,
    },
    Face {
        normal: IVec3::Z,
        corners: [[1., 1., 1.], [0., 1., 1.], [0., 0., 1.], [1., 0., 1.]],
        light: 0.72,
    },
    Face {
        normal: IVec3::NEG_Z,
        corners: [[0., 1., 0.], [1., 1., 0.], [1., 0., 0.], [0., 0., 0.]],
        light: 0.89,
    },
];

pub fn draw_inventory_block(atlas: &Texture2D, block: Block, origin: Vec2, scale: f32) {
    let block = block.item();
    let rotation =
        Mat4::from_rotation_x(30_f32.to_radians()) * Mat4::from_rotation_y(225_f32.to_radians());
    let (offset, model_scale) = if block == Block::ShelfMushroom {
        (vec2(3.25, 3.0), 1.0)
    } else {
        (Vec2::ZERO, 0.625)
    };
    let center = (origin + Vec2::splat(8.0) + offset) * scale;
    let texture_size = vec2(atlas.width(), atlas.height());
    let lights = [
        vec3(0.2, 1.0, 1.0).normalize(),
        vec3(-0.2, 1.0, 0.0).normalize(),
    ];
    let button = block.button_state();
    let plate = block.plate_state();
    let mut faces = [([Vertex::new2(Vec3::ZERO, Vec2::ZERO, WHITE); 4], 0.0); 15];
    let mut count = 0;
    let compost = block
        .compost_level()
        .map(|level| composter_boxes(IVec3::ZERO, level));
    for part in 0..if block == Block::Chest {
        CHEST_MODEL.len()
    } else if let Some(boxes) = &compost {
        boxes.len()
    } else if block == Block::ShelfMushroom || block.lever_state().is_some() {
        2
    } else {
        1
    } {
        let lever = block.lever_state().map(|lever| lever_part(lever, part));
        let (min, max) = if let Some(plate) = plate {
            let (min, max) = plate.outline(IVec3::ZERO);
            (min * 16., max * 16.)
        } else if button.is_some() {
            (vec3(5., 6., 6.), vec3(11., 10., 10.))
        } else if block == Block::Chest {
            let (min, max, _) = CHEST_MODEL[part];
            (min, max)
        } else if let Some(boxes) = &compost {
            let (min, max) = boxes[part];
            (min * 16., max * 16.)
        } else if let Some((min, max)) = block.slab_outline(IVec3::ZERO) {
            (min * 16., max * 16.)
        } else if block == Block::ShelfMushroom {
            shelf::BOXES[part]
        } else if let Some((min, max, _)) = lever {
            (min, max)
        } else {
            (Vec3::ZERO, Vec3::splat(16.0))
        };
        for (index, face) in FACES.iter().enumerate() {
            let normal = lever.map_or(face.normal.as_vec3(), |(_, _, tilt)| {
                tilt.transform_vector3(face.normal.as_vec3())
            });
            let normal = rotation.transform_vector3(normal);
            if normal.z <= 0.0 {
                continue;
            }
            let (tile, [left, top, right, bottom]) = if block == Block::ShelfMushroom {
                (
                    textures::SHELF_MODEL_TILE,
                    SHELF_UVS[part][index].map(|v| v / 16.0),
                )
            } else if block == Block::Chest {
                (
                    textures::CHEST_TILE,
                    CHEST_MODEL[part].2[index].map(|v| v / 64.),
                )
            } else if let Some(observer) = block.observer_state() {
                (observer_face(observer, face).0, [0., 0., 1., 1.])
            } else if let Some(state) = block.ejector_state() {
                (ejector_face_tile(state, face.normal), [0., 0., 1., 1.])
            } else if let Some(piston) = block.piston_state() {
                let (tile, uv, _) = piston_base_face(piston, face.normal);
                (tile, uv.map(|value| value / 16.))
            } else if plate.is_some() {
                (block.tile(0), plate_uv(face.normal, false).map(|v| v / 16.))
            } else if button.is_some() {
                (
                    block.tile(0),
                    button_uv(face.normal, 4., false).map(|v| v / 16.),
                )
            } else if lever.is_some() {
                lever_uv(part, index)
            } else {
                let uv = if face.normal.y == 0 {
                    [1.0, 0.0, 0.0, 1.0]
                } else {
                    [0.0, 0.0, 1.0, 1.0]
                };
                (face_tile(block, face), uv)
            };
            let tile = tile_rect(tile);
            let shade = if block == Block::ShelfMushroom {
                255
            } else {
                directional_tint(normal, lights)
            };
            let mut depth = 0.0;
            let mut uv = [
                vec2(left, top),
                vec2(right, top),
                vec2(right, bottom),
                vec2(left, bottom),
            ];
            if let Some(observer) = block.observer_state() {
                uv = observer_face(observer, face).1.map(|index| uv[index]);
            } else if let Some(piston) = block.piston_state() {
                uv.rotate_right(piston_base_face(piston, face.normal).2);
            }
            let vertices = std::array::from_fn(|corner| {
                let mut point = min + (max - min) * Vec3::from_array(face.corners[corner]);
                if let Some((_, _, tilt)) = lever {
                    point = tilt.transform_point3(point);
                }
                let point = rotation.transform_vector3(point - Vec3::splat(8.0));
                depth += point.z;
                let screen = center + vec2(point.x, -point.y) * (model_scale * scale);
                let uv = (vec2(tile.x, tile.y)
                    + Vec2::splat(0.01)
                    + uv[corner] * vec2(tile.w - 0.02, tile.h - 0.02))
                    / texture_size;
                Vertex::new2(
                    screen.extend(0.0),
                    uv,
                    Color::from_rgba(shade, shade, shade, 255),
                )
            });
            faces[count] = (vertices, depth);
            count += 1;
        }
    }
    // Draw far-to-near to composite cutouts and glass over the slot background.
    faces[..count].sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
    let gl = unsafe { get_internal_gl() }.quad_gl;
    gl.texture(Some(atlas));
    gl.draw_mode(DrawMode::Triangles);
    for (vertices, _) in &faces[..count] {
        gl.geometry(vertices, &[0, 1, 2, 0, 2, 3]);
    }
}

pub struct Renderer {
    pub atlas: Texture2D,
    hand_skin: Texture2D,
    hand_buffers: Option<(BufferId, BufferId)>,
    hand_vertices: Vec<TerrainVertex>,
    generated_items: [GeneratedItem; GENERATED_ITEMS.len()],
    hand_quad_capacity: usize,
    avatar_buffers: Option<(BufferId, BufferId)>,
    avatar_vertices: Vec<TerrainVertex>,
    cow_skin: Texture2D,
    calf_skin: Texture2D,
    cow_vertices: Vec<TerrainVertex>,
    cow_adult_indices: i32,
    cow_buffers: Option<(BufferId, BufferId)>,
    spider_skin: Texture2D,
    spider_vertices: Vec<TerrainVertex>,
    spider_buffers: Option<(BufferId, BufferId)>,
    blaze_skin: Texture2D,
    blaze_vertices: Vec<TerrainVertex>,
    blaze_buffers: Option<(BufferId, BufferId)>,
    inventory_avatar: macroquad::models::Mesh,
    inventory_avatar_faces: Vec<usize>,
    water_bucket: Option<Texture2D>,
    tile_uvs: Vec<[Vec2; 4]>,
    shader: ShaderId,
    solid: Pipeline,
    blended: Pipeline,
    opengl: bool,
    chunks: BTreeMap<(i32, i32), CachedChunk>,
    particle_vertices: Vec<TerrainVertex>,
    particle_buffers: Option<(BufferId, BufferId)>,
    piston_vertices: [Vec<TerrainVertex>; 2],
    piston_buffers: [Option<(BufferId, BufferId)>; 2],
    draw_distance: f32,
    foliage_motion: f32,
    log_updates: bool,
}

struct CachedChunk {
    revision: u64,
    solid: Vec<MeshBuffers>,
    blended: Vec<MeshBuffers>,
}

struct MeshBuffers {
    vertices: BufferId,
    indices: BufferId,
    index_count: i32,
    bytes: usize,
}

impl MeshBuffers {
    fn upload(graphics: &mut dyn RenderingBackend, mesh: Mesh) -> Self {
        Self {
            vertices: graphics.new_buffer(
                BufferType::VertexBuffer,
                BufferUsage::Immutable,
                BufferSource::slice(&mesh.vertices),
            ),
            indices: graphics.new_buffer(
                BufferType::IndexBuffer,
                BufferUsage::Immutable,
                BufferSource::slice(&mesh.indices),
            ),
            index_count: mesh.indices.len() as i32,
            bytes: std::mem::size_of_val(mesh.vertices.as_slice())
                + std::mem::size_of_val(mesh.indices.as_slice()),
        }
    }
}

#[repr(C)]
struct TerrainVertex {
    position: [f32; 3],
    uv: [f32; 2],
    color: [u8; 4],
}

struct ItemFace {
    corners: [Vec3; 4],
    uv: [Vec2; 4],
    normal: Vec3,
}

struct GeneratedItem {
    held: Vec<ItemFace>,
    drinking: Option<Vec<ItemFace>>,
}

#[derive(Default)]
struct Mesh {
    vertices: Vec<TerrainVertex>,
    indices: Vec<u16>,
}

#[derive(Default)]
struct ChunkMeshes {
    solid: Vec<Mesh>,
    blended: Vec<Mesh>,
}

impl Renderer {
    pub fn new() -> Result<Self, String> {
        let atlas_image = textures::atlas()?;
        let generated_items = GENERATED_ITEMS.map(|block| GeneratedItem {
            held: generated_item(&atlas_image, if block == Block::Lava {
                rustcraft::world::LAVA_BUCKET_TILE
            } else {
                block.tile(0)
            }, 0),
            drinking: block.is_potion().then(|| {
                // The default potion sprite contains the cork above the glass neck.
                generated_item(&atlas_image, block.tile(0), POTION_NECK_ROW)
            }),
        });
        let hand_quad_capacity = generated_items
            .iter()
            .map(|item| item.held.len().max(item.drinking.as_ref().map_or(0, Vec::len)))
            .max()
            .unwrap_or_default()
            .max(30);
        let atlas = Texture2D::from_image(&atlas_image);
        atlas.set_filter(FilterMode::Nearest);
        let (skin, bucket) = textures::hand_images();
        let hand_skin = Texture2D::from_image(&skin);
        hand_skin.set_filter(FilterMode::Nearest);
        let water_bucket = bucket.as_ref().map(Texture2D::from_image);
        if let Some(bucket) = &water_bucket {
            bucket.set_filter(FilterMode::Nearest);
        }
        let width = atlas.width();
        let height = atlas.height();
        let tiles =
            (width as usize / textures::TILE_SIZE) * (height as usize / textures::TILE_SIZE);
        let tile_uvs = (0..tiles)
            .map(|index| {
                let tile = tile_rect(index);
                let left = (tile.x + 0.01) / width;
                let right = (tile.x + tile.w - 0.01) / width;
                let top = (tile.y + 0.01) / height;
                let bottom = (tile.y + tile.h - 0.01) / height;
                [
                    vec2(left, top),
                    vec2(right, top),
                    vec2(right, bottom),
                    vec2(left, bottom),
                ]
            })
            .collect();
        // All rendering resources are created and used on the Macroquad window thread.
        let graphics = unsafe { get_internal_gl() }.quad_context;
        let shader =
            terrain_shader(graphics).map_err(|error| format!("terrain shader: {error}"))?;
        let cow_skin = Texture2D::from_image(&textures::cow_skin(false));
        let calf_skin = Texture2D::from_image(&textures::cow_skin(true));
        cow_skin.set_filter(FilterMode::Nearest);
        calf_skin.set_filter(FilterMode::Nearest);
        let spider_skin = Texture2D::from_image(&textures::spider_skin());
        spider_skin.set_filter(FilterMode::Nearest);
        let blaze_skin = Texture2D::from_image(&textures::blaze_skin());
        blaze_skin.set_filter(FilterMode::Nearest);
        Ok(Self {
            atlas,
            inventory_avatar: macroquad::models::Mesh {
                vertices: Vec::new(),
                indices: Vec::new(),
                texture: Some(hand_skin.clone()),
            },
            inventory_avatar_faces: Vec::new(),
            hand_skin,
            hand_buffers: None,
            hand_vertices: Vec::new(),
            generated_items,
            hand_quad_capacity,
            avatar_buffers: None,
            avatar_vertices: Vec::new(),
            cow_skin,
            calf_skin,
            cow_vertices: Vec::new(),
            cow_adult_indices: 0,
            cow_buffers: None,
            spider_skin,
            spider_vertices: Vec::new(),
            spider_buffers: None,
            blaze_skin,
            blaze_vertices: Vec::new(),
            blaze_buffers: None,
            water_bucket,
            tile_uvs,
            shader,
            solid: terrain_pipeline(graphics, shader, false),
            blended: terrain_pipeline(graphics, shader, true),
            opengl: graphics.info().backend == Backend::OpenGl,
            chunks: BTreeMap::new(),
            particle_vertices: Vec::new(),
            particle_buffers: None,
            piston_vertices: Default::default(),
            piston_buffers: [None; 2],
            draw_distance: DEFAULT_DRAW_DISTANCE,
            foliage_motion: 0.,
            log_updates: crate::m0::logging(),
        })
    }

    pub fn draw_inventory_avatar(&mut self, bounds: Rect, mouse: Vec2) {
        let center = bounds.center();
        let offset = (mouse - center) / bounds.h.max(1.);
        let look_yaw = -(offset.x * 1.6).atan() * 0.66;
        let body_yaw = look_yaw * 0.45;
        let head_pitch = -(offset.y * 1.6).atan() * 0.29;
        self.avatar_vertices.clear();
        append_avatar(
            &mut self.avatar_vertices,
            Vec3::ZERO,
            body_yaw,
            vec2(look_yaw - body_yaw, head_pitch),
            0.,
            0.,
            Vec2::ZERO,
            0.,
            [vec3(0.72, 0.62, 0.32).normalize(), vec3(0.18, 0.56, -0.28)],
        );
        // Project the same textured cuboids used for the third-person player.
        // Transparent skin overlays blend over the faces behind them.
        let positions = |index: usize| Vec3::from_array(self.avatar_vertices[index].position);
        self.inventory_avatar_faces.clear();
        self.inventory_avatar_faces
            .extend((0..self.avatar_vertices.len()).step_by(4).filter(|&index| {
                (positions(index + 1) - positions(index))
                    .cross(positions(index + 2) - positions(index))
                    .x
                    > 0.
            }));
        let depth = |index| {
            (0..4)
                .map(|offset| positions(index + offset).x)
                .sum::<f32>()
        };
        self.inventory_avatar_faces
            .sort_by(|&a, &b| depth(a).total_cmp(&depth(b)));
        let mesh = &mut self.inventory_avatar;
        mesh.vertices.clear();
        mesh.indices.clear();
        let scale = bounds.h * 0.84 / AVATAR_HEIGHT;
        for &index in &self.inventory_avatar_faces {
            let base = mesh.vertices.len() as u16;
            mesh.indices
                .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
            mesh.vertices
                .extend(self.avatar_vertices[index..index + 4].iter().map(|vertex| {
                    let [_, y, z] = vertex.position;
                    Vertex {
                        position: vec3(
                            center.x - z * scale,
                            center.y + (AVATAR_HEIGHT * 0.5 - y) * scale,
                            0.,
                        ),
                        uv: Vec2::from_array(vertex.uv),
                        color: vertex.color,
                        normal: Vec4::ZERO,
                    }
                }));
        }
        draw_mesh(mesh);
    }

    pub fn draw_first_person_item(
        &mut self,
        block: Block,
        swing: f32,
        view_forward: Vec3,
        eating: Option<f32>,
    ) {
        use std::f32::consts::{PI, TAU};

        let sweep = (swing.sqrt() * PI).sin();
        let roll = (swing * swing * PI).sin();
        let lift = (swing.sqrt() * TAU).sin();
        let forward = (swing * PI).sin();
        let empty = block == Block::Air;
        let bucket = self.water_bucket.as_ref().filter(|_| block == Block::Water);
        let right = view_forward.cross(Vec3::Y).normalize();
        let up = right.cross(view_forward);
        let light = vec3(0.2, 1.0, -0.7).normalize();
        // Project the Overworld's two directional lights into camera space.
        let lights = [light, vec3(-light.x, light.y, -light.z)]
            .map(|light| vec3(light.dot(right), light.dot(up), -light.dot(view_forward)));
        let texture = if empty {
            &self.hand_skin
        } else {
            bucket.unwrap_or(&self.atlas)
        };
        self.hand_vertices.clear();
        if empty {
            // Transform the model around the right shoulder in camera space.
            let pose = Mat4::from_translation(vec3(
                0.64000005 - 0.3 * sweep,
                -0.6 + 0.4 * lift,
                -0.72 - 0.4 * forward,
            )) * Mat4::from_rotation_y((45.0 + 70.0 * sweep).to_radians())
                * Mat4::from_rotation_z((-20.0 * roll).to_radians())
                * Mat4::from_translation(vec3(-1.0, 3.6, 3.5))
                * Mat4::from_rotation_z(120_f32.to_radians())
                * Mat4::from_rotation_x(200_f32.to_radians())
                * Mat4::from_rotation_y(-135_f32.to_radians())
                * Mat4::from_translation(vec3(5.6, 0.0, 0.0))
                * Mat4::from_translation(vec3(-5.0 / 16.0, 2.0 / 16.0, 0.0))
                * Mat4::from_rotation_z(0.1);
            append_arm_layer(&mut self.hand_vertices, pose, 0.0, 16.0, lights);
            append_arm_layer(&mut self.hand_vertices, pose, 0.25, 32.0, lights);
        } else if let Some(item) = GENERATED_ITEMS
            .iter()
            .position(|&item| item == block.item())
        {
            let drink = eating.filter(|_| block.is_drink());
            let bite = eating.filter(|_| !block.is_drink()).map_or(Vec3::ZERO, |progress| {
                let raise = (progress * 5.).min(1.);
                let bob = ((progress * 8. * PI).sin()).abs() * 0.035;
                vec3(-0.26 * raise, (0.26 + bob) * raise, 0.14 * raise)
            });
            let held_pose = Mat4::from_translation(
                bite + vec3(
                    0.56 - 0.4 * sweep,
                    -0.52 + 0.2 * lift,
                    -0.72 - 0.2 * forward,
                ),
            ) * Mat4::from_rotation_y((-20.0 * roll).to_radians())
                * Mat4::from_rotation_z((-20.0 * sweep).to_radians())
                * Mat4::from_rotation_x((-80.0 * sweep).to_radians())
                * Mat4::from_translation(vec3(1.13, 3.2, 1.13) / 16.)
                * Mat4::from_rotation_y(-90_f32.to_radians())
                * Mat4::from_rotation_z(25_f32.to_radians())
                * Mat4::from_scale(Vec3::splat(0.68));
            let pose = drink.map_or(held_pose, |progress| {
                let raise = (progress * 5.).clamp(0., 1.);
                let raise = raise * raise * (3. - 2. * raise);
                let wobble = (progress * 6. * PI).sin();
                let (mouth, neck, toward_mouth, drinking_scale) = if block.is_potion() {
                    (
                        vec3(0.21, -0.215, -0.52),
                        vec3(0., 0.5 - POTION_NECK_ROW as f32 / textures::TILE_SIZE as f32, 0.),
                        vec3(-0.38, 0.81, 0.43 + wobble * 0.035),
                        0.42,
                    )
                } else {
                    (vec3(0.045, -0.17, -0.34), vec3(0., 0.31, 0.),
                     vec3(-0.9, -0.19 - wobble * 0.045, 0.39), 0.47)
                };
                let toward_mouth = toward_mouth.normalize();
                let side = toward_mouth.cross(Vec3::Z).normalize();
                let rotation = Quat::from_mat3(&Mat3::from_cols(side, toward_mouth, side.cross(toward_mouth)));
                let (scale, resting_rotation, _) = held_pose.to_scale_rotation_translation();
                let scale = scale.lerp(Vec3::splat(drinking_scale), raise);
                let rotation = resting_rotation.slerp(rotation, raise);
                let grip = held_pose.transform_point3(neck).lerp(mouth, raise);
                Mat4::from_scale_rotation_translation(scale, rotation, grip - rotation * (neck * scale))
            });
            let item = &self.generated_items[item];
            let faces = if drink.is_some() {
                item.drinking.as_deref().unwrap_or(&item.held)
            } else {
                &item.held
            };
            append_item_faces(&mut self.hand_vertices, faces, pose, lights);
        } else {
            let pose = Mat4::from_translation(vec3(
                0.56 - 0.4 * sweep,
                -0.52 + 0.2 * lift,
                -0.72 - 0.2 * forward,
            )) * Mat4::from_rotation_y((45.0 - 20.0 * roll).to_radians())
                * Mat4::from_rotation_z((-20.0 * sweep).to_radians())
                * Mat4::from_rotation_x((-80.0 * sweep).to_radians());
            if block == Block::Chest {
                let tile = self.tile_uvs[textures::CHEST_TILE];
                for (min, max, uv) in CHEST_MODEL {
                    for (face, uv) in FACES.iter().zip(uv) {
                        let corners = model_face(face, min, max, |p| {
                            pose.transform_point3((p / 16. - Vec3::splat(0.5)) * 0.4)
                        });
                        let uv = model_uv(tile, uv.map(|v| v / 4.));
                        let tint =
                            directional_tint(pose.transform_vector3(face.normal.as_vec3()), lights);
                        for (position, uv) in corners.into_iter().zip(uv) {
                            self.hand_vertices.push(TerrainVertex {
                                position: position.to_array(),
                                uv: uv.to_array(),
                                color: [tint, tint, tint, 255],
                            });
                        }
                    }
                }
            } else if block.compost_level().is_some() || block.slab_outline(IVec3::ZERO).is_some() {
                let boxes = block
                    .compost_level()
                    .map(|level| composter_boxes(IVec3::ZERO, level));
                let bounds = block.slab_outline(IVec3::ZERO);
                for (min, max) in boxes.into_iter().flatten().chain(bounds) {
                    for face in &FACES {
                        let corners = model_face(face, min, max, |p| {
                            pose.transform_point3((p - Vec3::splat(0.5)) * 0.4)
                        });
                        let color =
                            directional_tint(pose.transform_vector3(face.normal.as_vec3()), lights);
                        for (position, uv) in
                            corners
                                .into_iter()
                                .zip(face_uv(&self.tile_uvs, block, face))
                        {
                            self.hand_vertices.push(TerrainVertex {
                                position: position.to_array(),
                                uv: uv.to_array(),
                                color: [color, color, color, 255],
                            });
                        }
                    }
                }
            } else if block.button_state().is_some() || block.plate_state().is_some() {
                let tile = self.tile_uvs[block.tile(0)];
                let plate = block.plate_state();
                let (min, max, pose) = if let Some(plate) = plate {
                    let (min, max) = plate.outline(IVec3::ZERO);
                    let pose = pose
                        * Mat4::from_translation(Vec3::Y * (4.2 / 16.))
                        * Mat4::from_scale(Vec3::splat(0.4));
                    (min * 16., max * 16., pose)
                } else {
                    (vec3(5., 6., 6.), vec3(11., 10., 10.), pose)
                };
                for face in &FACES {
                    let corners = model_face(face, min, max, |p| {
                        pose.transform_point3(p / 16. - Vec3::splat(0.5))
                    });
                    let uv = if let Some(plate) = plate {
                        plate_uv(face.normal, plate.power != 0)
                    } else {
                        button_uv(face.normal, 4., false)
                    };
                    let uv = model_uv(tile, uv);
                    let tint =
                        directional_tint(pose.transform_vector3(face.normal.as_vec3()), lights);
                    for (position, uv) in corners.into_iter().zip(uv) {
                        self.hand_vertices.push(TerrainVertex {
                            position: position.to_array(),
                            uv: uv.to_array(),
                            color: [tint, tint, tint, 255],
                        });
                    }
                }
            } else {
                let flat = bucket.is_some() || block.plant();
                for face in &FACES {
                    if flat && face.normal != IVec3::Z {
                        continue;
                    }
                    let mut uv = if bucket.is_some() {
                        [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y]
                    } else {
                        face_uv(&self.tile_uvs, block, face)
                    };
                    let tint = if flat {
                        (255.0 * face.light) as u8
                    } else {
                        // Reorder atlas corners to match the Java item model's face UVs.
                        match face.normal.y {
                            1 => {}
                            -1 if block.observer_state().is_none()
                                && block.piston_state().is_none() =>
                            {
                                uv.rotate_right(1)
                            }
                            _ if block.observer_state().is_none() => {
                                uv = [uv[1], uv[0], uv[3], uv[2]]
                            }
                            _ => {}
                        }
                        directional_tint(pose.transform_vector3(face.normal.as_vec3()), lights)
                    };
                    for (corner, uv) in face.corners.into_iter().zip(uv) {
                        let position = pose
                            .transform_point3((Vec3::from_array(corner) - Vec3::splat(0.5)) * 0.4);
                        self.hand_vertices.push(TerrainVertex {
                            position: position.to_array(),
                            uv: uv.to_array(),
                            color: [tint, tint, tint, 255],
                        });
                    }
                }
            }
        }

        let mut context = unsafe { get_internal_gl() };
        context.flush();
        let graphics = context.quad_context;
        let (vertices, indices) = *self
            .hand_buffers
            .get_or_insert_with(|| quad_buffers(graphics, self.hand_quad_capacity));
        graphics.buffer_update(vertices, BufferSource::slice(&self.hand_vertices));
        let projection = Mat4::perspective_rh_gl(
            70_f32.to_radians(),
            screen_width() / screen_height(),
            0.05,
            16.0,
        );
        let uniforms = TerrainUniforms {
            projection: projection.to_cols_array(),
            eye: [0.0; 3],
            submerged: 0.0,
            draw_distance: self.draw_distance,
            water_time: 0.,
            water_atlas: water_atlas_uniform(),
            wind: [0.; 2],
            portal_atlas: [textures::PORTAL_FRAMES as f32, textures::FIRE_FRAMES as f32],
        };
        graphics.begin_default_pass(PassAction::Nothing);
        graphics.apply_pipeline(&self.solid);
        graphics.clear(None, Some(1.0), None);
        graphics.apply_uniforms(UniformsSource::table(&uniforms));
        graphics.apply_bindings_from_slice(&[vertices], indices, &[texture.raw_miniquad_id()]);
        graphics.draw(0, (self.hand_vertices.len() / 4 * 6) as i32, 1);
        graphics.end_render_pass();
    }

    pub fn set_draw_distance(&mut self, distance: f32) {
        self.draw_distance = distance;
    }

    pub fn data_radius(&self) -> f32 {
        self.draw_distance + CHUNK_RADIUS + CHUNK as f32
    }

    pub fn sync(&mut self, world: &World, eye: Vec3) {
        let (mut built, mut rebuilt, mut evicted) = (0, 0, 0);
        let (mut uploaded_bytes, mut released_bytes) = (0, 0);
        let (mut mesh_time, mut upload_time) = (Duration::ZERO, Duration::ZERO);
        let mesh_radius_squared = (self.draw_distance + CHUNK_RADIUS).powi(2);
        let retain_radius_squared = self.data_radius().powi(2);
        let distance = |(x, z)| (chunk_center(x, z) - eye.xz()).length_squared();
        for (_, chunk) in self
            .chunks
            .extract_if(.., |&key, _| distance(key) > retain_radius_squared)
        {
            released_bytes += release_buffers(chunk);
            evicted += 1;
        }
        let mut dirty = Vec::new();
        for (x, z) in world.resident_columns() {
            let distance = distance((x, z));
            if distance <= mesh_radius_squared
                && let Some(revision) = world.neighborhood_revision(x, z)
            {
                match self.chunks.get(&(x, z)) {
                    Some(chunk) if chunk.revision == revision => {}
                    Some(_) => dirty.push((false, distance, x, z, revision)),
                    None => dirty.push((true, distance, x, z, revision)),
                }
            }
        }
        dirty.sort_unstable_by(|a, b| {
            a.0.cmp(&b.0)
                .then(a.1.total_cmp(&b.1))
                .then((a.2, a.3).cmp(&(b.2, b.3)))
        });
        for (new, _, x, z, revision) in dirty.into_iter().take(BUILDS_PER_FRAME) {
            built += usize::from(new);
            rebuilt += usize::from(!new);
            let started = self.log_updates.then(Instant::now);
            let meshes = mesh_chunk(world, &self.tile_uvs, x, z);
            if let Some(started) = started {
                mesh_time += started.elapsed();
            }
            let uploading = self.log_updates.then(Instant::now);
            let graphics = unsafe { get_internal_gl() }.quad_context;
            let chunk = CachedChunk {
                revision,
                solid: meshes
                    .solid
                    .into_iter()
                    .map(|mesh| MeshBuffers::upload(graphics, mesh))
                    .collect(),
                blended: meshes
                    .blended
                    .into_iter()
                    .map(|mesh| MeshBuffers::upload(graphics, mesh))
                    .collect(),
            };
            uploaded_bytes += chunk
                .solid
                .iter()
                .chain(&chunk.blended)
                .map(|mesh| mesh.bytes)
                .sum::<usize>();
            if let Some(previous) = self.chunks.insert((x, z), chunk) {
                released_bytes += release_buffers(previous);
            }
            if let Some(uploading) = uploading {
                upload_time += uploading.elapsed();
            }
        }
        if self.log_updates && built + rebuilt + evicted > 0 {
            let resident = self.chunks.len();
            eprintln!(
                "mesh_cache built={built} rebuilt={rebuilt} evicted={evicted} resident={resident} uploaded_bytes={uploaded_bytes} released_bytes={released_bytes} mesh_us={} upload_us={}",
                mesh_time.as_micros(),
                upload_time.as_micros()
            );
        }
    }

    pub fn set_foliage_motion(&mut self, quality: crate::options::Quality) {
        self.foliage_motion = match quality {
            crate::options::Quality::Off => 0.,
            crate::options::Quality::Balanced => 0.038,
            crate::options::Quality::High => 0.072,
        };
    }

    pub fn draw(
        &mut self,
        world: &World,
        eye: Vec3,
        direction: Vec3,
        underwater: bool,
        simulation: &Simulation,
        avatar: Option<(&Player, Block)>,
    ) {
        self.cow_vertices.clear();
        let draw_distance_squared = self.draw_distance.powi(2);
        let visible = world.cows().iter().copied().filter(|cow| {
            Vec3::from_array(cow.feet).distance_squared(eye) < draw_distance_squared
        }).take(VISIBLE_COWS);
        for cow in visible.clone().filter(|cow| !cow.is_baby()) {
            append_cow(&mut self.cow_vertices, cow);
        }
        self.cow_adult_indices = (self.cow_vertices.len() / 4 * 6) as i32;
        for cow in visible.filter(|cow| cow.is_baby()) {
            append_calf(&mut self.cow_vertices, cow);
        }
        self.spider_vertices.clear();
        for &spider in world.spiders().iter().filter(|spider| {
            Vec3::from_array(spider.feet).distance_squared(eye) < draw_distance_squared
        }).take(VISIBLE_SPIDERS) {
            append_spider(&mut self.spider_vertices, spider);
        }
        self.blaze_vertices.clear();
        for &blaze in world.blazes().iter().filter(|blaze| {
            Vec3::from_array(blaze.feet).distance_squared(eye) < draw_distance_squared
        }) {
            append_blaze(&mut self.blaze_vertices, blaze, get_time() as f32);
        }
        for fireball in world.blaze_fireballs().iter().filter(|fireball| {
            Vec3::from_array(fireball.position).distance_squared(eye) < draw_distance_squared
        }) {
            let pose = Mat4::from_translation(Vec3::from_array(fireball.position));
            append_skin_box(&mut self.blaze_vertices, pose, Vec3::splat(-1.5), Vec3::splat(3.),
                vec2(0., 16.), 0., [Vec3::Y, Vec3::X]);
        }
        self.avatar_vertices.clear();
        self.hand_vertices.clear();
        if let Some((player, held)) = avatar {
            let feet = simulation.avatar_feet(player);
            let light = vec3(0.2, 1.0, -0.7).normalize();
            let lights = [light, vec3(-light.x, light.y, -light.z)];
            let raise = if held.is_potion() {
                let amount = (simulation.drink_progress(held).unwrap_or(0.) * 5.).clamp(0., 1.);
                amount * amount * (3. - 2. * amount)
            } else {
                0.
            };
            let [head, hand] = append_avatar(
                &mut self.avatar_vertices,
                feet,
                player.yaw,
                vec2(0., player.pitch),
                simulation.limb_swing(),
                simulation.attack_swing(),
                simulation.posture_blend(player),
                raise,
                lights,
            );
            if (held.is_potion() || held == Block::GlassBottle)
                && let Some(item) = GENERATED_ITEMS.iter().position(|&item| item == held)
            {
                let pose = avatar_drink_item(head, hand, raise);
                append_item_faces(&mut self.hand_vertices, &self.generated_items[item].held, pose, lights);
            }
        }
        self.particle_vertices.clear();
        let particles = simulation.break_particles();
        if particles.len() > 0 {
            let right = direction.cross(Vec3::Y).normalize_or_zero();
            let up = right.cross(direction).normalize_or_zero();
            let range_squared = self.draw_distance.powi(2);
            for (position, particle) in particles {
                if position.distance_squared(eye) > range_squared {
                    continue;
                }
                let material = if particle.block == Block::Grass {
                    Block::Soil
                } else {
                    particle.block
                };
                let (tile, fraction, color) =
                    if particle.is_growth && material == Block::LitRedstoneOre {
                        (textures::REDSTONE_SPARK_TILE, 1., [255, 36, 24, 255])
                    } else if particle.is_growth {
                        (textures::GROWTH_PARTICLE_TILE, 1., [126, 255, 95, 255])
                    } else {
                        (material.tile(0), 0.25, [153, 153, 153, 255])
                    };
                let uv = self.tile_uvs[tile];
                let span = uv[2] - uv[0];
                let start = uv[0] + span * particle.sample;
                let half_size = particle.half_size;
                for corner in [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y] {
                    let offset =
                        (right * (2.0 * corner.x - 1.0) + up * (1.0 - 2.0 * corner.y)) * half_size;
                    self.particle_vertices.push(TerrainVertex {
                        position: (position + offset).to_array(),
                        uv: (start + span * corner * fraction).to_array(),
                        color,
                    });
                }
            }
        }
        let quad_limit = (self.particle_vertices.len() / 4 + MAX_DROP_QUADS) * 4;
        let range_squared = self.draw_distance.powi(2);
        for arrow in world.arrows() {
            let position = Vec3::from_array(arrow.position);
            if position.distance_squared(eye) > range_squared {
                continue;
            }
            if self.particle_vertices.len() + 8 > quad_limit {
                break;
            }
            let axis = Vec3::from_array(arrow.direction);
            let reference = if axis.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
            let side = axis.cross(reference).normalize();
            let up = side.cross(axis);
            let uv = model_uv(
                self.tile_uvs[textures::ARROW_ENTITY_TILE],
                [0., 0., 16., 2.5],
            );
            for lateral in [side, up] {
                let tail = position - axis * 0.45;
                let tip = position + axis * 0.11;
                let width = lateral * 0.065;
                append_dynamic_face(
                    &mut self.particle_vertices,
                    [tail + width, tip + width, tip - width, tail - width],
                    uv,
                    1.0,
                );
            }
        }
        if !world.experience_orbs().is_empty() {
            let right = direction.cross(Vec3::Y).normalize_or_zero();
            let up = right.cross(direction).normalize_or_zero();
            let uv = self.tile_uvs[textures::EXPERIENCE_ORB_TILE];
            for orb in world.experience_orbs() {
                if self.particle_vertices.len() >= quad_limit {
                    break;
                }
                let center = Vec3::from_array(orb.position);
                if center.distance_squared(eye) <= range_squared {
                    append_dynamic_face(
                        &mut self.particle_vertices,
                        [-right + up, right + up, right - up, -right - up]
                            .map(|offset| center + offset * 0.25),
                        uv,
                        1.,
                    );
                }
            }
        }
        if !world.snowballs().is_empty() {
            let right = direction.cross(Vec3::Y).normalize_or_zero();
            let up = right.cross(direction).normalize_or_zero();
            let uv = self.tile_uvs[Block::Snowball.tile(0)];
            for snowball in world.snowballs() {
                if self.particle_vertices.len() >= quad_limit {
                    break;
                }
                let center = Vec3::from_array(snowball.position) + Vec3::Y * 0.125;
                if center.distance_squared(eye) > range_squared {
                    continue;
                }
                append_dynamic_face(
                    &mut self.particle_vertices,
                    [(-right + up), (right + up), (right - up), (-right - up)]
                        .map(|offset| center + offset * 0.125),
                    uv,
                    1.,
                );
            }
        }
        for drop in world.dropped_items() {
            if self.particle_vertices.len() >= quad_limit {
                break;
            }
            let origin = Vec3::from_array(drop.position);
            if origin.distance_squared(eye) > range_squared {
                continue;
            }
            let age = f32::from(drop.age);
            let item = drop.stack.item;
            let spin = Mat4::from_rotation_y(age * 0.05);
            let bob = Vec3::Y * ((age * 0.16).sin() * 0.065 + 0.05);
            let point = |p: Vec3| origin + bob + spin.transform_vector3(p) * 0.25;
            let mut append = |corners: [Vec3; 4], uv: [Vec2; 4], brightness: f32| {
                let light = (brightness * 255.) as u8;
                for (p, uv) in corners.into_iter().zip(uv) {
                    self.particle_vertices.push(TerrainVertex {
                        position: point(p).to_array(),
                        uv: uv.to_array(),
                        color: [light, light, light, 255],
                    });
                }
            };
            if let Some(index) = GENERATED_ITEMS.iter().position(|&block| block == item) {
                for face in &self.generated_items[index].held {
                    append(face.corners, face.uv, 0.9);
                }
            } else if item == Block::Chest {
                for (min, max, uv) in CHEST_MODEL {
                    for (face, uv) in FACES.iter().zip(uv) {
                        append(
                            model_face(face, min, max, |p| p / 16. - Vec3::splat(0.5)),
                            model_uv(self.tile_uvs[textures::CHEST_TILE], uv.map(|v| v / 4.)),
                            face.light,
                        );
                    }
                }
            } else if let Some(plate) = item.plate_state() {
                let (min, max) = plate.outline(IVec3::ZERO);
                let tile = self.tile_uvs[item.tile(0)];
                for face in &FACES {
                    append(
                        model_face(face, min, max, |p| p - Vec3::splat(0.5) + Vec3::Y * 0.75),
                        model_uv(tile, plate_uv(face.normal, plate.power != 0)),
                        face.light,
                    );
                }
            } else if item.plant() || item == Block::Water {
                append(
                    [
                        vec3(0.5, 0.5, 0.),
                        vec3(-0.5, 0.5, 0.),
                        vec3(-0.5, -0.5, 0.),
                        vec3(0.5, -0.5, 0.),
                    ],
                    self.tile_uvs[if item == Block::Water {
                        textures::BUCKET_TILE
                    } else {
                        item.tile(0)
                    }],
                    0.9,
                );
            } else {
                for face in &FACES {
                    append(
                        face.corners
                            .map(|vertex| Vec3::from_array(vertex) - Vec3::splat(0.5)),
                        face_uv(&self.tile_uvs, item, face),
                        face.light,
                    );
                }
            }
            if self.particle_vertices.len() >= quad_limit {
                self.particle_vertices.truncate(quad_limit);
                break;
            }
        }
        self.piston_vertices.iter_mut().for_each(Vec::clear);
        let draw_distance_squared = self.draw_distance.powi(2);
        for motion in world.piston_motions() {
            let origin = IVec3::from_array(motion.base).as_vec3();
            if origin.distance_squared(eye) > draw_distance_squared || motion.cells.is_empty() {
                continue;
            }
            let Some(state) = motion.state() else {
                continue;
            };
            let progress = (2. - f32::from(motion.remaining) + simulation.tick_fraction()) * 0.5;
            for &(point, block) in &motion.cells {
                let direction = state.facing.as_vec3();
                let offset = if !motion.extending && point == motion.base {
                    Vec3::ZERO
                } else {
                    direction * (1. - progress) * if motion.extending { -1. } else { 1. }
                };
                let origin = IVec3::from_array(point).as_vec3() + offset;
                let translucent = block == Block::Glass || block.piston_adhesive();
                let vertices = &mut self.piston_vertices[usize::from(translucent)];
                if vertices.len() / 4 + 18 > MAX_PISTON_QUADS {
                    continue;
                }
                let mut append = |corners, uv, light| {
                    append_dynamic_face(vertices, corners, uv, light);
                };
                if !motion.extending && point == motion.base {
                    let extended = PistonState {
                        extended: true,
                        ..state
                    };
                    piston_model(&self.tile_uvs, origin, extended, false, &mut append);
                    piston_model(
                        &self.tile_uvs,
                        origin + direction * (1. - progress),
                        state,
                        true,
                        &mut append,
                    );
                } else if let Some(piston) = block.piston_head().or_else(|| block.piston_state()) {
                    piston_model(
                        &self.tile_uvs,
                        origin,
                        piston,
                        block.piston_head().is_some(),
                        &mut append,
                    );
                } else if block.piston_adhesive() {
                    adhesive_model(&self.tile_uvs, block, origin, |_| true, append);
                } else {
                    for face in &FACES {
                        append(
                            face.corners.map(|p| origin + Vec3::from_array(p)),
                            face_uv(&self.tile_uvs, block, face),
                            face.light,
                        );
                    }
                }
            }
        }
        let mut visible = Vec::with_capacity(64);
        let forward = direction.xz().normalize_or_zero();
        for (&(x, z), chunk) in &self.chunks {
            let offset = chunk_center(x, z) - eye.xz();
            if offset.length_squared() <= (self.draw_distance + CHUNK_RADIUS).powi(2)
                && offset.dot(forward) > -CHUNK_RADIUS
            {
                visible.push((chunk, offset.length_squared()));
            }
        }
        visible.sort_unstable_by(|a, b| a.1.total_cmp(&b.1));

        let texture = self.atlas.raw_miniquad_id();
        let mut context = unsafe { get_internal_gl() };
        context.flush();
        let uniforms = TerrainUniforms {
            projection: context.quad_gl.get_projection_matrix().to_cols_array(),
            eye: eye.to_array(),
            submerged: if underwater {
                1.0
            } else if world.dimension() == rustcraft::world::Dimension::Nether {
                2.0
            } else {
                0.0
            },
            draw_distance: self.draw_distance,
            water_time: (get_time() % (textures::WATER_FRAMES as f64 / 10.)) as f32,
            water_atlas: water_atlas_uniform(),
            wind: [get_time() as f32, self.foliage_motion],
            portal_atlas: [textures::PORTAL_FRAMES as f32, textures::FIRE_FRAMES as f32],
        };
        let graphics = context.quad_context;
        let particles = if self.particle_vertices.is_empty() {
            None
        } else {
            let (vertices, indices) = *self.particle_buffers.get_or_insert_with(|| {
                quad_buffers(graphics, MAX_BREAK_PARTICLES + MAX_DROP_QUADS)
            });
            graphics.buffer_update(vertices, BufferSource::slice(&self.particle_vertices));
            Some((
                vertices,
                indices,
                (self.particle_vertices.len() / 4 * 6) as i32,
            ))
        };
        let piston_draws = std::array::from_fn::<_, 2, _>(|layer| {
            let data = &self.piston_vertices[layer];
            if data.is_empty() {
                return None;
            }
            let (vertices, indices) = *self.piston_buffers[layer]
                .get_or_insert_with(|| quad_buffers(graphics, MAX_PISTON_QUADS));
            graphics.buffer_update(vertices, BufferSource::slice(data));
            Some((vertices, indices, (data.len() / 4 * 6) as i32))
        });
        graphics.begin_default_pass(PassAction::Nothing);
        graphics.apply_pipeline(&self.solid);
        graphics.apply_uniforms(UniformsSource::table(&uniforms));
        for mesh in visible.iter().flat_map(|(chunk, _)| &chunk.solid) {
            graphics.apply_bindings_from_slice(&[mesh.vertices], mesh.indices, &[texture]);
            graphics.draw(0, mesh.index_count, 1);
        }
        if let Some((vertices, indices, index_count)) = particles {
            graphics.apply_bindings_from_slice(&[vertices], indices, &[texture]);
            graphics.draw(0, index_count, 1);
        }
        if let Some((vertices, indices, count)) = piston_draws[0] {
            graphics.apply_bindings_from_slice(&[vertices], indices, &[texture]);
            graphics.draw(0, count, 1);
        }
        if !self.avatar_vertices.is_empty() {
            let (vertices, indices) = *self
                .avatar_buffers
                .get_or_insert_with(|| quad_buffers(graphics, 72));
            graphics.buffer_update(vertices, BufferSource::slice(&self.avatar_vertices));
            graphics.apply_bindings_from_slice(
                &[vertices],
                indices,
                &[self.hand_skin.raw_miniquad_id()],
            );
            graphics.draw(0, (self.avatar_vertices.len() / 4 * 6) as i32, 1);
        }
        if !self.hand_vertices.is_empty() {
            let (vertices, indices) = *self.hand_buffers
                .get_or_insert_with(|| quad_buffers(graphics, self.hand_quad_capacity));
            graphics.buffer_update(vertices, BufferSource::slice(&self.hand_vertices));
            graphics.apply_bindings_from_slice(&[vertices], indices, &[texture]);
            graphics.draw(0, (self.hand_vertices.len() / 4 * 6) as i32, 1);
        }
        if !self.cow_vertices.is_empty() {
            let (vertices, indices) = *self.cow_buffers.get_or_insert_with(|| {
                quad_buffers(graphics, VISIBLE_COWS * COW_QUADS)
            });
            graphics.buffer_update(vertices, BufferSource::slice(&self.cow_vertices));
            let adult = self.cow_adult_indices;
            let calf = (self.cow_vertices.len() / 4 * 6) as i32 - adult;
            for (start, count, skin) in [(0, adult, &self.cow_skin), (adult, calf, &self.calf_skin)] {
                if count > 0 {
                    graphics.apply_bindings_from_slice(&[vertices], indices, &[skin.raw_miniquad_id()]);
                    graphics.draw(start, count, 1);
                }
            }
        }
        if !self.spider_vertices.is_empty() {
            let (vertices, indices) = *self.spider_buffers.get_or_insert_with(|| {
                quad_buffers(graphics, VISIBLE_SPIDERS * SPIDER_QUADS)
            });
            graphics.buffer_update(vertices, BufferSource::slice(&self.spider_vertices));
            graphics.apply_bindings_from_slice(&[vertices], indices, &[self.spider_skin.raw_miniquad_id()]);
            graphics.draw(0, (self.spider_vertices.len() / 4 * 6) as i32, 1);
        }
        if !self.blaze_vertices.is_empty() {
            let (vertices, indices) = *self.blaze_buffers.get_or_insert_with(|| {
                quad_buffers(graphics, (rustcraft::world::MAX_BLAZES * 13
                    + rustcraft::world::MAX_BLAZE_FIREBALLS) * 6)
            });
            graphics.buffer_update(vertices, BufferSource::slice(&self.blaze_vertices));
            graphics.apply_bindings_from_slice(&[vertices], indices, &[self.blaze_skin.raw_miniquad_id()]);
            graphics.draw(0, (self.blaze_vertices.len() / 4 * 6) as i32, 1);
        }
        graphics.apply_pipeline(&self.blended);
        if self.opengl {
            // Miniquad's GL backend disables testing when the pipeline disables writes.
            // Keep the opaque depth buffer available to the blended terrain pass.
            unsafe {
                gl::glEnable(gl::GL_DEPTH_TEST);
                gl::glDepthFunc(gl::GL_LESS);
                gl::glDepthMask(gl::GL_FALSE as gl::GLboolean);
            }
        }
        graphics.apply_uniforms(UniformsSource::table(&uniforms));
        for mesh in visible.iter().rev().flat_map(|(chunk, _)| &chunk.blended) {
            graphics.apply_bindings_from_slice(&[mesh.vertices], mesh.indices, &[texture]);
            graphics.draw(0, mesh.index_count, 1);
        }
        if let Some((vertices, indices, count)) = piston_draws[1] {
            graphics.apply_bindings_from_slice(&[vertices], indices, &[texture]);
            graphics.draw(0, count, 1);
        }
        if self.opengl {
            // Restore the write mask before Macroquad clears the next frame.
            unsafe {
                gl::glDepthMask(gl::GL_TRUE as gl::GLboolean);
                gl::glDisable(gl::GL_DEPTH_TEST);
            }
        }
        graphics.end_render_pass();
    }

    pub fn draw_falling_sand(&self, world: &World, eye: Vec3) {
        for sand in world.falling_sand() {
            let origin = vec3(sand.x as f32, sand.y as f32, sand.z as f32);
            if origin.distance_squared(eye) > self.draw_distance.powi(2) {
                continue;
            }
            let mut mesh = macroquad::models::Mesh {
                vertices: Vec::with_capacity(24),
                indices: Vec::with_capacity(36),
                texture: Some(self.atlas.clone()),
            };
            for face in &FACES {
                let first = mesh.vertices.len() as u16;
                let uv = face_uv(&self.tile_uvs, sand.block, face);
                let color = Color::new(face.light, face.light, face.light, 1.0);
                for (corner, uv) in face.corners.into_iter().zip(uv) {
                    let position = origin + Vec3::from_array(corner);
                    mesh.vertices.push(Vertex::new(
                        position.x, position.y, position.z, uv.x, uv.y, color,
                    ));
                }
                mesh.indices
                    .extend([first, first + 1, first + 2, first, first + 2, first + 3]);
            }
            draw_mesh(&mesh);
        }
    }

    pub fn clear_world(&mut self) -> usize {
        std::mem::take(&mut self.chunks)
            .into_values()
            .map(release_buffers)
            .sum()
    }

    pub fn release(mut self) {
        let released_bytes = self.clear_world();
        let graphics = unsafe { get_internal_gl() }.quad_context;
        for (vertices, indices) in self.piston_buffers.iter_mut().filter_map(Option::take) {
            graphics.delete_buffer(vertices);
            graphics.delete_buffer(indices);
        }
        if let Some((vertices, indices)) = self.particle_buffers.take() {
            graphics.delete_buffer(vertices);
            graphics.delete_buffer(indices);
        }
        if let Some((vertices, indices)) = self.hand_buffers.take() {
            graphics.delete_buffer(vertices);
            graphics.delete_buffer(indices);
        }
        if let Some((vertices, indices)) = self.avatar_buffers.take() {
            graphics.delete_buffer(vertices);
            graphics.delete_buffer(indices);
        }
        if let Some((vertices, indices)) = self.cow_buffers.take() {
            graphics.delete_buffer(vertices);
            graphics.delete_buffer(indices);
        }
        if let Some((vertices, indices)) = self.spider_buffers.take() {
            graphics.delete_buffer(vertices);
            graphics.delete_buffer(indices);
        }
        if let Some((vertices, indices)) = self.blaze_buffers.take() {
            graphics.delete_buffer(vertices);
            graphics.delete_buffer(indices);
        }
        graphics.delete_pipeline(self.solid);
        graphics.delete_pipeline(self.blended);
        graphics.delete_shader(self.shader);
        if self.log_updates {
            eprintln!("mesh_cache_shutdown released_bytes={released_bytes}");
        }
    }
}

// Both layers are unmirrored wide-model right arm cuboids. The sleeve is inflated by 0.25 model pixels.
fn append_arm_layer(
    vertices: &mut Vec<TerrainVertex>,
    pose: Mat4,
    inflate: f32,
    texture_y: f32,
    lights: [Vec3; 2],
) {
    append_skin_box(
        vertices,
        pose,
        vec3(-3.0, -2.0, -2.0),
        vec3(4.0, 12.0, 4.0),
        vec2(40.0, texture_y),
        inflate,
        lights,
    );
}

fn append_avatar(
    vertices: &mut Vec<TerrainVertex>,
    feet: Vec3,
    yaw: f32,
    head: Vec2,
    stride: f32,
    swing: f32,
    posture: Vec2,
    drink_raise: f32,
    lights: [Vec3; 2],
) -> [Mat4; 2] {
    let forward = vec3(yaw.cos(), 0.0, yaw.sin());
    let right = forward.cross(Vec3::Y);
    let [crouch, prone] = posture.to_array();
    let base = Mat4::from_cols(
        (-right).extend(0.0),
        Vec3::NEG_Y.extend(0.0),
        (-forward).extend(0.0),
        (feet + (1.5 - 1.14 * prone) * Vec3::Y + 0.45 * prone * forward).extend(1.0),
    ) * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2 * prone);
    let punch = (swing.sqrt() * std::f32::consts::PI).sin();
    let mut head_and_hand = [Mat4::IDENTITY; 2];
    for (part, (mut pivot, min, size, skin, overlay, mut rotation, inflate)) in [
        (
            Vec3::ZERO,
            vec3(-4., -8., -4.),
            vec3(8., 8., 8.),
            vec2(0., 0.),
            vec2(32., 0.),
            Mat4::from_rotation_y(head.x) * Mat4::from_rotation_x(-head.y),
            0.5,
        ),
        (
            Vec3::ZERO,
            vec3(-4., 0., -2.),
            vec3(8., 12., 4.),
            vec2(16., 16.),
            vec2(16., 32.),
            Mat4::IDENTITY,
            0.25,
        ),
        (
            vec3(-5., 2., 0.),
            vec3(-3., -2., -2.),
            vec3(4., 12., 4.),
            vec2(40., 16.),
            vec2(40., 32.),
            Mat4::from_rotation_x(-stride - 1.2 * punch),
            0.25,
        ),
        (
            vec3(5., 2., 0.),
            vec3(-1., -2., -2.),
            vec3(4., 12., 4.),
            vec2(32., 48.),
            vec2(48., 48.),
            Mat4::from_rotation_x(stride),
            0.25,
        ),
        (
            vec3(-2., 12., 0.),
            vec3(-2., 0., -2.),
            vec3(4., 12., 4.),
            vec2(0., 16.),
            vec2(0., 32.),
            Mat4::from_rotation_x(stride),
            0.25,
        ),
        (
            vec3(2., 12., 0.),
            vec3(-2., 0., -2.),
            vec3(4., 12., 4.),
            vec2(16., 48.),
            vec2(0., 48.),
            Mat4::from_rotation_x(-stride),
            0.25,
        ),
    ].into_iter().enumerate() {
        match part {
            0 => {
                pivot += vec3(0., 4.8, -2.) * crouch;
                rotation *= Mat4::from_rotation_x(-1.05 * prone);
            }
            1 => {
                pivot += vec3(0., 4.8, -2.) * crouch;
                rotation = Mat4::from_rotation_x(0.5 * crouch);
            }
            2 | 3 => {
                pivot += vec3(0., 4.4, -1.2) * crouch;
                rotation *= Mat4::from_rotation_x(0.35 * crouch + (0.75 + stride.abs()) * prone);
            }
            _ => pivot.z += 3.5 * crouch,
        }
        let joint = base * Mat4::from_translation(pivot / 16.0);
        if part == 2 && drink_raise > 0. {
            let mouth = head_and_hand[0].transform_point3(AVATAR_MOUTH);
            let mouth = joint.inverse().transform_point3(mouth);
            let reference = Quat::from_rotation_y(-0.35)
                * Quat::from_rotation_x(-2.02 - head.y.clamp(-0.8, 0.8) + prone * 0.6);
            let drinking = avatar_drink_arm(mouth, reference);
            rotation = Mat4::from_quat(Quat::from_mat4(&rotation).slerp(drinking, drink_raise));
        }
        let pose = joint * rotation;
        if part == 0 || part == 2 {
            head_and_hand[part / 2] = pose;
        }
        append_skin_box(vertices, pose, min, size, skin, 0.0, lights);
        append_skin_box(vertices, pose, min, size, overlay, inflate, lights);
    }
    head_and_hand
}

fn avatar_drink_arm(mouth: Vec3, reference: Quat) -> Quat {
    // The grip lies one arm length from the shoulder and one bottle length from the mouth.
    let distance = mouth.length();
    if distance <= f32::EPSILON {
        return reference;
    }
    let axis = mouth / distance;
    let arm = AVATAR_BOTTLE_GRIP.length();
    let bottle = (BOTTLE_LIP.y - BOTTLE_GRIP.y) * AVATAR_BOTTLE_SCALE;
    let along = ((distance * distance + arm * arm - bottle * bottle) / (2. * distance)).clamp(-arm, arm);
    let radius = (arm * arm - along * along).max(0.).sqrt();
    let preferred = reference * AVATAR_BOTTLE_GRIP;
    let outward = (preferred - axis * preferred.dot(axis)).normalize_or_zero();
    let outward = if outward == Vec3::ZERO { axis.any_orthonormal_vector() } else { outward };
    let target = axis * along + outward * radius;
    Quat::from_rotation_arc(preferred / arm, target.normalize()) * reference
}

fn avatar_drink_item(head: Mat4, hand: Mat4, raise: f32) -> Mat4 {
    let grip = hand.transform_point3(AVATAR_BOTTLE_GRIP);
    let rest = Quat::from_mat4(&hand) * Quat::from_rotation_x(std::f32::consts::PI)
        * Quat::from_rotation_z(0.44) * Quat::from_rotation_y(-0.40);
    let rotation = if raise > 0. {
        let mouth = head.transform_point3(AVATAR_MOUTH);
        let up = (mouth - grip).normalize_or_zero();
        let face = head.transform_vector3(Vec3::NEG_Z);
        let side = up.cross(face).normalize_or_zero();
        if side == Vec3::ZERO {
            rest
        } else {
            let drinking = Quat::from_mat3(&Mat3::from_cols(side, up, side.cross(up)));
            rest.slerp(drinking, raise)
        }
    } else {
        rest
    };
    let scale = AVATAR_BOTTLE_SCALE;
    Mat4::from_scale_rotation_translation(Vec3::splat(scale), rotation, grip - rotation * (BOTTLE_GRIP * scale))
}

fn cow_model_pose(cow: rustcraft::world::Cow) -> Mat4 {
    let forward = vec3(cow.yaw.cos(), 0., cow.yaw.sin());
    Mat4::from_cols(
        Vec3::Y.cross(forward).extend(0.),
        Vec3::NEG_Y.extend(0.),
        (-forward).extend(0.),
        (Vec3::from_array(cow.feet) + Vec3::Y * 1.5).extend(1.),
    )
}

fn append_cow(vertices: &mut Vec<TerrainVertex>, cow: rustcraft::world::Cow) {
    let base = cow_model_pose(cow);
    let lights = [vec3(0.25, -0.9, -0.45).normalize(), vec3(-0.5, 0., 0.35).normalize()];
    let head = base * Mat4::from_translation(vec3(0., 4., -8.) / 16.);
    for (min, size, uv) in [
        (vec3(-4., -4., -6.), vec3(8., 8., 6.), vec2(0., 0.)),
        (vec3(-3., 1., -7.), vec3(6., 3., 1.), vec2(1., 33.)),
        (vec3(-5., -5., -5.), vec3(1., 3., 1.), vec2(22., 0.)),
        (vec3(4., -5., -5.), vec3(1., 3., 1.), vec2(22., 0.)),
    ] {
        append_skin_box(vertices, head, min, size, uv, 0., lights);
    }
    let body = base * Mat4::from_translation(vec3(0., 5., 2.) / 16.)
        * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2);
    append_skin_box(vertices, body, vec3(-6., -10., -7.), vec3(12., 18., 10.), vec2(18., 4.), 0., lights);
    let swing = if cow.moving { cow.gait.cos() * 0.48 } else { 0. };
    for (x, z, angle) in [(-4., 7., swing), (4., 7., -swing), (-4., -5., -swing), (4., -5., swing)] {
        let leg = base * Mat4::from_translation(vec3(x, 12., z) / 16.) * Mat4::from_rotation_x(angle);
        append_skin_box(vertices, leg, vec3(-2., 0., -2.), vec3(4., 12., 4.), vec2(0., 16.), 0., lights);
    }
}

fn append_calf(vertices: &mut Vec<TerrainVertex>, cow: rustcraft::world::Cow) {
    let base = cow_model_pose(cow);
    let lights = [vec3(0.25, -0.9, -0.45).normalize(), vec3(-0.5, 0., 0.35).normalize()];
    for (min, size, uv) in [
        (vec3(-3., 9., -10.), vec3(6., 6., 5.), vec2(0., 18.)),
        (vec3(3., 8., -9.), vec3(1., 2., 1.), vec2(8., 29.)),
        (vec3(-4., 8., -9.), vec3(1., 2., 1.), vec2(4., 29.)),
        (vec3(-2., 12., -11.), vec3(4., 3., 1.), vec2(12., 29.)),
        (vec3(-4., 12., -6.), vec3(8., 6., 12.), vec2(0., 0.)),
    ] {
        append_skin_box(vertices, base, min, size, uv, 0., lights);
    }
    let swing = if cow.moving { cow.gait.cos() * 0.48 } else { 0. };
    for (x, z, angle, uv) in [
        (-2.5, -3.5, -swing, vec2(22., 18.)),
        (2.5, -3.5, swing, vec2(34., 18.)),
        (-2.5, 3.5, swing, vec2(22., 27.)),
        (2.5, 3.5, -swing, vec2(34., 27.)),
    ] {
        let leg = base * Mat4::from_translation(vec3(x, 18., z) / 16.) * Mat4::from_rotation_x(angle);
        append_skin_box(vertices, leg, vec3(-1.5, 0., -1.5), vec3(3., 6., 3.), uv, 0., lights);
    }
}

fn append_blaze(vertices: &mut Vec<TerrainVertex>, blaze: rustcraft::world::Blaze, time: f32) {
    let forward = vec3(blaze.yaw.cos(), 0., blaze.yaw.sin());
    let feet = Vec3::from_array(blaze.feet);
    let head = Mat4::from_cols(
        Vec3::Y.cross(forward).extend(0.), Vec3::NEG_Y.extend(0.), (-forward).extend(0.),
        (feet + Vec3::Y * 1.5).extend(1.),
    );
    let start = vertices.len();
    let lights = [vec3(0.4, -0.88, 0.2), vec3(-0.55, 0.2, -0.2)];
    append_skin_box(vertices, head, Vec3::splat(-4.), Vec3::splat(8.), Vec2::ZERO, 0., lights);
    for (layer, (height, radius, speed)) in [(1.15, 0.58, -2.), (0.75, 0.46, 1.6), (0.31, 0.32, -1.2)]
        .into_iter().enumerate()
    {
        for rod in 0..4 {
            let phase = time * speed + rod as f32 * std::f32::consts::FRAC_PI_2 + layer as f32;
            let center = feet + vec3(radius * phase.cos(), height + 0.12 * phase.sin(), radius * phase.sin());
            let pose = Mat4::from_translation(center) * Mat4::from_rotation_y(phase);
            append_skin_box(vertices, pose, vec3(-1., -4., -1.), vec3(2., 8., 2.), vec2(0., 16.), 0., lights);
        }
    }
    for vertex in &mut vertices[start..] {
        for channel in &mut vertex.color[..3] {
            *channel = (*channel).max(if blaze.charged() { 245 } else { 205 });
        }
    }
}

fn append_spider(vertices: &mut Vec<TerrainVertex>, spider: Spider) {
    let start = vertices.len();
    let forward = vec3(spider.yaw.cos(), 0., spider.yaw.sin());
    let base = Mat4::from_cols(
        Vec3::Y.cross(forward).extend(0.),
        Vec3::NEG_Y.extend(0.),
        (-forward).extend(0.),
        (Vec3::from_array(spider.feet) + Vec3::Y * 1.5).extend(1.),
    );
    let lights = [vec3(0.25, 0.9, -0.45).normalize(), vec3(-0.5, 0., 0.35).normalize()];
    let head = base * Mat4::from_translation(vec3(0., 15., -3.) / 16.);
    append_skin_box(vertices, head, vec3(-4., -4., -8.), vec3(8., 8., 8.), vec2(32., 4.), 0., lights);
    append_skin_box(vertices, base, vec3(-3., 12., -3.), vec3(6., 6., 6.), vec2(0., 0.), 0., lights);
    append_skin_box(vertices, base, vec3(-5., 11., 3.), vec3(10., 8., 12.), vec2(0., 12.), 0., lights);
    let eighth_turn = std::f32::consts::FRAC_PI_4;
    for (index, (depth, spread, tilt)) in [
        (2., eighth_turn, eighth_turn),
        (1., eighth_turn / 2., 0.581),
        (0., -eighth_turn / 2., 0.581),
        (-1., -eighth_turn, eighth_turn),
    ].into_iter().enumerate() {
        let phase = spider.gait + index as f32 * std::f32::consts::FRAC_PI_2;
        let (swing, lift) = if spider.moving { (phase.cos() * 0.24, phase.sin().abs() * 0.18) } else { (0., 0.) };
        for side in [-1., 1.] {
            let leg = base * Mat4::from_translation(vec3(4. * side, 15., depth) / 16.)
                * Mat4::from_rotation_y(-side * spread + swing)
                * Mat4::from_rotation_z(side * (tilt - lift));
            let left = if side < 0. { -15. } else { -1. };
            append_skin_box(vertices, leg, vec3(left, -1., -1.), vec3(16., 2., 2.), vec2(18., 0.), 0., lights);
        }
    }
    if spider.hurt() {
        for vertex in &mut vertices[start..] {
            vertex.color[1] /= 2;
            vertex.color[2] /= 2;
        }
    }
    let eye_start = vertices.len();
    append_skin_box(vertices, head, vec3(-4., -4., -8.), vec3(8., 8., 8.), vec2(32., 36.), 0.02, lights);
    for vertex in &mut vertices[eye_start..] {
        vertex.color = [255; 4];
    }
}

fn append_skin_box(
    vertices: &mut Vec<TerrainVertex>,
    pose: Mat4,
    min: Vec3,
    size: Vec3,
    uv_origin: Vec2,
    inflate: f32,
    lights: [Vec3; 2],
) {
    let [w, h, d] = size.to_array();
    let min = min - Vec3::splat(inflate);
    let size = size + Vec3::splat(2.0 * inflate);
    let corners = [
        [0., 0., 0.],
        [1., 0., 0.],
        [1., 1., 0.],
        [0., 1., 0.],
        [0., 0., 1.],
        [1., 0., 1.],
        [1., 1., 1.],
        [0., 1., 1.],
    ];
    let points = corners.map(|corner| {
        pose.transform_point3((min + Vec3::from_array(corner) * size) / 16.0)
            .to_array()
    });
    for (quad, [left, top, right, bottom], normal) in [
        ([5, 4, 0, 1], [d, 0., d + w, d], Vec3::NEG_Y),
        ([2, 3, 7, 6], [d + w, d, d + 2. * w, 0.], Vec3::Y),
        ([0, 4, 7, 3], [0., d, d, d + h], Vec3::NEG_X),
        ([1, 0, 3, 2], [d, d, d + w, d + h], Vec3::NEG_Z),
        ([5, 1, 2, 6], [d + w, d, 2. * d + w, d + h], Vec3::X),
        ([4, 5, 6, 7], [2. * d + w, d, 2. * (d + w), d + h], Vec3::Z),
    ] {
        let normal = pose.transform_vector3(normal);
        let tint = directional_tint(normal, lights);
        let uv = [[right, top], [left, top], [left, bottom], [right, bottom]];
        for (corner, [u, v]) in quad.into_iter().zip(uv) {
            vertices.push(TerrainVertex {
                position: points[corner],
                uv: ((uv_origin + vec2(u, v)) / 64.0).to_array(),
                color: [tint, tint, tint, 255],
            });
        }
    }
}

fn directional_tint(normal: Vec3, lights: [Vec3; 2]) -> u8 {
    let diffuse = normal.dot(lights[0]).max(0.0) + normal.dot(lights[1]).max(0.0);
    ((0.4 + 0.6 * diffuse).min(1.0) * 255.0).round() as u8
}

fn append_item_faces(vertices: &mut Vec<TerrainVertex>, faces: &[ItemFace], pose: Mat4, lights: [Vec3; 2]) {
    for face in faces {
        let tint = directional_tint(pose.transform_vector3(face.normal).normalize(), lights);
        for (position, uv) in face.corners.into_iter().zip(face.uv) {
            vertices.push(TerrainVertex {
                position: pose.transform_point3(position).to_array(),
                uv: uv.to_array(),
                color: [tint, tint, tint, 255],
            });
        }
    }
}

fn generated_item(image: &Image, tile: usize, top_row: usize) -> Vec<ItemFace> {
    let rect = tile_rect(tile);
    let edge = textures::TILE_SIZE as i32;
    let top_row = top_row as i32;
    let image_size = vec2(image.width() as f32, image.height() as f32);
    let origin = vec2(rect.x, rect.y);
    let pixels = image.get_image_data();
    let opaque = |x: i32, y: i32| {
        (0..edge).contains(&x)
            && (top_row..edge).contains(&y)
            && pixels[(rect.y as usize + y as usize) * image.width() + rect.x as usize + x as usize]
                [3]
                != 0
    };
    const HALF_DEPTH: f32 = 0.5 / 16.;
    let top = top_row as f32 / edge as f32;
    let face_uv = [vec2(0., top), vec2(1., top), Vec2::ONE, Vec2::Y]
        .map(|uv| (origin + Vec2::splat(0.01) + uv * (edge as f32 - 0.02)) / image_size);
    let mut faces = [HALF_DEPTH, -HALF_DEPTH]
        .into_iter()
        .map(|depth| ItemFace {
            corners: [
                vec3(-0.5, 0.5 - top, depth),
                vec3(0.5, 0.5 - top, depth),
                vec3(0.5, -0.5, depth),
                vec3(-0.5, -0.5, depth),
            ],
            uv: face_uv,
            normal: Vec3::Z * depth.signum(),
        })
        .collect::<Vec<_>>();
    for y in top_row..edge {
        for x in 0..edge {
            if !opaque(x, y) {
                continue;
            }
            let x = x as f32;
            let y = y as f32;
            for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                if opaque(x as i32 + dx, y as i32 + dy) {
                    continue;
                }
                let (first, last, first_uv, last_uv) = if dx == 0 {
                    let border = y + f32::from(dy > 0);
                    (
                        vec2(x, border),
                        vec2(x + 1., border),
                        vec2(x, y + 0.5),
                        vec2(x + 1., y + 0.5),
                    )
                } else {
                    let border = x + f32::from(dx > 0);
                    (
                        vec2(border, y),
                        vec2(border, y + 1.),
                        vec2(x + 0.5, y),
                        vec2(x + 0.5, y + 1.),
                    )
                };
                let local = |point: Vec2, depth| {
                    vec3(
                        point.x / edge as f32 - 0.5,
                        0.5 - point.y / edge as f32,
                        depth,
                    )
                };
                faces.push(ItemFace {
                    corners: [
                        local(first, HALF_DEPTH),
                        local(last, HALF_DEPTH),
                        local(last, -HALF_DEPTH),
                        local(first, -HALF_DEPTH),
                    ],
                    uv: [first_uv, last_uv, last_uv, first_uv].map(|uv| (origin + uv) / image_size),
                    normal: vec3(dx as f32, -dy as f32, 0.),
                });
            }
        }
    }
    faces
}

fn quad_buffers(graphics: &mut dyn RenderingBackend, quads: usize) -> (BufferId, BufferId) {
    let vertices = graphics.new_buffer(
        BufferType::VertexBuffer,
        BufferUsage::Stream,
        BufferSource::empty::<TerrainVertex>(quads * 4),
    );
    let indices: Vec<_> = (0..quads as u16)
        .flat_map(|index| {
            let first = index * 4;
            [first, first + 1, first + 2, first, first + 2, first + 3]
        })
        .collect();
    let indices = graphics.new_buffer(
        BufferType::IndexBuffer,
        BufferUsage::Immutable,
        BufferSource::slice(&indices),
    );
    (vertices, indices)
}

fn release_buffers(chunk: CachedChunk) -> usize {
    let graphics = unsafe { get_internal_gl() }.quad_context;
    let mut released_bytes = 0;
    for mesh in chunk.solid.into_iter().chain(chunk.blended) {
        graphics.delete_buffer(mesh.vertices);
        graphics.delete_buffer(mesh.indices);
        released_bytes += mesh.bytes;
    }
    released_bytes
}

#[repr(C)]
struct TerrainUniforms {
    projection: [f32; 16],
    eye: [f32; 3],
    submerged: f32,
    draw_distance: f32,
    water_time: f32,
    water_atlas: [f32; 4],
    wind: [f32; 2],
    portal_atlas: [f32; 2],
}

fn water_atlas_uniform() -> [f32; 4] {
    [
        textures::COLUMNS as f32,
        textures::ROWS as f32,
        textures::STILL_WATER_FRAMES as f32,
        textures::WATER_FRAMES as f32,
    ]
}

fn chunk_center(x: i32, z: i32) -> Vec2 {
    vec2(
        (x * CHUNK + CHUNK / 2) as f32,
        (z * CHUNK + CHUNK / 2) as f32,
    )
}

fn mesh_chunk(world: &World, tile_uvs: &[[Vec2; 4]], cx: i32, cz: i32) -> ChunkMeshes {
    let mut meshes = ChunkMeshes::default();
    let block_light = world.block_light_for_column((cx, cz));
    let sky_light = world.sky_light_for_column((cx, cz));
    let ambient = if world.dimension() == rustcraft::world::Dimension::Nether { 0.16 } else { 0.06 };
    let surface_light = |sample: IVec3, emitted: u8| {
        let propagated = block_light.get(&sample).copied().unwrap_or(0);
        let artificial = f32::from(emitted.max(propagated)) / 15.;
        let sky = f32::from(sky_light.level(sample)) / 15.;
        let brightness = ambient + (1. - ambient) * sky.max(artificial).powi(2);
        (brightness, artificial)
    };
    let height = world.column_height_range(cx, cz);
    for z in cz * CHUNK..(cz + 1) * CHUNK {
        for y in height.clone() {
            for x in cx * CHUNK..(cx + 1) * CHUNK {
                let point = ivec3(x, y, z);
                let mut block = world.get(point.to_array());
                if block == Block::Air {
                    continue;
                }
                if block == Block::MovingPiston {
                    continue;
                }
                if let Some(piston) = block
                    .piston_head()
                    .or_else(|| block.piston_state().filter(|state| state.extended))
                {
                    piston_model(
                        tile_uvs,
                        point.as_vec3(),
                        piston,
                        block.piston_head().is_some(),
                        |corners, uv, light| quad(&mut meshes.solid, corners, uv, [gray(light); 4]),
                    );
                    continue;
                }
                if let Some(plate) = block.plate_state() {
                    let (min, max) = plate.outline(point);
                    for face in &FACES {
                        if face.normal == IVec3::NEG_Y {
                            continue;
                        }
                        quad(
                            &mut meshes.solid,
                            model_face(face, min, max, |p| p),
                            model_uv(
                                tile_uvs[block.tile(0)],
                                plate_uv(face.normal, plate.power != 0),
                            ),
                            [gray(face.light); 4],
                        );
                    }
                    continue;
                }
                if let Some(button) = block.button_state() {
                    let (min, max) = button.model_bounds();
                    let mount = button.attachment().transform();
                    for face in &FACES {
                        if face.normal == IVec3::NEG_Y {
                            continue;
                        }
                        let corners = model_face(face, min, max, |p| {
                            point.as_vec3() + mount.transform_point3(p / 16.)
                        });
                        quad(
                            &mut meshes.solid,
                            corners,
                            model_uv(
                                tile_uvs[block.tile(0)],
                                button_uv(face.normal, 2., button.powered),
                            ),
                            [gray(face.light); 4],
                        );
                    }
                    continue;
                }
                if let Some(lever) = block.lever_state() {
                    lever_mesh(&mut meshes.solid, tile_uvs, point, lever);
                    continue;
                }
                if let Some(repeater) = block.repeater_state() {
                    repeater_mesh(
                        &mut meshes.solid,
                        tile_uvs,
                        point,
                        repeater,
                        world.repeater_locked(point.to_array(), repeater),
                    );
                    continue;
                }
                if let Some(comparator) = block.comparator_state() {
                    comparator_mesh(&mut meshes.solid, tile_uvs, point, comparator);
                    continue;
                }
                if let Some(output) = block.hopper_output() {
                    hopper_mesh(&mut meshes.solid, tile_uvs, point, output);
                    continue;
                }
                if let Some(facing) = block.chest_facing() {
                    chest_mesh(
                        &mut meshes.solid,
                        tile_uvs,
                        point,
                        facing,
                        block.chest_side(),
                    );
                    if !block.is_waterlogged() {
                        continue;
                    }
                    block = Block::Water;
                }
                if let Some(level) = block.cauldron_level() {
                    cauldron_mesh(&mut meshes, tile_uvs, point, level);
                    continue;
                }
                if let Some(torch) = block.torch_state() {
                    torch_mesh(&mut meshes.solid, tile_uvs, point, torch);
                    continue;
                }
                if let Some(power) = block.wire_power() {
                    wire_mesh(
                        &mut meshes.solid,
                        tile_uvs,
                        world.wire_sides(point.to_array()),
                        point,
                        power,
                    );
                    continue;
                }
                if let Some(facing) = block.shelf_facing() {
                    shelf_mesh(
                        &mut meshes.solid,
                        tile_uvs[textures::SHELF_MODEL_TILE],
                        point,
                        facing,
                    );
                    continue;
                }
                if block == Block::BrewingStand {
                    let origin = point.as_vec3();
                    for (index, (min, max)) in rustcraft::world::brewing_boxes(point).enumerate() {
                        let tile = if index == 0 { textures::BREWING_STAND_POST_TILE } else { textures::BREWING_STAND_BASE_TILE };
                        for face in &FACES {
                            let corners = model_face(face, min, max, |p| p);
                            let uv = projected_block_uv(tile_uvs[tile], corners.map(|p| p - origin), face.normal);
                            quad(&mut meshes.solid, corners, uv, [gray(face.light); 4]);
                        }
                    }
                    continue;
                }
                if let Some(level) = block.compost_level() {
                    let boxes = composter_boxes(point, level);
                    let origin = point.as_vec3();
                    for (part, (min, max)) in boxes.into_iter().enumerate() {
                        for face in &FACES {
                            if face.normal.y < 0 && part != 0 || face.normal.y == 0 && part == 0 {
                                continue;
                            }
                            let tile = if part == 0 && face.normal.y > 0 && level > 0 {
                                if level == 8 { 178 } else { 177 }
                            } else if part == 0 {
                                block.tile(-1)
                            } else {
                                block.tile(face.normal.y)
                            };
                            let corners = model_face(face, min, max, |p| p);
                            let uv = projected_block_uv(
                                tile_uvs[tile],
                                corners.map(|p| p - origin),
                                face.normal,
                            );
                            quad(&mut meshes.solid, corners, uv, [gray(face.light); 4]);
                        }
                    }
                    continue;
                }
                if let Some((min, max)) = block.slab_outline(point) {
                    for face in &FACES {
                        let corners = model_face(face, min, max, |p| p);
                        let uv = projected_block_uv(
                            tile_uvs[block.tile(face.normal.y)],
                            corners.map(|p| p - point.as_vec3()),
                            face.normal,
                        );
                        // The recessed horizontal face is exposed to the empty half of this cell.
                        let recessed = matches!(
                            (block, face.normal.y),
                            (Block::PoplarSlab, 1) | (Block::PoplarSlabTop, -1)
                        );
                        let sample = if recessed { point } else { point + face.normal };
                        let (brightness, _) = surface_light(sample, 0);
                        quad(
                            &mut meshes.solid,
                            corners,
                            uv,
                            [gray(face.light * brightness); 4],
                        );
                    }
                    continue;
                }
                if block.farmland_moisture().is_some() {
                    let origin = point.as_vec3();
                    let end = origin + vec3(1., Block::FARMLAND_HEIGHT, 1.);
                    for face in &FACES {
                        let next = world.get((point + face.normal).to_array());
                        if next.opaque()
                            || (face.normal.y == 0 && next.farmland_moisture().is_some())
                        {
                            continue;
                        }
                        quad(
                            &mut meshes.solid,
                            model_face(face, origin, end, |p| p),
                            tile_uvs[block.tile(face.normal.y)],
                            [gray(face.light); 4],
                        );
                    }
                    continue;
                }
                if block.plant() {
                    plant(&mut meshes.solid, tile_uvs, world, point, block);
                    continue;
                }
                if block == Block::Fire || block.portal_axis().is_some() {
                    portal_mesh(&mut meshes.blended, block, point);
                    continue;
                }
                if block.piston_adhesive() {
                    adhesive_model(
                        tile_uvs,
                        block,
                        point.as_vec3(),
                        |normal| {
                            let next = world.get((point + normal).to_array());
                            next != block && !next.opaque()
                        },
                        |corners, uv, light| {
                            quad(&mut meshes.blended, corners, uv, [gray(light); 4])
                        },
                    );
                    continue;
                }
                for block in
                    std::iter::once(block).chain(block.leaf_waterlogged().then_some(Block::Water))
                {
                    let water = block.water_level().is_some();
                    let lava = block.lava_level().is_some();
                    let blended = water || block == Block::Glass;
                    let group = if blended {
                        &mut meshes.blended
                    } else {
                        &mut meshes.solid
                    };
                    let mut variation = None;
                    let mut fluid_corners = None;
                    for face in &FACES {
                        let next = world.get((point + face.normal).to_array());
                        if next.opaque()
                            || next == block
                            || block
                                .leaf_item()
                                .is_some_and(|leaf| next.leaf_item() == Some(leaf))
                            || (water && (next == Block::Glass || next.fluid_level().is_some()))
                            || (lava && next.lava_level().is_some())
                        {
                            continue;
                        }
                        let variation = *variation.get_or_insert_with(|| {
                            0.94 + (hash(world.seed(), x, y, z) % 13) as f32 * 0.008
                        });
                        let corners = face.corners.map(Vec3::from_array);
                        let positions = corners.map(|mut vertex| {
                            if (water || lava) && vertex.y == 1.0 {
                                let height_at = if water { World::water_height } else { World::lava_height };
                                let heights = fluid_corners.get_or_insert_with(|| {
                                    std::array::from_fn::<_, 4, _>(|index| {
                                        let x = index as i32 % 2;
                                        let z = index as i32 / 2;
                                        fluid_corner(world, point + ivec3(x, 0, z), height_at)
                                    })
                                });
                                vertex.y = heights[vertex.x as usize + 2 * vertex.z as usize];
                            }
                            point.as_vec3() + vertex
                        });
                        let (brightness, artificial) =
                            surface_light(point + face.normal, block.block_light_emission());
                        let colors = corners.map(|corner| {
                            let ambient = if lava || matches!(block, Block::Light | Block::LitRedstoneLamp)
                            {
                                1.0
                            } else {
                                let occlusion =
                                    variation * corner_light(world, point, face.normal, corner);
                                face.light * brightness * (occlusion + (1.0 - occlusion) * artificial)
                            };
                            gray(ambient)
                        });
                        let uv = if water {
                            water_uv(face, fluid_corners)
                        } else {
                            face_uv(tile_uvs, block, face)
                        };
                        quad(group, positions, uv, colors);
                    }
                }
            }
        }
    }
    meshes
}

// Atlas UVs are in [0, 1]. Water uses [2, 3] for still and [4, 5] for flowing frames.
fn water_uv(face: &Face, heights: Option<[f32; 4]>) -> [Vec2; 4] {
    let corners = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y];
    if face.normal.y < 0 {
        return corners.map(|uv| uv + Vec2::X * 2.);
    }
    if face.normal.y > 0 {
        let [nw, ne, sw, se] = heights.unwrap_or_default();
        let flow = vec2(nw + sw - ne - se, nw + ne - sw - se).normalize_or_zero();
        if flow == Vec2::ZERO {
            return corners.map(|uv| uv + Vec2::X * 2.);
        }
        let across = vec2(flow.y, -flow.x);
        return corners.map(|uv| {
            let center = uv - Vec2::splat(0.5);
            vec2(center.dot(across), center.dot(flow)) * 0.5 + vec2(4.5, 0.5)
        });
    }
    corners.map(|uv| uv * 0.5 + Vec2::X * 4.)
}

fn fluid_corner(world: &World, corner: IVec3, height_at: fn(&World, [i32; 3]) -> f32) -> f32 {
    let mut height = 0.0;
    let mut weight = 0.0;
    for offset in [
        IVec3::ZERO,
        IVec3::NEG_X,
        IVec3::NEG_Z,
        IVec3::NEG_X + IVec3::NEG_Z,
    ] {
        let cell = (corner + offset).to_array();
        let sample = height_at(world, cell);
        if sample == 1.0 {
            return 1.0;
        }
        if sample > 0.0 || !world.get(cell).solid() {
            let contribution = if sample >= 0.8 { 10.0 } else { 1.0 };
            height += sample * contribution;
            weight += contribution;
        }
    }
    height / weight.max(1.0_f32)
}

fn adhesive_model(
    tiles: &[[Vec2; 4]],
    block: Block,
    origin: Vec3,
    outer_visible: impl Fn(IVec3) -> bool,
    mut append: impl FnMut([Vec3; 4], [Vec2; 4], f32),
) {
    let inset = if block == Block::SlimeBlock { 3. } else { 1. };
    let inner = Vec3::splat(inset);
    for face in &FACES {
        let tile = tiles[block.tile(face.normal.y)];
        let uv = model_uv(tile, [inset, inset, 16. - inset, 16. - inset]);
        let corners = model_face(face, inner, Vec3::splat(16.) - inner, |point| {
            origin + point / 16.
        });
        append(corners, uv, face.light);
    }
    for face in FACES.iter().filter(|face| outer_visible(face.normal)) {
        let tile = if block == Block::HoneyBlock {
            tiles[textures::HONEY_BOTTOM]
        } else {
            tiles[textures::SLIME_BLOCK]
        };
        append(
            face.corners.map(|point| origin + Vec3::from_array(point)),
            tile,
            face.light,
        );
    }
}

fn rotate_north(facing: IVec3, p: Vec3) -> Vec3 {
    match facing {
        IVec3::X => vec3(-p.z, p.y, p.x),
        IVec3::Z => vec3(-p.x, p.y, -p.z),
        IVec3::NEG_X => vec3(p.z, p.y, -p.x),
        IVec3::Y => vec3(p.x, -p.z, p.y),
        IVec3::NEG_Y => vec3(p.x, p.z, -p.y),
        _ => p,
    }
}

fn piston_base_face(piston: PistonState, normal: IVec3) -> (usize, [f32; 4], usize) {
    let full = [0., 0., 16., 16.];
    if normal == IVec3::NEG_Z {
        let tile = if piston.extended {
            textures::PISTON_INNER
        } else if piston.sticky {
            textures::PISTON_STICKY_FACE
        } else {
            textures::PISTON_FACE
        };
        return (tile, full, 0);
    }
    if normal == IVec3::Z {
        return (textures::PISTON_BACK, full, 0);
    }
    let rotation = match normal {
        IVec3::NEG_Y => 2,
        IVec3::NEG_X => 3,
        IVec3::X => 1,
        _ => 0,
    };
    (
        textures::PISTON_SIDE,
        [0., if piston.extended { 4. } else { 0. }, 16., 16.],
        rotation,
    )
}

fn piston_model(
    tiles: &[[Vec2; 4]],
    origin: Vec3,
    piston: PistonState,
    head: bool,
    mut append: impl FnMut([Vec3; 4], [Vec2; 4], f32),
) {
    let transform = |point: Vec3| {
        origin + Vec3::splat(0.5) + rotate_north(piston.facing, point / 16. - Vec3::splat(0.5))
    };
    if !head {
        let low = if piston.extended {
            vec3(0., 0., 4.)
        } else {
            Vec3::ZERO
        };
        for face in &FACES {
            let (tile, rect, rotation) = piston_base_face(piston, face.normal);
            let mut uv = model_uv(tiles[tile], rect);
            uv.rotate_right(rotation);
            append(
                model_face(face, low, Vec3::splat(16.), transform),
                uv,
                face.light,
            );
        }
    } else {
        for face in &FACES {
            let (tile, rect, rotation) = match face.normal {
                IVec3::NEG_Z if piston.sticky => {
                    (textures::PISTON_STICKY_FACE, [0., 0., 16., 16.], 0)
                }
                IVec3::Z | IVec3::NEG_Z => (textures::PISTON_FACE, [0., 0., 16., 16.], 0),
                _ => {
                    let (tile, _, rotation) = piston_base_face(piston, face.normal);
                    (tile, [0., 0., 16., 4.], rotation)
                }
            };
            let mut uv = model_uv(tiles[tile], rect);
            uv.rotate_right(rotation);
            append(
                model_face(face, Vec3::ZERO, vec3(16., 16., 4.), transform),
                uv,
                face.light,
            );
            if face.normal.z == 0 {
                let uv = model_uv(tiles[textures::PISTON_SIDE], [0., 0., 16., 4.]);
                append(
                    model_face(face, vec3(6., 6., 4.), vec3(10., 10., 20.), transform),
                    uv,
                    face.light,
                );
            }
        }
    }
}

fn append_dynamic_face(
    vertices: &mut Vec<TerrainVertex>,
    corners: [Vec3; 4],
    uv: [Vec2; 4],
    light: f32,
) {
    let color = (light * 255.) as u8;
    vertices.extend(
        corners
            .into_iter()
            .zip(uv)
            .map(|(position, uv)| TerrainVertex {
                position: position.to_array(),
                uv: uv.to_array(),
                color: [color, color, color, 255],
            }),
    );
}

fn observer_face(observer: rustcraft::world::ObserverState, face: &Face) -> (usize, [usize; 4]) {
    let rotate = |point| rotate_north(observer.facing, point);
    for source in &FACES {
        if rotate(source.normal.as_vec3()) != face.normal.as_vec3() {
            continue;
        }
        let (tile, uv) = match source.normal {
            IVec3::NEG_Z => (textures::OBSERVER_FRONT, [0, 1, 2, 3]),
            IVec3::Z if observer.powered => (textures::OBSERVER_BACK_ON, [0, 1, 2, 3]),
            IVec3::Z => (textures::OBSERVER_BACK, [0, 1, 2, 3]),
            IVec3::Y | IVec3::NEG_Y => (textures::OBSERVER_TOP, [3, 2, 1, 0]),
            _ => (textures::OBSERVER_SIDE, [0, 1, 2, 3]),
        };
        let transformed = source
            .corners
            .map(|p| rotate(Vec3::from_array(p) - Vec3::splat(0.5)));
        return (
            tile,
            face.corners.map(|p| {
                let local = Vec3::from_array(p) - Vec3::splat(0.5);
                transformed
                    .iter()
                    .position(|&corner| corner == local)
                    .map_or(0, |index| uv[index])
            }),
        );
    }
    (textures::OBSERVER_SIDE, [0, 1, 2, 3])
}

fn ejector_face_tile(state: rustcraft::world::EjectorState, normal: IVec3) -> usize {
    if state.facing == normal {
        match (state.dropper, state.facing.y != 0) {
            (false, false) => textures::DISPENSER_FRONT,
            (false, true) => textures::DISPENSER_VERTICAL,
            (true, false) => textures::DROPPER_FRONT,
            (true, true) => textures::DROPPER_VERTICAL,
        }
    } else if state.facing.y != 0 || normal.y != 0 {
        textures::EJECTOR_TOP
    } else {
        textures::EJECTOR_SIDE
    }
}

fn face_tile(block: Block, face: &Face) -> usize {
    if let Some((facing, lit)) = block.furnace_state()
        && facing == face.normal
    {
        return match (block.furnace_kind(), lit) {
            (Some(rustcraft::world::FurnaceKind::Blast), true) => textures::BLAST_FURNACE_LIT_FRONT,
            (Some(rustcraft::world::FurnaceKind::Blast), false) => textures::BLAST_FURNACE_FRONT,
            (_, true) => textures::FURNACE_LIT_FRONT,
            (_, false) => textures::FURNACE_FRONT,
        };
    }
    if block == Block::CraftingTable && matches!(face.normal, IVec3::X | IVec3::Z) {
        147
    } else {
        block.tile(face.normal.y)
    }
}

fn face_uv(tile_uvs: &[[Vec2; 4]], block: Block, face: &Face) -> [Vec2; 4] {
    if let Some(state) = block.ejector_state() {
        return tile_uvs[ejector_face_tile(state, face.normal)];
    }
    if let Some(piston) = block.piston_state() {
        for source in &FACES {
            let rotate = |point| rotate_north(piston.facing, point);
            if rotate(source.normal.as_vec3()) == face.normal.as_vec3() {
                let (tile, rect, rotation) = piston_base_face(piston, source.normal);
                let mut uv = model_uv(tile_uvs[tile], rect);
                uv.rotate_right(rotation);
                let transformed = source
                    .corners
                    .map(|p| rotate(Vec3::from_array(p) - Vec3::splat(0.5)));
                return face.corners.map(|p| {
                    let local = Vec3::from_array(p) - Vec3::splat(0.5);
                    uv[transformed
                        .iter()
                        .position(|&corner| corner == local)
                        .unwrap_or_default()]
                });
            }
        }
    }
    if let Some(observer) = block.observer_state() {
        let (tile, corners) = observer_face(observer, face);
        return corners.map(|index| tile_uvs[tile][index]);
    }
    let Some(axis) = block.pillar_axis() else {
        return tile_uvs[face_tile(block, face)];
    };
    if face.normal[axis] != 0 {
        return tile_uvs[block.item().tile(1)];
    }
    let mut side = tile_uvs[block.item().tile(0)];
    // Orient the side texture along the pillar's axis.
    if face.corners[0][axis] != face.corners[1][axis] {
        side.rotate_right(1);
    }
    side
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deepslate_uses_its_end_texture_only_on_the_placement_axis() {
        let tiles: Vec<_> = (0..=207).map(|index| [Vec2::splat(index as f32); 4]).collect();
        for (axis, block) in [Block::DeepslateX, Block::Deepslate, Block::DeepslateZ].into_iter().enumerate() {
            for face in &FACES {
                let tile = if face.normal[axis] == 0 { 206 } else { 207 };
                assert_eq!(face_uv(&tiles, block, face), tiles[tile]);
            }
            assert_eq!(block.item(), Block::Deepslate);
            assert_eq!(block.log_axis(), None);
        }
    }

    #[test]
    fn avatar_head_turns_without_changing_resting_body_proportions() {
        let mut neutral = Vec::new();
        let mut looking = Vec::new();
        for (vertices, head) in [(&mut neutral, Vec2::ZERO), (&mut looking, vec2(-0.4, 0.2))] {
            append_avatar(vertices, Vec3::ZERO, 0., head, 0., 0., Vec2::ZERO, 0., [Vec3::Y; 2]);
        }
        let vertices_per_layer = 6 * 4;
        let head_layers = 2 * vertices_per_layer;
        let height = |vertices: &[TerrainVertex]| {
            let (bottom, top) = vertices.iter().fold(
                (f32::INFINITY, f32::NEG_INFINITY),
                |(bottom, top), vertex| {
                    (bottom.min(vertex.position[1]), top.max(vertex.position[1]))
                },
            );
            top - bottom
        };
        assert_eq!(height(&neutral[..vertices_per_layer]), AVATAR_HEIGHT / 4.);
        assert_eq!(
            height(&neutral[head_layers..head_layers + vertices_per_layer]),
            12. / 16.
        );
        assert_eq!(
            height(&neutral[4 * head_layers..4 * head_layers + vertices_per_layer]),
            12. / 16.
        );
        assert_eq!(neutral.len(), looking.len());
        assert!(
            neutral[..vertices_per_layer]
                .iter()
                .zip(&looking)
                .any(|(a, b)| a.position != b.position)
        );
        assert!(
            neutral[head_layers..]
                .iter()
                .zip(&looking[head_layers..])
                .all(|(a, b)| a.position == b.position)
        );
    }

    #[test]
    fn drinking_bottle_stays_in_the_right_hand_and_reaches_the_mouth() {
        let mut vertices = Vec::new();
        for posture in [Vec2::ZERO, Vec2::X, Vec2::Y] {
            for pitch in [-1.55, -0.6, 0., 0.6, 1.55] {
                for raise in [0., 0.5, 1.] {
                    let [head, hand] = append_avatar(
                        &mut vertices, vec3(8., -3., 4.), 0.4, vec2(0., pitch),
                        0.3, 0., posture, raise, [Vec3::Y; 2],
                    );
                    let pose = avatar_drink_item(head, hand, raise);
                    let grip = hand.transform_point3(AVATAR_BOTTLE_GRIP);
                    let lip = pose.transform_point3(BOTTLE_LIP);
                    let distance = lip.distance(head.transform_point3(AVATAR_MOUTH));
                    assert!(lip.is_finite());
                    assert!(pose.transform_point3(BOTTLE_GRIP).distance(grip) < 0.00001);
                    assert!((pose.x_axis.length() - AVATAR_BOTTLE_SCALE).abs() < 0.00001);
                    if raise == 1. {
                        assert!(distance < 0.001, "posture={posture:?} pitch={pitch} distance={distance}");
                    }
                    vertices.clear();
                }
            }
        }
    }

    #[test]
    fn held_redstone_torch_has_a_texel_of_depth_and_closed_edges() {
        let tile = Block::RedstoneTorch.tile(0);
        let rect = tile_rect(tile);
        let mut image = Image::gen_image_color(320, 448, BLANK);
        image.set_pixel(rect.x as u32 + 30, rect.y as u32 + 40, RED);
        let faces = generated_item(&image, tile, 0);

        assert_eq!(Block::RedstoneWallTorchNorth.item(), Block::RedstoneTorch);
        assert_eq!(faces.len(), 6);
        assert_eq!(faces[0].corners[0].z - faces[1].corners[0].z, 1. / 16.);
        for normal in [Vec3::NEG_X, Vec3::X, Vec3::NEG_Y, Vec3::Y] {
            let side = faces.iter().find(|face| face.normal == normal).unwrap();
            assert_eq!(side.corners[0].z - side.corners[3].z, 1. / 16.);
        }
    }

    #[test]
    fn drinking_mesh_excludes_cork_from_front_and_extruded_edges() {
        let tile = Block::SwiftnessPotion.tile(0);
        let rect = tile_rect(tile);
        let mut image = Image::gen_image_color(
            (textures::COLUMNS * textures::TILE_SIZE) as u16,
            (textures::ROWS * textures::TILE_SIZE) as u16,
            BLANK,
        );
        let x = rect.x as u32 + 32;
        let neck = rect.y as u32 + POTION_NECK_ROW as u32;
        image.set_pixel(x, neck - 1, RED);
        image.set_pixel(x, neck, BLUE);
        let above_neck = |uv: &Vec2| uv.y * (image.height() as f32) < neck as f32;
        assert!(generated_item(&image, tile, 0).iter().any(|face| face.uv.iter().any(above_neck)));
        let drinking = generated_item(&image, tile, POTION_NECK_ROW);
        assert_eq!(drinking.len(), 6);
        assert!(drinking.iter().all(|face| {
            !face.uv.iter().any(above_neck)
        }));
    }

    #[test]
    #[ignore = "exports production chunk geometry for the isolated Metal probes"]
    fn export_metal_chunk_fixture() -> std::io::Result<()> {
        use std::io::{Error, Write};
        let output = std::env::var_os("RUSTCRAFT_METAL_FIXTURE")
            .ok_or_else(|| Error::other("RUSTCRAFT_METAL_FIXTURE must be a new output file"))?;
        let mut writer = std::io::BufWriter::new(std::fs::File::create_new(output)?);
        let mut world = World::generate(42);
        let mut stream = rustcraft::world::ChunkStream::new(48.0, 55.0);
        let deadline = Instant::now() + Duration::from_secs(5);
        while stream.update(&mut world, 96.0, 80.0).pending > 0 {
            if Instant::now() >= deadline {
                return Err(Error::other("fixture chunks did not finish generating"));
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        writer.write_all(b"RCMESH01")?;
        for (x, z) in [
            (4, 4),
            (4, 5),
            (5, 4),
            (5, 5),
            (6, 4),
            (6, 5),
            (7, 4),
            (7, 5),
        ] {
            if !world.is_column_resident(x, z) {
                return Err(Error::other("fixture chunk is not resident"));
            }
            let mut meshes = mesh_chunk(&world, &[[Vec2::ZERO; 4]; 20], x, z);
            for revision in 0..2 {
                writer.write_all(&x.to_le_bytes())?;
                writer.write_all(&z.to_le_bytes())?;
                writer.write_all(&(revision as u32).to_le_bytes())?;
                writer.write_all(
                    &((meshes.solid.len() + meshes.blended.len()) as u32).to_le_bytes(),
                )?;
                for (blended, meshes) in [(0u32, &meshes.solid), (1, &meshes.blended)] {
                    for mesh in meshes {
                        writer.write_all(&blended.to_le_bytes())?;
                        writer.write_all(&(mesh.vertices.len() as u32).to_le_bytes())?;
                        writer.write_all(&(mesh.indices.len() as u32).to_le_bytes())?;
                        for vertex in &mesh.vertices {
                            for coordinate in vertex.position {
                                writer.write_all(&coordinate.to_le_bytes())?;
                            }
                            writer.write_all(&vertex.color)?;
                        }
                        for index in &mesh.indices {
                            writer.write_all(&index.to_le_bytes())?;
                        }
                    }
                }
                if revision == 0 {
                    assert!(world.edit([x * CHUNK + 8, 44, z * CHUNK + 8], Block::Glass));
                    meshes = mesh_chunk(&world, &[[Vec2::ZERO; 4]; 20], x, z);
                }
            }
        }
        writer.flush()
    }

    #[test]
    fn poplar_log_end_caps_and_bark_follow_each_axis() {
        let mut tiles = [[Vec2::ZERO; 4]; 8];
        tiles[6] = [vec2(0., 0.), vec2(1., 0.), vec2(1., 1.), vec2(0., 1.)];
        tiles[7] = [vec2(0., 2.), vec2(1., 2.), vec2(1., 3.), vec2(0., 3.)];
        for (axis, log) in [Block::PoplarLogX, Block::PoplarLog, Block::PoplarLogZ]
            .into_iter()
            .enumerate()
        {
            for face in &FACES {
                let uv = face_uv(&tiles, log, face);
                if face.normal[axis] != 0 {
                    assert_eq!(uv, tiles[7]);
                } else {
                    for edge in 0..4 {
                        let next = (edge + 1) % 4;
                        assert_eq!(
                            uv[edge].y != uv[next].y,
                            face.corners[edge][axis] != face.corners[next][axis],
                        );
                    }
                }
            }
        }
    }
}

fn corner_light(world: &World, p: IVec3, normal: IVec3, corner: Vec3) -> f32 {
    let mut sides = [IVec3::ZERO; 2];
    let mut count = 0;
    for axis in 0..3 {
        if normal[axis] == 0 {
            sides[count][axis] = if corner[axis] > 0.5 { 1 } else { -1 };
            count += 1;
        }
    }
    let p = p + normal;
    let a = world.get((p + sides[0]).to_array()).opaque();
    let b = world.get((p + sides[1]).to_array()).opaque();
    let diagonal = world.get((p + sides[0] + sides[1]).to_array()).opaque();
    let occupied = if a && b {
        3
    } else {
        u8::from(a) + u8::from(b) + u8::from(diagonal)
    };
    1.0 - f32::from(occupied) * 0.105
}

fn plant(
    meshes: &mut Vec<Mesh>,
    tile_uvs: &[[Vec2; 4]],
    world: &World,
    point: IVec3,
    block: Block,
) {
    let origin = point.as_vec3();
    if block.wheat_age().is_some() || block.nether_wart_age().is_some() {
        let uv = tile_uvs[block.tile(0)];
        let offset = if block.wheat_age().is_some() { Vec3::Y / 16. } else { Vec3::ZERO };
        for (axis, tangent) in [(Vec3::X, Vec3::Z), (Vec3::Z, Vec3::X)] {
            for width in [0.25, 0.75] {
                let start = origin + axis * width - offset;
                quad(
                    meshes,
                    [
                        start + Vec3::Y,
                        start + tangent + Vec3::Y,
                        start + tangent,
                        start,
                    ],
                    uv,
                    [gray(0.92); 4],
                );
            }
        }
        return;
    }
    if block == Block::ShelfMushroom {
        for normal in [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z] {
            if world.get((point + normal).to_array()).log_axis().is_some() {
                let center = origin + vec3(0.5, 0.0, 0.5) + normal.as_vec3() * 0.47;
                let cross = normal.as_vec3().cross(Vec3::Y) * 0.43;
                let top = Vec3::Y * 0.98;
                quad(
                    meshes,
                    [
                        center + cross + top,
                        center - cross + top,
                        center - cross,
                        center + cross,
                    ],
                    tile_uvs[block.tile(0)],
                    [gray(0.92); 4],
                );
                return;
            }
        }
    }
    for (from, to) in [
        (vec3(0.05, 0., 0.05), vec3(0.95, 0., 0.95)),
        (vec3(0.95, 0., 0.05), vec3(0.05, 0., 0.95)),
    ] {
        let top = Vec3::Y
            * match block {
                Block::RedShrub => 1.15,
                Block::ShortGrass
                | Block::TallGrassLower
                | Block::TallGrassUpper
                | Block::Dandelion
                | Block::Poppy
                | Block::AzureBluet => 1.0,
                Block::BrownMushroom => 1.0,
                block if block.sugar_cane_age().is_some() => 1.0,
                _ => 0.60,
            };
        quad(
            meshes,
            [
                origin + from + top,
                origin + to + top,
                origin + to,
                origin + from,
            ],
            tile_uvs[if block.sugar_cane_age().is_some() {
                rustcraft::world::SUGAR_CANE_BLOCK_TILE
            } else {
                block.tile(0)
            }],
            [gray(0.99), gray(0.99), gray(0.77), gray(0.77)],
        );
    }
}

// North-facing cap and stem UVs from the Java 26.3 age-0 model, in FACES order.
const SHELF_UVS: [[[f32; 4]; 6]; 2] = [
    [
        [5., 3.5, 0., 0.],
        [5., 3.5, 0., 7.],
        [5., 0., 8.5, 1.],
        [5., 1., 8.5, 2.],
        [5., 3., 10., 4.],
        [5., 2., 10., 3.],
    ],
    [
        [3., 9., 0., 7.],
        [3., 9., 0., 11.],
        [5., 4., 7., 4.5],
        [5., 4.5, 7., 5.],
        [5., 5.5, 8., 6.],
        [5., 5., 8., 5.5],
    ],
];

fn shelf_mesh(meshes: &mut Vec<Mesh>, tile: [Vec2; 4], point: IVec3, facing: IVec3) {
    let tile_span = tile[2] - tile[0];
    for (part, (min, max)) in shelf::BOXES.into_iter().enumerate() {
        for (index, face) in FACES.iter().enumerate() {
            if face.normal == IVec3::Z || (part == 1 && face.normal == IVec3::Y) {
                continue;
            }
            let [left, top, right, bottom] = SHELF_UVS[part][index];
            let uv = [
                vec2(left, top),
                vec2(right, top),
                vec2(right, bottom),
                vec2(left, bottom),
            ]
            .map(|uv| tile[0] + tile_span * (uv / 16.));
            let corners = face.corners.map(|corner| {
                let local = min + (max - min) * Vec3::from_array(corner);
                point.as_vec3() + shelf::rotate(local / 16., facing)
            });
            quad(meshes, corners, uv, [gray(face.light); 4]);
        }
    }
}

fn gray(value: f32) -> Color {
    let value = value.min(1.0);
    Color::new(value, value, value, 1.0)
}

fn portal_mesh(meshes: &mut Vec<Mesh>, block: Block, point: IVec3) {
    let center = point.as_vec3() + vec3(0.5, 0., 0.5);
    let fire = block == Block::Fire;
    let u = if fire { 8. } else { 6. };
    let plane = |origin: Vec3, span: Vec3| {
        [origin - span, origin + span, origin + span + Vec3::Y, origin - span + Vec3::Y]
    };
    let uv = [vec2(u, 1.), vec2(u + 1., 1.), vec2(u + 1., 0.), vec2(u, 0.)];
    if let Some(axis) = block.portal_axis() {
        let span = axis.as_vec3() * 0.5;
        let thickness = Vec3::Y.cross(span) * 0.25;
        let front = plane(center + thickness, span);
        let back = plane(center - thickness, -span);
        let tint = Color::from_rgba(255, 255, 255, 254);
        for face in [front, back] {
            quad(meshes, face, uv, [tint; 4]);
        }
    } else {
        for span in [vec3(0.48, 0., 0.48), vec3(-0.48, 0., 0.48)] {
            quad(meshes, plane(center, span), uv, [WHITE; 4]);
        }
    }
}

fn quad(meshes: &mut Vec<Mesh>, corners: [Vec3; 4], uv: [Vec2; 4], colors: [Color; 4]) {
    if meshes.last().is_none_or(|mesh| mesh.vertices.len() >= 8000) {
        meshes.push(Mesh::default());
    }
    let mesh = meshes.last_mut().expect("quad has a mesh");
    let base = mesh.vertices.len() as u16;
    for i in 0..4 {
        mesh.vertices.push(TerrainVertex {
            position: corners[i].to_array(),
            uv: uv[i].to_array(),
            color: colors[i].into(),
        });
    }
    mesh.indices
        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn wire_mesh(
    meshes: &mut Vec<Mesh>,
    tiles: &[[Vec2; 4]],
    sides: [WireSide; 4],
    point: IVec3,
    power: u8,
) {
    let power = f32::from(power) / 15.;
    let red = if power == 0. { 0.3 } else { 0.4 + 0.6 * power };
    let color = Color::new(
        red,
        (power * power * 0.7 - 0.5).max(0.),
        (power * power * 0.6 - 0.7).max(0.),
        1.,
    );
    let origin = point.as_vec3();
    let [north, east, south, west] = sides.map(|side| side != WireSide::None);
    let straight = north && south && !east && !west || east && west && !north && !south;
    for (direction, side) in sides.into_iter().enumerate() {
        if side == WireSide::None {
            continue;
        }
        let rotate = |x, z| match direction {
            0 => (x, z),
            1 => (1. - z, x),
            2 => (1. - x, 1. - z),
            _ => (z, 1. - x),
        };
        let tile = tiles[if direction % 2 == 0 {
            textures::WIRE_LINE_TILE
        } else {
            textures::WIRE_LINE_ALT_TILE
        }];
        let span = tile[2] - tile[0];
        let arm = [(0., 0.), (1., 0.), (1., 0.5), (0., 0.5)];
        let uv = arm.map(|(x, z)| {
            let local = if direction == 1 || direction == 2 {
                vec2(1. - x, 1. - z)
            } else {
                vec2(x, z)
            };
            tile[0] + span * local
        });
        quad(
            meshes,
            arm.map(|(x, z)| {
                let (x, z) = rotate(x, z);
                origin + vec3(x, 0.25 / 16., z)
            }),
            uv,
            [color; 4],
        );
        if side == WireSide::Up {
            let wall = [(0., 1.), (1., 1.), (1., 0.), (0., 0.)];
            quad(
                meshes,
                wall.map(|(x, y)| {
                    let (x, z) = rotate(x, 0.25 / 16.);
                    origin + vec3(x, y, z)
                }),
                tiles[textures::WIRE_LINE_ALT_TILE],
                [color; 4],
            );
        }
    }
    if !straight {
        quad(
            meshes,
            FACES[0]
                .corners
                .map(|[x, _, z]| origin + vec3(x, 0.25 / 16. + 0.001, z)),
            tiles[textures::WIRE_DOT_TILE],
            [color; 4],
        );
    }
}

fn lever_part(lever: LeverState, part: usize) -> (Vec3, Vec3, Mat4) {
    if part == 0 {
        return (vec3(5., 0., 4.), vec3(11., 3., 12.), Mat4::IDENTITY);
    }
    let pivot = vec3(8., 1., 8.);
    let angle = if lever.powered { -45_f32 } else { 45. };
    let tilt = Mat4::from_translation(pivot)
        * Mat4::from_rotation_x(angle.to_radians())
        * Mat4::from_translation(-pivot);
    (vec3(7., 1., 7.), vec3(9., 11., 9.), tilt)
}

fn lever_uv(part: usize, face: usize) -> (usize, [f32; 4]) {
    let uv = if part == 0 {
        match face {
            0 | 1 => [5., 4., 11., 12.],
            2 | 3 => [4., 0., 12., 3.],
            _ => [5., 0., 11., 3.],
        }
    } else if face < 2 {
        [7., 6., 9., 8.]
    } else {
        [7., 6., 9., 16.]
    };
    (
        if part == 0 {
            Block::Cobble.tile(0)
        } else {
            textures::LEVER_TILE
        },
        uv.map(|v| v / 16.),
    )
}

fn plate_uv(normal: IVec3, pressed: bool) -> [f32; 4] {
    if normal.y == 0 {
        [1., 15., 15., if pressed { 15.5 } else { 16. }]
    } else {
        [1., 1., 15., 15.]
    }
}

fn button_uv(normal: IVec3, height: f32, pressed: bool) -> [f32; 4] {
    if normal.y != 0 {
        [5., 6., 11., 10.]
    } else {
        let (left, right) = if normal.x != 0 { (6., 10.) } else { (5., 11.) };
        [left, 16. - height, right, if pressed { 15. } else { 16. }]
    }
}

fn lever_mesh(meshes: &mut Vec<Mesh>, tiles: &[[Vec2; 4]], point: IVec3, lever: LeverState) {
    let mount = lever.transform();
    for part in 0..2 {
        let (min, max, tilt) = lever_part(lever, part);
        for (index, face) in FACES.iter().enumerate() {
            if face.normal == IVec3::NEG_Y {
                continue;
            }
            let (tile, [left, top, right, bottom]) = lever_uv(part, index);
            let texture = tiles[tile];
            let span = texture[2] - texture[0];
            let uv = [
                vec2(left, top),
                vec2(right, top),
                vec2(right, bottom),
                vec2(left, bottom),
            ]
            .map(|uv| texture[0] + span * uv);
            let corners = face.corners.map(|corner| {
                let local = min + (max - min) * Vec3::from_array(corner);
                point.as_vec3() + mount.transform_point3(tilt.transform_point3(local) / 16.)
            });
            quad(meshes, corners, uv, [gray(face.light); 4]);
        }
    }
}

// The model data uses Minecraft's 16-unit block space.
fn projected_block_uv(tile: [Vec2; 4], corners: [Vec3; 4], normal: IVec3) -> [Vec2; 4] {
    let span = tile[2] - tile[0];
    corners.map(|p| {
        let uv = match (normal.x, normal.y, normal.z) {
            (1, 0, 0) => vec2(p.z, 1. - p.y),
            (-1, 0, 0) => vec2(1. - p.z, 1. - p.y),
            (_, y, _) if y != 0 => vec2(p.x, p.z),
            (0, 0, 1) => vec2(1. - p.x, 1. - p.y),
            _ => vec2(p.x, 1. - p.y),
        };
        tile[0] + span * uv
    })
}

fn model_uv(tile: [Vec2; 4], [left, top, right, bottom]: [f32; 4]) -> [Vec2; 4] {
    let span = tile[2] - tile[0];
    let inset = 0.01;
    [
        vec2(left + inset, top + inset),
        vec2(right - inset, top + inset),
        vec2(right - inset, bottom - inset),
        vec2(left + inset, bottom - inset),
    ]
    .map(|uv| tile[0] + span * uv / 16.)
}

fn model_face(face: &Face, min: Vec3, max: Vec3, transform: impl Fn(Vec3) -> Vec3) -> [Vec3; 4] {
    face.corners
        .map(|corner| transform(min + (max - min) * Vec3::from_array(corner)))
}

fn diode_transform(point: IVec3, input: IVec3) -> impl Fn(Vec3) -> Vec3 + Copy {
    // The unrotated Java model faces south, toward the input.
    let input = input.as_vec3();
    let right = vec3(input.z, 0., -input.x);
    let origin = point.as_vec3() + vec3(0.5, 0., 0.5);
    move |local: Vec3| {
        let local = local / 16.;
        origin + right * (local.x - 0.5) + Vec3::Y * local.y + input * (local.z - 0.5)
    }
}

fn diode_base(
    meshes: &mut Vec<Mesh>,
    tiles: &[[Vec2; 4]],
    top: usize,
    transform: impl Fn(Vec3) -> Vec3,
) {
    for face in &FACES {
        let (tile, uv) = match face.normal {
            IVec3::Y => (tiles[top], [0., 0., 16., 16.]),
            IVec3::NEG_Y => continue,
            _ => (tiles[textures::REPEATER_BASE], [0., 14., 16., 16.]),
        };
        quad(
            meshes,
            model_face(face, Vec3::ZERO, vec3(16., 2., 16.), &transform),
            model_uv(tile, uv),
            [gray(face.light); 4],
        );
    }
}

fn repeater_mesh(
    meshes: &mut Vec<Mesh>,
    tiles: &[[Vec2; 4]],
    point: IVec3,
    repeater: RepeaterState,
    locked: bool,
) {
    let transform = diode_transform(point, repeater.input);
    let top = if repeater.powered {
        textures::REPEATER_TOP_ON
    } else {
        textures::REPEATER_TOP
    };
    diode_base(meshes, tiles, top, &transform);

    let torch = tiles[if repeater.powered {
        textures::REPEATER_TORCH_ON
    } else {
        textures::REPEATER_TORCH
    }];
    let track = 7. + (f32::from(repeater.delay) - 1.) * 2.;
    for z in [3., track] {
        if locked && z == track {
            let tile = tiles[Block::Bedrock.tile(0)];
            for face in &FACES {
                let mut uv = match face.normal {
                    IVec3::Y => model_uv(tile, [7., 2., 9., 14.]),
                    IVec3::NEG_Y => continue,
                    IVec3::X | IVec3::NEG_X => model_uv(tile, [6., 7., 8., 9.]),
                    _ => model_uv(tile, [2., 7., 14., 9.]),
                };
                if face.normal == IVec3::Y {
                    uv.rotate_right(1);
                }
                quad(
                    meshes,
                    model_face(face, vec3(2., 2., z - 1.), vec3(14., 4., z + 1.), transform),
                    uv,
                    [gray(face.light); 4],
                );
            }
        } else {
            torch_stem(
                meshes,
                torch,
                vec3(8., 2., z),
                5.,
                repeater.powered,
                false,
                transform,
            );
            if repeater.powered {
                torch_glow(meshes, torch, vec3(8., 6., z), false, transform);
            }
        }
    }
}

fn comparator_mesh(
    meshes: &mut Vec<Mesh>,
    tiles: &[[Vec2; 4]],
    point: IVec3,
    state: ComparatorState,
) {
    let transform = diode_transform(point, state.input);
    let top = if state.powered {
        textures::COMPARATOR_TOP_ON
    } else {
        textures::COMPARATOR_TOP
    };
    diode_base(meshes, tiles, top, &transform);
    for (foot, lit, height) in [
        (vec3(5., 2., 12.), state.powered, 5.),
        (vec3(11., 2., 12.), state.powered, 5.),
        (
            vec3(8., if state.subtract { 2. } else { 0. }, 3.),
            state.subtract,
            5.,
        ),
    ] {
        let tile = tiles[if lit {
            textures::REPEATER_TORCH_ON
        } else {
            textures::REPEATER_TORCH
        }];
        torch_stem(meshes, tile, foot, height, lit, false, &transform);
        if lit {
            torch_glow(
                meshes,
                tile,
                foot + vec3(0., height - 1., 0.),
                false,
                &transform,
            );
        }
    }
}

// Java 26.3 uses a shared 64×64 sheet for the base, lid and latch.
const CHEST_MODEL: [(Vec3, Vec3, [[f32; 4]; 6]); 3] = [
    (
        vec3(1., 0., 1.),
        vec3(15., 10., 15.),
        [
            [28., 19., 42., 33.],
            [14., 19., 28., 33.],
            [28., 33., 42., 43.],
            [0., 33., 14., 43.],
            [42., 33., 56., 43.],
            [14., 33., 28., 43.],
        ],
    ),
    (
        vec3(1., 10., 1.),
        vec3(15., 14., 15.),
        [
            [28., 0., 42., 14.],
            [14., 0., 28., 14.],
            [28., 14., 42., 19.],
            [0., 14., 14., 19.],
            [42., 14., 56., 19.],
            [14., 14., 28., 19.],
        ],
    ),
    (
        vec3(7., 7., 0.),
        vec3(9., 11., 1.),
        [
            [3., 0., 5., 1.],
            [1., 0., 3., 1.],
            [3., 1., 4., 5.],
            [0., 1., 1., 5.],
            [4., 1., 6., 5.],
            [1., 1., 3., 5.],
        ],
    ),
];

fn chest_mesh(
    meshes: &mut Vec<Mesh>,
    tiles: &[[Vec2; 4]],
    point: IVec3,
    facing: IVec3,
    side: Option<ChestSide>,
) {
    let direction = facing.as_vec3();
    let right = vec3(-direction.z, 0., direction.x);
    let origin = point.as_vec3() + vec3(0.5, 0., 0.5);
    let transform =
        |p: Vec3| origin + (right * (p.x - 8.) + Vec3::Y * p.y - direction * (p.z - 8.)) / 16.;
    let (tile, seam) = match side {
        Some(ChestSide::Left) => (textures::CHEST_LEFT_TILE, IVec3::X),
        Some(ChestSide::Right) => (textures::CHEST_RIGHT_TILE, IVec3::NEG_X),
        None => (textures::CHEST_TILE, IVec3::ZERO),
    };
    let tile = tiles[tile];
    for (part, (mut min, mut max, mut uv)) in CHEST_MODEL.into_iter().enumerate() {
        if side.is_some() {
            if part == 2 {
                let x = if seam.x > 0 { 15. } else { 0. };
                min.x = x;
                max.x = x + 1.;
                uv = [
                    [2., 0., 3., 1.],
                    [1., 0., 2., 1.],
                    [2., 1., 3., 5.],
                    [0., 1., 1., 5.],
                    [3., 1., 4., 5.],
                    [1., 1., 2., 5.],
                ];
            } else {
                min.x -= f32::from(seam.x < 0);
                max.x += f32::from(seam.x > 0);
                let [top, bottom] = if part == 0 { [33., 43.] } else { [14., 19.] };
                let upper = if part == 0 { 19. } else { 0. };
                uv = [
                    [29., upper, 44., top],
                    [14., upper, 29., top],
                    [29., top, 43., bottom],
                    [0., top, 14., bottom],
                    [43., top, 58., bottom],
                    [14., top, 29., bottom],
                ];
            }
        }
        for (face, uv) in FACES.iter().zip(uv) {
            // The sealed chest shares a plane between the base and lid.
            if face.normal == seam
                || part == 0 && face.normal == IVec3::Y
                || part == 1 && face.normal == IVec3::NEG_Y
            {
                continue;
            }
            let mut uv = model_uv(tile, uv.map(|v| v / 4.));
            if side.is_some() && part != 2 && face.normal.x == 0 {
                // The joined edge of each Java chest sprite is opposite its local X edge.
                uv.swap(0, 1);
                uv.swap(2, 3);
            }
            quad(
                meshes,
                model_face(face, min, max, transform),
                uv,
                [gray(face.light); 4],
            );
        }
    }
}

fn hopper_mesh(meshes: &mut Vec<Mesh>, tiles: &[[Vec2; 4]], point: IVec3, output: IVec3) {
    let transform = |p| rustcraft::world::hopper_point(point, output, p);
    for (part, (min, max)) in rustcraft::world::hopper_parts(output).enumerate() {
        for face in &FACES {
            if part == 0 && face.normal == IVec3::Y {
                quad(
                    meshes,
                    model_face(face, vec3(2., 10., 2.), vec3(14., 11., 14.), transform),
                    model_uv(tiles[textures::HOPPER_INSIDE], [2., 2., 14., 14.]),
                    [WHITE; 4],
                );
                continue;
            }
            if (part == 1 || part == 2) && face.normal == IVec3::NEG_Y
                || (part == 3 || part == 4) && (face.normal.y < 0 || face.normal.x != 0)
                || part == 5 && face.normal.y > 0
                || part == 6
                    && if output == IVec3::NEG_Y {
                        face.normal.y > 0
                    } else {
                        face.normal == IVec3::Z
                    }
            {
                continue;
            }
            let (tile, uv) = if face.normal.y != 0 {
                let tile = if part <= 4 && face.normal.y > 0 {
                    textures::HOPPER_TOP
                } else {
                    textures::HOPPER_OUTSIDE
                };
                (tile, [min.x, min.z, max.x, max.z])
            } else {
                let (left, right) = if face.normal.x != 0 {
                    (min.z, max.z)
                } else {
                    (min.x, max.x)
                };
                (
                    textures::HOPPER_OUTSIDE,
                    [left, 16. - max.y, right, 16. - min.y],
                )
            };
            quad(
                meshes,
                model_face(face, min, max, transform),
                model_uv(tiles[tile], uv),
                [gray(face.light); 4],
            );
        }
    }
}

fn cauldron_mesh(meshes: &mut ChunkMeshes, tiles: &[[Vec2; 4]], point: IVec3, level: u8) {
    let origin = point.as_vec3();
    for (index, (min, max)) in cauldron_boxes(point).enumerate() {
        for face in &FACES {
            let normal = face.normal;
            if index == 0 && normal == IVec3::Y {
                let inner_min = origin + vec3(2., 4., 2.) / 16.;
                let inner_max = origin + vec3(14., 4., 14.) / 16.;
                quad(
                    &mut meshes.solid,
                    model_face(face, inner_min, inner_max, |p| p),
                    model_uv(tiles[textures::CAULDRON_INNER], [2., 2., 14., 14.]),
                    [gray(face.light); 4],
                );
                continue;
            }
            let vertices = model_face(face, min, max, |p| p);
            let (tile, uv) = if normal.y == 0 {
                let low = (min - origin) * 16.;
                let high = (max - origin) * 16.;
                let (left, right) = if normal.x == 0 {
                    (low.x, high.x)
                } else {
                    (low.z, high.z)
                };
                (
                    textures::CAULDRON_SIDE,
                    [left, 16. - high.y, right, 16. - low.y],
                )
            } else {
                let tile = if normal.y > 0 {
                    textures::CAULDRON_TOP
                } else {
                    textures::CAULDRON_BOTTOM
                };
                (
                    tile,
                    [
                        (min.x - origin.x) * 16.,
                        (min.z - origin.z) * 16.,
                        (max.x - origin.x) * 16.,
                        (max.z - origin.z) * 16.,
                    ],
                )
            };
            quad(
                &mut meshes.solid,
                vertices,
                model_uv(tiles[tile], uv),
                [gray(face.light); 4],
            );
        }
    }
    if level != 0 {
        let height = (6. + f32::from(level) * 3.) / 16.;
        let low = origin + vec3(2. / 16., height, 2. / 16.);
        let high = origin + vec3(14. / 16., height, 14. / 16.);
        quad(
            &mut meshes.blended,
            model_face(&FACES[0], low, high, |p| p),
            model_uv(tiles[Block::Water.tile(0)], [2., 2., 14., 14.]),
            [WHITE; 4],
        );
    }
}

fn torch_stem(
    meshes: &mut Vec<Mesh>,
    tile: [Vec2; 4],
    foot: Vec3,
    height: f32,
    lit: bool,
    draw_bottom: bool,
    transform: impl Fn(Vec3) -> Vec3,
) {
    for face in &FACES {
        let uv = match face.normal {
            IVec3::Y => [7., 6., 9., 8.],
            IVec3::NEG_Y if draw_bottom => [7., 13., 9., 15.],
            IVec3::NEG_Y => continue,
            _ => [7., 6., 9., 6. + height],
        };
        let min = foot + vec3(-1., 0., -1.);
        let max = foot + vec3(1., height, 1.);
        let color = if lit { WHITE } else { gray(face.light) };
        quad(
            meshes,
            model_face(face, min, max, &transform),
            model_uv(tile, uv),
            [color; 4],
        );
    }
}

fn torch_glow(
    meshes: &mut Vec<Mesh>,
    tile: [Vec2; 4],
    center: Vec3,
    wall: bool,
    transform: impl Fn(Vec3) -> Vec3,
) {
    let colors = [Color::from_rgba(255, 255, 255, 254); 4];
    let java_uv = [[8., 5.], [7., 5.], [9., 7.], [6., 7.], [9., 6.], [6., 6.]];
    let radius = Vec3::splat(1.5);
    for (index, face) in FACES.iter().enumerate() {
        let side = -face.normal.as_vec3();
        let face_center = center + side * 1.5;
        let extent = radius * (Vec3::ONE - side.abs());
        let [u, v] = if wall { [6., 5.] } else { java_uv[index] };
        quad(
            meshes,
            model_face(face, face_center - extent, face_center + extent, &transform),
            model_uv(tile, [u, v, u + 1., v + 1.]),
            colors,
        );
    }
}

fn torch_mesh(meshes: &mut Vec<Mesh>, tiles: &[[Vec2; 4]], point: IVec3, torch: TorchState) {
    let tile = tiles[if torch.lit {
        textures::REPEATER_TORCH_ON
    } else {
        textures::REPEATER_TORCH
    }];
    let origin = point.as_vec3();
    let floor = torch.mount == IVec3::Y;
    let normal = torch.mount.as_vec3();
    let right = vec3(-normal.z, 0., normal.x);
    let tilt = Mat4::from_rotation_z(-22.5_f32.to_radians());
    let transform = |local: Vec3| {
        if floor {
            origin + local / 16.
        } else {
            let tilted = tilt.transform_vector3(local - vec3(0., 3.5, 8.));
            origin + vec3(0.5, 3.5 / 16., 0.5) - normal * 0.5
                + (normal * tilted.x + Vec3::Y * tilted.y + right * tilted.z) / 16.
        }
    };
    let foot = if floor {
        vec3(8., 0., 8.)
    } else {
        vec3(0., 3.5, 8.)
    };
    torch_stem(meshes, tile, foot, 10., torch.lit, !floor, transform);
    if torch.lit {
        let center = if floor {
            vec3(8., 9., 8.)
        } else {
            vec3(0., 12.5, 8.)
        };
        torch_glow(meshes, tile, center, !floor, transform);
    }
}

pub fn highlight(p: IVec3, block: Block) {
    if let Some((min, max)) = block.farm_outline(p).or_else(|| block.slab_outline(p)) {
        highlight_box(min, max);
    } else if let Some(output) = block.hopper_output() {
        for (min, max) in rustcraft::world::hopper_boxes(p, output) {
            highlight_box(min, max);
        }
    } else if block.chest_facing().is_some() {
        let (min, max) = chest_box(p, block);
        highlight_box(min, max);
    } else if let Some(facing) = block.shelf_facing() {
        for (min, max) in shelf::boxes(p, facing) {
            highlight_box(min, max);
        }
    } else if let Some(plate) = block.plate_state() {
        let (min, max) = plate.outline(p);
        highlight_box(min, max);
    } else if let Some(button) = block.button_state() {
        let (min, max) = button.outline(p);
        highlight_box(min, max);
    } else if let Some(lever) = block.lever_state() {
        let (min, max) = lever.outline(p);
        highlight_box(min, max);
    } else if let Some(torch) = block.torch_state() {
        let (min, max) = torch.outline(p);
        highlight_box(min, max);
    } else if block.wire_power().is_some() {
        highlight_box(p.as_vec3(), p.as_vec3() + vec3(1., 1. / 16., 1.));
    } else if block.repeater_state().is_some() || block.comparator_state().is_some() {
        highlight_box(p.as_vec3(), p.as_vec3() + vec3(1., 2. / 16., 1.));
    } else {
        highlight_box(p.as_vec3(), p.as_vec3() + Vec3::ONE);
    }
}

fn highlight_box(min: Vec3, max: Vec3) {
    let min = min - Vec3::splat(0.006);
    let max = max + Vec3::splat(0.006);
    let color = Color::new(0.99, 0.91, 0.65, 0.91);
    for axis in 0..3 {
        for a in [0, 1] {
            for b in [0, 1] {
                let mut from = min;
                let mut to = max;
                let one = (axis + 1) % 3;
                let two = (axis + 2) % 3;
                from[one] = if a == 0 { min[one] } else { max[one] };
                from[two] = if b == 0 { min[two] } else { max[two] };
                to[one] = from[one];
                to[two] = from[two];
                draw_line_3d(from, to, color);
            }
        }
    }
}

fn terrain_shader(graphics: &mut dyn RenderingBackend) -> Result<ShaderId, ShaderError> {
    graphics.new_shader(
        ShaderSource::Glsl {
            vertex: r#"#version 100
                attribute vec3 position;
                attribute vec2 texcoord;
                attribute vec4 color0;
                uniform mat4 Projection;
                uniform vec4 WaterAtlas;
                uniform vec2 Wind;
                varying vec3 point;
                varying vec2 uv;
                varying vec4 tint;
                void main() {
                    vec4 world = vec4(position, 1.0);
                    // World-space wind keeps shared vertices aligned across adjacent leaf blocks.
                    vec2 tile = floor(texcoord * WaterAtlas.xy);
                    bool leaf = (tile.x == 3.0 && tile.y == 1.0)
                             || (tile.x == 2.0 && tile.y == 37.0);
                    if (Wind.y > 0.0 && leaf) {
                        float gust = sin(position.x * 0.41 + position.z * 0.28 + Wind.x * 1.35);
                        float ripple = sin(position.z * 0.92 - position.y * 0.48 + Wind.x * 2.3);
                        world.x += Wind.y * (0.75 * gust + 0.25 * ripple);
                        world.y += Wind.y * 0.28 * ripple;
                        world.z += Wind.y * 0.55 * gust;
                    }
                    gl_Position = Projection * world;
                    point = world.xyz;
                    uv = texcoord;
                    tint = color0 / 255.0;
                }"#,
            fragment: r#"#version 100
                precision highp float;
                uniform sampler2D Texture;
                uniform vec3 Eye;
                uniform float Submerged;
                uniform float DrawDistance;
                uniform float WaterTime;
                uniform vec4 WaterAtlas;
                varying vec3 point;
                varying vec2 uv;
                varying vec4 tint;
                uniform vec2 PortalAtlas;
                void main() {
                    vec2 sampleUV = uv;
                    if (uv.x > 5.5) {
                        bool fire = uv.x > 7.5;
                        float frame = mod(floor(WaterTime * 20.0), WaterAtlas.w);
                        float tile = (fire ? PortalAtlas.y : PortalAtlas.x) + frame;
                        vec2 origin = vec2(mod(tile, WaterAtlas.x), floor(tile / WaterAtlas.x));
                        vec2 local = uv - vec2(fire ? 8.0 : 6.0, 0.0);
                        sampleUV = (origin + mix(vec2(0.002), vec2(0.998), local)) / WaterAtlas.xy;
                    } else if (uv.x > 1.5) {
                        bool flowing = uv.x > 3.5;
                        float frames = WaterAtlas.w;
                        float frame = mod(floor(WaterTime * (flowing ? 20.0 : 10.0)), frames);
                        float tile = WaterAtlas.z + (flowing ? frames : 0.0) + frame;
                        vec2 origin = vec2(mod(tile, WaterAtlas.x), floor(tile / WaterAtlas.x));
                        vec2 local = uv - vec2(flowing ? 4.0 : 2.0, 0.0);
                        sampleUV = (origin + mix(vec2(0.002), vec2(0.998), local)) / WaterAtlas.xy;
                    }
                    vec4 texel = texture2D(Texture, sampleUV);
                    // Alpha 254 marks the meshes that render only outward-facing sides.
                    if (texel.a < 0.09 || (tint.a < 0.998 && !gl_FrontFacing)) discard;
                    float depth = length(point - Eye);
                    float inWater = 1.0 - abs(Submerged - 1.0);
                    float inNether = step(1.5, Submerged);
                    float fog = mix(smoothstep(DrawDistance * 0.4375, DrawDistance - 1.0, depth), smoothstep(1.0, 22.0, depth), inWater);
                    fog = mix(fog, smoothstep(10.0, min(96.0, DrawDistance), depth), inNether);
                    vec3 atmosphere = mix(vec3(0.76, 0.86, 0.80), vec3(0.20, 0.43, 0.48), inWater);
                    atmosphere = mix(atmosphere, vec3(0.26, 0.10, 0.09), inNether);
                    gl_FragColor = vec4(mix(texel.rgb * tint.rgb, atmosphere, fog), texel.a);
                }"#,
        },
        ShaderMeta {
            images: vec!["Texture".to_owned()],
            uniforms: UniformBlockLayout {
                uniforms: vec![
                    UniformDesc::new("Projection", UniformType::Mat4),
                    UniformDesc::new("Eye", UniformType::Float3),
                    UniformDesc::new("Submerged", UniformType::Float1),
                    UniformDesc::new("DrawDistance", UniformType::Float1),
                    UniformDesc::new("WaterTime", UniformType::Float1),
                    UniformDesc::new("WaterAtlas", UniformType::Float4),
                    UniformDesc::new("Wind", UniformType::Float2),
                    UniformDesc::new("PortalAtlas", UniformType::Float2),
                ],
            },
        },
    )
}

fn terrain_pipeline(
    graphics: &mut dyn RenderingBackend,
    shader: ShaderId,
    blended: bool,
) -> Pipeline {
    graphics.new_pipeline(
        &[BufferLayout {
            stride: std::mem::size_of::<TerrainVertex>() as i32,
            ..Default::default()
        }],
        &[
            VertexAttribute::new("position", VertexFormat::Float3),
            VertexAttribute::new("texcoord", VertexFormat::Float2),
            VertexAttribute::new("color0", VertexFormat::Byte4),
        ],
        shader,
        PipelineParams {
            depth_test: if blended {
                Comparison::Less
            } else {
                Comparison::LessOrEqual
            },
            depth_write: !blended,
            color_blend: blended.then(|| {
                BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )
            }),
            ..Default::default()
        },
    )
}
