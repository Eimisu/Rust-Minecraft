use bevy::app::PluginsState;
use bevy::asset::RenderAssetUsages;
use bevy::camera::{RenderTarget, ScalingMode};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::mesh::allocator::MeshAllocator;
use bevy::render::pipelined_rendering::PipelinedRenderingPlugin;
use bevy::render::render_resource::{BufferId, Face, PollType, TextureFormat};
use bevy::render::renderer::{RenderAdapterInfo, RenderDevice};
use bevy::render::settings::{Backends, RenderCreation, WgpuSettings};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::render::view::{DebandDither, NoIndirectDrawing};
use bevy::render::{RenderApp, RenderPlugin};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use rustcraft_render_probe::chunk_fixture::{
    ChunkMeshes, HEIGHT, PHASES, WIDTH, checksum, load_meshes,
};
use std::collections::BTreeSet;
use std::error::Error;
use std::io;
use std::ops::Range;
use std::path::Path;
use std::time::{Duration, Instant};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type MeshAddress = (BufferId, Range<u32>, BufferId, Range<u32>);

#[derive(Resource, Default)]
struct Captured(Option<u64>);

fn probe_app() -> Result<App> {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(RenderPlugin {
                render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
                    backends: Some(Backends::METAL),
                    ..default()
                })),
                synchronous_pipeline_compilation: true,
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<PipelinedRenderingPlugin>(),
    )
    .insert_resource(ClearColor(Color::BLACK))
    .init_resource::<Captured>();
    let deadline = Instant::now() + Duration::from_secs(12);
    while app.plugins_state() == PluginsState::Adding {
        if Instant::now() >= deadline {
            return Err(io::Error::other("Bevy renderer did not initialize").into());
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    app.finish();
    app.cleanup();
    Ok(app)
}

fn bevy_mesh(data: &rustcraft_render_probe::chunk_fixture::Mesh) -> Mesh {
    let positions: Vec<_> = data
        .vertices
        .chunks_exact(16)
        .map(|vertex| {
            let point = |offset| {
                let bytes = [
                    vertex[offset],
                    vertex[offset + 1],
                    vertex[offset + 2],
                    vertex[offset + 3],
                ];
                f32::from_le_bytes(bytes)
            };
            let (x, y, z) = (point(0), point(4), point(8));
            // Match the wgpu test's affine projection with Bevy's reverse depth camera.
            [
                (x - 96.0) / 38.0 * WIDTH as f32 / HEIGHT as f32,
                (y - 26.0 - (z - 80.0) * 0.65) / 28.0,
                1.0 - (0.55 + (z - 80.0) * 0.008 - y * 0.006),
            ]
        })
        .collect();
    let colors: Vec<[f32; 4]> = data
        .vertices
        .chunks_exact(16)
        .map(|vertex| {
            [
                f32::from(vertex[12]) / 255.0,
                f32::from(vertex[13]) / 255.0,
                f32::from(vertex[14]) / 255.0,
                f32::from(vertex[15]) / 255.0,
            ]
        })
        .collect();
    let indices = data
        .indices
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    let normals = vec![[0.0, 0.0, 1.0]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(Indices::U16(indices))
}

fn install(
    world: &mut World,
    chunks: &ChunkMeshes,
    revision: u32,
    materials: &[Handle<StandardMaterial>; 2],
) -> Vec<(Entity, AssetId<Mesh>)> {
    let mut installed = Vec::new();
    for (&(_, _, candidate), meshes) in chunks {
        if candidate == revision {
            for mesh in meshes {
                let handle = world.resource_mut::<Assets<Mesh>>().add(bevy_mesh(mesh));
                let id = handle.id();
                let entity = world
                    .spawn((
                        Mesh3d(handle),
                        MeshMaterial3d(materials[usize::from(mesh.blend)].clone()),
                    ))
                    .id();
                installed.push((entity, id));
            }
        }
    }
    installed
}

fn wait_update(app: &mut App) -> Result<()> {
    app.update();
    app.world()
        .resource::<RenderDevice>()
        .wgpu_device()
        .poll(PollType::Wait {
            submission_index: None,
            timeout: Some(Duration::from_secs(5)),
        })?;
    Ok(())
}

fn capture(app: &mut App, target: &Handle<Image>) -> Result<u64> {
    app.world_mut()
        .spawn(Screenshot::image(target.clone()))
        .observe(
            |event: On<ScreenshotCaptured>, mut output: ResMut<Captured>| {
                output.0 = event.image.data.as_deref().map(checksum);
            },
        );
    for _ in 0..8 {
        wait_update(app)?;
        if let Some(image) = app.world_mut().resource_mut::<Captured>().0.take() {
            return Ok(image);
        }
    }
    Err(io::Error::other("Bevy screenshot readback did not complete").into())
}

fn run(path: &Path) -> Result<()> {
    let chunks = load_meshes(path)?;
    let mut app = probe_app()?;
    let info = app.world().resource::<RenderAdapterInfo>();
    println!("adapter={:?} backend={:?}", info.name, info.backend);
    let world = app.world_mut();
    let mut image = Image::new_target_texture(WIDTH, HEIGHT, TextureFormat::Rgba8UnormSrgb, None);
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let target = world.resource_mut::<Assets<Image>>().add(image);
    world.spawn((
        Camera3d::default(),
        RenderTarget::Image(target.clone().into()),
        Transform::from_xyz(0.0, 0.0, 1.0),
        Projection::Orthographic(OrthographicProjection {
            near: 0.0,
            far: 1.0,
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 2.0,
            },
            ..OrthographicProjection::default_3d()
        }),
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        NoIndirectDrawing,
    ));
    let materials = [AlphaMode::Opaque, AlphaMode::Blend].map(|alpha_mode| {
        world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                unlit: true,
                alpha_mode,
                cull_mode: None::<Face>,
                ..default()
            })
    });
    let mut installed = Vec::new();
    let mut retired = Vec::new();
    let mut addresses = Vec::new();
    for (phase, revision) in PHASES {
        if revision.is_some() || matches!(phase, "unload" | "shutdown") {
            let world = app.world_mut();
            for (entity, id) in installed.drain(..) {
                world.despawn(entity);
                world.resource_mut::<Assets<Mesh>>().remove(id);
                retired.push(id);
            }
        }
        if let Some(revision) = revision {
            installed = install(app.world_mut(), &chunks, revision, &materials);
        }
        // Let asset events reach the render world before requesting this phase's first image.
        for _ in 0..4 {
            wait_update(&mut app)?;
        }
        let frames = if phase == "reuse" { 12 } else { 1 };
        let mut first_image = None;
        let mut reused = true;
        let mut accounted = (0, 0);
        for _ in 0..frames {
            let image = capture(&mut app, &target)?;
            if *first_image.get_or_insert(image) != image {
                return Err(io::Error::other("Bevy static GPU readback changed").into());
            }
            let render_world = app.sub_app(RenderApp).world();
            let allocator = render_world.resource::<MeshAllocator>();
            if retired.iter().any(|id| {
                allocator.mesh_vertex_slice(id).is_some()
                    || allocator.mesh_index_slice(id).is_some()
            }) {
                return Err(
                    io::Error::other("Bevy retained an allocation for a retired mesh").into(),
                );
            }
            let current: Vec<MeshAddress> = installed
                .iter()
                .map(|&(_, id)| {
                    let vertices = allocator.mesh_vertex_slice(&id)?;
                    let indices = allocator.mesh_index_slice(&id)?;
                    Some((
                        vertices.buffer.id(),
                        vertices.range,
                        indices.buffer.id(),
                        indices.range,
                    ))
                })
                .collect::<Option<_>>()
                .ok_or_else(|| io::Error::other("mesh allocations did not arrive"))?;
            if phase == "reuse" {
                reused &= current == addresses;
            }
            accounted = (
                current
                    .iter()
                    .flat_map(|address| [address.0, address.2])
                    .collect::<BTreeSet<_>>()
                    .len(),
                render_world
                    .resource::<RenderDevice>()
                    .wgpu_device()
                    .get_internal_counters()
                    .hal
                    .buffers
                    .read(),
            );
            addresses = current;
        }
        println!(
            "phase={phase} meshes={} frames={frames} stable_allocations={reused} shared_buffers={} metal_buffers={} image={:016x}",
            installed.len(),
            accounted.0,
            accounted.1,
            first_image.ok_or_else(|| io::Error::other("no frame captured"))?
        );
    }
    Ok(())
}

fn main() -> Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::other("usage: bevy_chunk_probe <production mesh fixture>"))?;
    run(Path::new(&path))
}
