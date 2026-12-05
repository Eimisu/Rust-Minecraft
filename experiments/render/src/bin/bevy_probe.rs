use bevy::asset::RenderAssetUsages;
use bevy::camera::ScalingMode;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::settings::{Backends, RenderCreation, WgpuSettings};
use bevy::render::view::{DebandDither, NoIndirectDrawing};
use bevy::window::{PresentMode, PrimaryWindow, WindowResolution};
use rustcraft_render_probe::{
    BACKGROUND, CAMERA_FAR, CAMERA_Z, Frames, HEIGHT, OPAQUE, QUAD_VERTEX_COUNT, WIDTH, glass,
    quad_positions,
};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const RETINA_SCALE: u32 = 2;

#[derive(Resource)]
struct Probe {
    output: PathBuf,
    frames: Frames,
}

#[derive(Component)]
struct Glass;

fn main() -> AppExit {
    let Some(output) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage: bevy_probe <new-frames.csv>");
        return AppExit::error();
    };
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "RustCraft Metal Probe — Bevy".into(),
                        // Bevy passes these dimensions as logical points during window creation.
                        resolution: WindowResolution::new(
                            WIDTH / RETINA_SCALE,
                            HEIGHT / RETINA_SCALE,
                        ),
                        present_mode: PresentMode::Fifo,
                        ..default()
                    }),
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
                        backends: Some(Backends::METAL),
                        ..default()
                    })),
                    ..default()
                }),
        )
        .insert_resource(ClearColor(linear_color(BACKGROUND)))
        .insert_resource(Probe {
            output,
            frames: Frames::default(),
        })
        .add_systems(Startup, setup)
        .add_systems(Update, frame)
        .run()
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    window: Single<&Window, With<PrimaryWindow>>,
    adapter: Res<RenderAdapterInfo>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, CAMERA_Z),
        Projection::Orthographic(OrthographicProjection {
            near: 0.0,
            far: CAMERA_FAR,
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 2.0,
            },
            ..OrthographicProjection::default_3d()
        }),
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        // The probe's non-indexed quads render through the direct path on Metal.
        NoIndirectDrawing,
    ));
    for layer in OPAQUE.into_iter().chain([glass(Duration::ZERO)]) {
        let transparent = layer.color[3] < 1.0;
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            quad_positions(layer.size).to_vec(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_NORMAL,
            vec![[0.0, 0.0, 1.0]; QUAD_VERTEX_COUNT],
        );
        let mut entity = commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: linear_color(layer.color),
                unlit: true,
                alpha_mode: if transparent {
                    AlphaMode::Blend
                } else {
                    AlphaMode::Opaque
                },
                ..default()
            })),
            Transform::from_translation(Vec3::from_array(layer.center)),
        ));
        if transparent {
            entity.insert(Glass);
        }
    }
    report_surface("probe_started", &window, &adapter);
}

fn report_surface(event: &str, window: &Window, adapter: &RenderAdapterInfo) {
    eprintln!(
        "{event} framework=bevy backend={:?} adapter={:?} width={} height={} scale={} present={:?}",
        adapter.backend,
        adapter.name,
        window.physical_width(),
        window.physical_height(),
        window.scale_factor(),
        window.present_mode
    );
}

fn frame(
    mut probe: ResMut<Probe>,
    glass_transform: Single<&mut Transform, With<Glass>>,
    window: Single<&Window, With<PrimaryWindow>>,
    adapter: Res<RenderAdapterInfo>,
    mut exit: MessageWriter<AppExit>,
) {
    let z = glass(probe.frames.elapsed()).center[2];
    if glass_transform.translation.z != z {
        glass_transform.into_inner().translation.z = z;
    }
    if probe.frames.sample(Instant::now()) {
        report_surface("probe_finished", &window, &adapter);
        let status = match probe.frames.write(&probe.output) {
            Ok(()) => AppExit::Success,
            Err(error) => {
                eprintln!("probe_failed {error}");
                AppExit::error()
            }
        };
        exit.write(status);
    }
}

fn linear_color([r, g, b, a]: [f32; 4]) -> Color {
    Color::linear_rgba(r, g, b, a)
}
