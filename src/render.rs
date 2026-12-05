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
use rustcraft::shelf;
use rustcraft::simulation::{MAX_BREAK_PARTICLES, Simulation};
use rustcraft::world::{Block, CHUNK, HEIGHT, World, hash};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

const CHUNK_RADIUS: f32 = 11.32;
pub const DEFAULT_DRAW_DISTANCE: f32 = 64.0;
const BUILDS_PER_FRAME: usize = 4;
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

pub struct Renderer {
    pub atlas: Texture2D,
    hand_skin: Texture2D,
    hand_buffers: Option<(BufferId, BufferId)>,
    hand_vertices: Vec<TerrainVertex>,
    water_bucket: Option<Texture2D>,
    tile_uvs: Vec<[Vec2; 4]>,
    shader: ShaderId,
    solid: Pipeline,
    blended: Pipeline,
    opengl: bool,
    chunks: BTreeMap<(i32, i32), CachedChunk>,
    particle_vertices: Vec<TerrainVertex>,
    particle_buffers: Option<(BufferId, BufferId)>,
    draw_distance: f32,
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
        let atlas = Texture2D::from_image(&textures::atlas()?);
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
        Ok(Self {
            atlas,
            hand_skin,
            hand_buffers: None,
            hand_vertices: Vec::new(),
            water_bucket,
            tile_uvs,
            shader,
            solid: terrain_pipeline(graphics, shader, false),
            blended: terrain_pipeline(graphics, shader, true),
            opengl: graphics.info().backend == Backend::OpenGl,
            chunks: BTreeMap::new(),
            particle_vertices: Vec::new(),
            particle_buffers: None,
            draw_distance: DEFAULT_DRAW_DISTANCE,
            log_updates: crate::m0::logging(),
        })
    }

    pub fn draw_first_person_item(&mut self, block: Block, swing: f32, view_forward: Vec3) {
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
        } else {
            let pose = Mat4::from_translation(vec3(
                0.56 - 0.4 * sweep,
                -0.52 + 0.2 * lift,
                -0.72 - 0.2 * forward,
            )) * Mat4::from_rotation_y((45.0 - 20.0 * roll).to_radians())
                * Mat4::from_rotation_z((-20.0 * sweep).to_radians())
                * Mat4::from_rotation_x((-80.0 * sweep).to_radians());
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
                        -1 => uv.rotate_right(1),
                        _ => uv = [uv[1], uv[0], uv[3], uv[2]],
                    }
                    directional_tint(pose.transform_vector3(face.normal.as_vec3()), lights)
                };
                for (corner, uv) in face.corners.into_iter().zip(uv) {
                    let position =
                        pose.transform_point3((Vec3::from_array(corner) - Vec3::splat(0.5)) * 0.4);
                    self.hand_vertices.push(TerrainVertex {
                        position: position.to_array(),
                        uv: uv.to_array(),
                        color: [tint, tint, tint, 255],
                    });
                }
            }
        }

        let mut context = unsafe { get_internal_gl() };
        context.flush();
        let graphics = context.quad_context;
        let (vertices, indices) = *self
            .hand_buffers
            .get_or_insert_with(|| quad_buffers(graphics, 12));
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

    pub fn draw(&mut self, eye: Vec3, direction: Vec3, underwater: bool, simulation: &Simulation) {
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
                let uv = self.tile_uvs[material.tile(0)];
                let span = uv[2] - uv[0];
                let start = uv[0] + span * particle.sample;
                let half_size = particle.half_size;
                for corner in [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y] {
                    let offset =
                        (right * (2.0 * corner.x - 1.0) + up * (1.0 - 2.0 * corner.y)) * half_size;
                    self.particle_vertices.push(TerrainVertex {
                        position: (position + offset).to_array(),
                        uv: (start + span * corner * 0.25).to_array(),
                        color: [153, 153, 153, 255],
                    });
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
            submerged: if underwater { 1.0 } else { 0.0 },
            draw_distance: self.draw_distance,
        };
        let graphics = context.quad_context;
        let particles = if self.particle_vertices.is_empty() {
            None
        } else {
            let (vertices, indices) = *self
                .particle_buffers
                .get_or_insert_with(|| quad_buffers(graphics, MAX_BREAK_PARTICLES));
            graphics.buffer_update(vertices, BufferSource::slice(&self.particle_vertices));
            Some((
                vertices,
                indices,
                (self.particle_vertices.len() / 4 * 6) as i32,
            ))
        };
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
                let uv = face_uv(&self.tile_uvs, Block::Sand, face);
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
        if let Some((vertices, indices)) = self.particle_buffers.take() {
            graphics.delete_buffer(vertices);
            graphics.delete_buffer(indices);
        }
        if let Some((vertices, indices)) = self.hand_buffers.take() {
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
    let min = vec3(-3.0, -2.0, -2.0) - Vec3::splat(inflate);
    let size = vec3(4.0, 12.0, 4.0) + Vec3::splat(2.0 * inflate);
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
        ([5, 4, 0, 1], [44., 0., 48., 4.], Vec3::NEG_Y),
        ([2, 3, 7, 6], [48., 4., 52., 0.], Vec3::Y),
        ([0, 4, 7, 3], [40., 4., 44., 16.], Vec3::NEG_X),
        ([1, 0, 3, 2], [44., 4., 48., 16.], Vec3::NEG_Z),
        ([5, 1, 2, 6], [48., 4., 52., 16.], Vec3::X),
        ([4, 5, 6, 7], [52., 4., 56., 16.], Vec3::Z),
    ] {
        let normal = pose.transform_vector3(normal);
        let tint = directional_tint(normal, lights);
        let uv = [[right, top], [left, top], [left, bottom], [right, bottom]];
        for (corner, [u, v]) in quad.into_iter().zip(uv) {
            vertices.push(TerrainVertex {
                position: points[corner],
                uv: [u / 64.0, (v + texture_y) / 64.0],
                color: [tint, tint, tint, 255],
            });
        }
    }
}

fn directional_tint(normal: Vec3, lights: [Vec3; 2]) -> u8 {
    let diffuse = normal.dot(lights[0]).max(0.0) + normal.dot(lights[1]).max(0.0);
    ((0.4 + 0.6 * diffuse).min(1.0) * 255.0).round() as u8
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
}

fn chunk_center(x: i32, z: i32) -> Vec2 {
    vec2(
        (x * CHUNK + CHUNK / 2) as f32,
        (z * CHUNK + CHUNK / 2) as f32,
    )
}

fn mesh_chunk(world: &World, tile_uvs: &[[Vec2; 4]], cx: i32, cz: i32) -> ChunkMeshes {
    let mut meshes = ChunkMeshes::default();
    for z in cz * CHUNK..(cz + 1) * CHUNK {
        for y in 0..HEIGHT {
            for x in cx * CHUNK..(cx + 1) * CHUNK {
                let point = ivec3(x, y, z);
                let block = world.get(point.to_array());
                if block == Block::Air {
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
                if block.plant() {
                    plant(&mut meshes.solid, tile_uvs, world, point, block);
                    continue;
                }
                let water = block.water_level().is_some();
                let blended = water || block == Block::Glass;
                let group = if blended {
                    &mut meshes.blended
                } else {
                    &mut meshes.solid
                };
                let mut variation = None;
                let mut water_corners = None;
                for face in &FACES {
                    let next = world.get((point + face.normal).to_array());
                    if next.opaque()
                        || next == block
                        || (water && (next == Block::Glass || next.water_level().is_some()))
                    {
                        continue;
                    }
                    let variation = *variation.get_or_insert_with(|| {
                        0.94 + (hash(world.seed(), x, y, z) % 13) as f32 * 0.008
                    });
                    let corners = face.corners.map(Vec3::from_array);
                    let positions = corners.map(|mut vertex| {
                        if water && vertex.y == 1.0 {
                            let heights = water_corners.get_or_insert_with(|| {
                                std::array::from_fn::<_, 4, _>(|index| {
                                    let x = index as i32 % 2;
                                    let z = index as i32 / 2;
                                    water_corner(world, point + ivec3(x, 0, z))
                                })
                            });
                            vertex.y = heights[vertex.x as usize + 2 * vertex.z as usize];
                        }
                        point.as_vec3() + vertex
                    });
                    let colors = corners.map(|corner| {
                        let ambient = if block == Block::Light {
                            1.0
                        } else {
                            variation * face.light * corner_light(world, point, face.normal, corner)
                        };
                        gray(ambient)
                    });
                    quad(group, positions, face_uv(tile_uvs, block, face), colors);
                }
            }
        }
    }
    meshes
}

fn water_corner(world: &World, corner: IVec3) -> f32 {
    let mut height = 0.0;
    let mut weight = 0.0;
    for offset in [
        IVec3::ZERO,
        IVec3::NEG_X,
        IVec3::NEG_Z,
        IVec3::NEG_X + IVec3::NEG_Z,
    ] {
        let cell = (corner + offset).to_array();
        let sample = world.water_height(cell);
        if sample == 1.0 {
            return 1.0;
        }
        if !world.get(cell).solid() {
            let contribution = if sample >= 0.8 { 10.0 } else { 1.0 };
            height += sample * contribution;
            weight += contribution;
        }
    }
    height / weight.max(1.0_f32)
}

fn face_uv(tile_uvs: &[[Vec2; 4]], block: Block, face: &Face) -> [Vec2; 4] {
    let Some(axis) = block.log_axis() else {
        return tile_uvs[block.tile(face.normal.y)];
    };
    if face.normal[axis] != 0 {
        return tile_uvs[7];
    }
    let mut bark = tile_uvs[6];
    // The bark image's vertical coordinate follows the log's length.
    if face.corners[0][axis] != face.corners[1][axis] {
        bark.rotate_right(1);
    }
    bark
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let top = Vec3::Y * if block == Block::RedShrub { 1.15 } else { 0.60 };
        quad(
            meshes,
            [
                origin + from + top,
                origin + to + top,
                origin + to,
                origin + from,
            ],
            tile_uvs[block.tile(0)],
            [gray(0.99), gray(0.99), gray(0.77), gray(0.77)],
        );
    }
}

fn shelf_mesh(meshes: &mut Vec<Mesh>, tile: [Vec2; 4], point: IVec3, facing: IVec3) {
    // North-facing cap and stem UVs from the Java 26.3 age-0 model, in FACES order.
    let areas = [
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
    let tile_span = tile[2] - tile[0];
    for (part, (min, max)) in shelf::BOXES.into_iter().enumerate() {
        for (index, face) in FACES.iter().enumerate() {
            if face.normal == IVec3::Z || (part == 1 && face.normal == IVec3::Y) {
                continue;
            }
            let [left, top, right, bottom] = areas[part][index];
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

pub fn highlight(p: IVec3, block: Block) {
    if let Some(facing) = block.shelf_facing() {
        for (min, max) in shelf::boxes(p, facing) {
            highlight_box(min, max);
        }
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
                varying vec3 point;
                varying vec2 uv;
                varying vec4 tint;
                void main() {
                    vec4 world = vec4(position, 1.0);
                    gl_Position = Projection * world;
                    point = world.xyz;
                    uv = texcoord;
                    tint = color0 / 255.0;
                }"#,
            fragment: r#"#version 100
                precision mediump float;
                uniform sampler2D Texture;
                uniform vec3 Eye;
                uniform float Submerged;
                uniform float DrawDistance;
                varying vec3 point;
                varying vec2 uv;
                varying vec4 tint;
                void main() {
                    vec4 texel = texture2D(Texture, uv);
                    if (texel.a < 0.09) discard;
                    float depth = length(point - Eye);
                    float fog = mix(smoothstep(DrawDistance * 0.4375, DrawDistance - 1.0, depth), smoothstep(1.0, 22.0, depth), Submerged);
                    vec3 atmosphere = mix(vec3(0.76, 0.86, 0.80), vec3(0.20, 0.43, 0.48), Submerged);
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
