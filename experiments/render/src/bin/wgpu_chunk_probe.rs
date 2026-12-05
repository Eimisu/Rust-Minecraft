use rustcraft_render_probe::chunk_fixture::{HEIGHT, Mesh, PHASES, WIDTH, checksum, load_meshes};
use std::collections::BTreeMap;
use std::error::Error;
use std::io;
use std::time::Duration;
use wgpu::util::DeviceExt;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

struct Buffers {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    index_count: u32,
    bytes: usize,
    blend: bool,
}

fn upload(device: &wgpu::Device, meshes: &[Mesh]) -> Vec<Buffers> {
    meshes
        .iter()
        .map(|mesh| Buffers {
            vertices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("voxel column vertices"),
                contents: &mesh.vertices,
                usage: wgpu::BufferUsages::VERTEX,
            }),
            indices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("voxel column indices"),
                contents: &mesh.indices,
                usage: wgpu::BufferUsages::INDEX,
            }),
            index_count: (mesh.indices.len() / 2) as u32,
            bytes: mesh.vertices.len() + mesh.indices.len(),
            blend: mesh.blend,
        })
        .collect()
}

fn pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    blend: bool,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(if blend {
            "blended terrain"
        } else {
            "opaque terrain"
        }),
        layout: None,
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: 16,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4],
            })],
        },
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(!blend),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fragment"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: FORMAT,
                blend: blend.then_some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    color: wgpu::Texture,
    depth: wgpu::TextureView,
    pipelines: [wgpu::RenderPipeline; 2],
    readback: wgpu::Buffer,
}

impl Gpu {
    fn render(&self, chunks: &BTreeMap<(i32, i32), Vec<Buffers>>) -> Result<u64> {
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let color = self.color.create_view(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &color,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            for blend in [false, true] {
                pass.set_pipeline(&self.pipelines[usize::from(blend)]);
                for mesh in chunks.values().flatten().filter(|mesh| mesh.blend == blend) {
                    pass.set_vertex_buffer(0, mesh.vertices.slice(..));
                    pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint16);
                    pass.draw_indexed(0..mesh.index_count, 0, 0..1);
                }
            }
        }
        encoder.copy_texture_to_buffer(
            self.color.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &self.readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(WIDTH * 4),
                    rows_per_image: Some(HEIGHT),
                },
            },
            self.color.size(),
        );
        let submission = self.queue.submit([encoder.finish()]);
        let slice = self.readback.slice(..);
        let (send, receive) = std::sync::mpsc::sync_channel(1);
        slice.map_async(wgpu::MapMode::Read, move |status| {
            let _ = send.send(status);
        });
        self.device.poll(wgpu::PollType::Wait {
            submission_index: Some(submission),
            timeout: Some(Duration::from_secs(5)),
        })?;
        receive.recv_timeout(Duration::from_secs(5))??;
        let bytes = slice.get_mapped_range()?;
        let checksum = checksum(&bytes);
        drop(bytes);
        self.readback.unmap();
        Ok(checksum)
    }
}

async fn run(path: &std::path::Path) -> Result<()> {
    let chunks = load_meshes(path)?;
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::METAL;
    let instance = wgpu::Instance::new(descriptor);
    let adapter = instance.request_adapter(&Default::default()).await?;
    let info = adapter.get_info();
    println!("adapter={:?} backend={:?}", info.name, info.backend);
    let (device, queue) = adapter.request_device(&Default::default()).await?;
    let texture = |format, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("voxel probe target"),
            size: wgpu::Extent3d {
                width: WIDTH,
                height: HEIGHT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
    };
    let color = texture(
        FORMAT,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let depth =
        texture(DEPTH, wgpu::TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default());
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("voxel geometry shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("chunk_probe.wgsl").into()),
    });
    let pipelines = [
        pipeline(&device, &shader, false),
        pipeline(&device, &shader, true),
    ];
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("voxel image readback"),
        size: u64::from(WIDTH * HEIGHT * 4),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let gpu = Gpu {
        device,
        queue,
        color,
        depth,
        pipelines,
        readback,
    };
    let mut resident = BTreeMap::new();
    let mut uploaded = 0;
    let mut released = 0;
    for (phase, revision) in PHASES {
        if let Some(revision) = revision {
            for (&(x, z, version), meshes) in &chunks {
                if version == revision {
                    let buffers = upload(&gpu.device, meshes);
                    uploaded += buffers.iter().map(|mesh| mesh.bytes).sum::<usize>();
                    if let Some(old) = resident.insert((x, z), buffers) {
                        released += old.iter().map(|mesh| mesh.bytes).sum::<usize>();
                    }
                }
            }
        } else if matches!(phase, "unload" | "shutdown") {
            for buffers in std::mem::take(&mut resident).into_values() {
                released += buffers.iter().map(|mesh| mesh.bytes).sum::<usize>();
            }
        }
        let frames = if phase == "reuse" { 12 } else { 1 };
        let checksum = gpu.render(&resident)?;
        for _ in 1..frames {
            if checksum != gpu.render(&resident)? {
                return Err(io::Error::other("static GPU readback changed").into());
            }
        }
        let report = instance
            .generate_report()
            .ok_or_else(|| io::Error::other("native registry unavailable"))?;
        let counters = gpu.device.get_internal_counters().hal;
        println!(
            "phase={phase} chunks={} frames={frames} uploaded={uploaded} released={released} buffers={} metal_buffers={} metal_buffer_bytes={} image={checksum:016x}",
            resident.len(),
            report.hub.buffers.num_kept_from_user,
            counters.buffers.read(),
            counters.buffer_memory.read(),
        );
    }
    Ok(())
}

fn main() -> Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::other("usage: wgpu_chunk_probe <production mesh fixture>"))?;
    pollster::block_on(run(std::path::Path::new(&path)))
}
