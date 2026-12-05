use rustcraft_render_probe::{
    BACKGROUND, CAMERA_FAR, CAMERA_Z, Frames, HEIGHT, Layer, OPAQUE, QUAD_VERTEX_COUNT, WIDTH,
    glass, quad_positions,
};
use std::error::Error;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use wgpu::util::DeviceExt;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const VERTICES_PER_LAYER: u32 = QUAD_VERTEX_COUNT as u32;
const STRIDE: u64 = 28;
const GLASS_OFFSET: u64 = VERTICES_PER_LAYER as u64 * STRIDE * OPAQUE.len() as u64;

fn main() -> Result<()> {
    let output = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::other("usage: winit_probe <new-frames.csv>"))?;
    let event_loop = EventLoop::new()?;
    let mut app = App {
        output,
        frames: Frames::default(),
        renderer: None,
        error: None,
    };
    event_loop.run_app(&mut app)?;
    app.error.map_or(Ok(()), Err)
}

struct App {
    output: PathBuf,
    frames: Frames,
    renderer: Option<Renderer>,
    error: Option<Box<dyn Error>>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.renderer.is_some() {
            return;
        }
        let result = (|| -> Result<Renderer> {
            let window = event_loop.create_window(
                Window::default_attributes()
                    .with_title("RustCraft Metal Probe — winit + wgpu")
                    .with_inner_size(PhysicalSize::new(WIDTH, HEIGHT)),
            )?;
            pollster::block_on(Renderer::new(Arc::new(window)))
        })();
        match result {
            Ok(renderer) => {
                renderer.window.request_redraw();
                self.renderer = Some(renderer);
            }
            Err(error) => {
                self.error = Some(error);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(renderer) = self
            .renderer
            .as_mut()
            .filter(|renderer| id == renderer.window.id())
        else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => {
                self.error = Some(io::Error::other("probe window closed before completion").into());
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                let layer = glass(self.frames.elapsed());
                renderer.resize(size, layer);
                renderer.window.request_redraw();
            }
            WindowEvent::Occluded(occluded) => {
                renderer.occluded = occluded;
                if !occluded {
                    renderer.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested if renderer.drawable && !renderer.occluded => {
                match renderer.draw(glass(self.frames.elapsed())) {
                    Ok(true) if self.frames.sample(Instant::now()) => {
                        renderer.report_surface("probe_finished");
                        if let Err(error) = self.frames.write(&self.output) {
                            self.error = Some(error.into());
                        }
                        event_loop.exit();
                    }
                    Ok(_) => renderer.window.request_redraw(),
                    Err(error) => {
                        self.error = Some(error);
                        event_loop.exit();
                    }
                }
            }
            _ => {}
        }
    }
}

struct Renderer {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    depth: wgpu::TextureView,
    opaque: wgpu::RenderPipeline,
    transparent: wgpu::RenderPipeline,
    vertices: wgpu::Buffer,
    drawable: bool,
    occluded: bool,
    glass_z: f32,
    adapter: wgpu::AdapterInfo,
}

impl Renderer {
    async fn new(window: Arc<Window>) -> Result<Self> {
        let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        descriptor.backends = wgpu::Backends::METAL;
        let instance = wgpu::Instance::new(descriptor);
        let surface = instance.create_surface(Arc::clone(&window))?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or_else(|| io::Error::other("Metal surface is incompatible with the adapter"))?;
        config.format = surface
            .get_capabilities(&adapter)
            .formats
            .into_iter()
            .find(|format| format.is_srgb())
            .ok_or_else(|| io::Error::other("Metal surface is missing an sRGB format"))?;
        config.present_mode = wgpu::PresentMode::Fifo;
        surface.configure(&device, &config);
        let depth = depth_view(&device, &config);
        let layer = glass(Duration::ZERO);
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("probe vertices"),
            contents: &vertices_for_scene(&config, layer),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("probe shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("probe.wgsl").into()),
        });
        let opaque = pipeline(&device, &shader, config.format, None);
        let transparent = pipeline(
            &device,
            &shader,
            config.format,
            Some(wgpu::BlendState::ALPHA_BLENDING),
        );
        let renderer = Self {
            window,
            surface,
            device,
            queue,
            config,
            depth,
            opaque,
            transparent,
            vertices,
            drawable: size.width > 0 && size.height > 0,
            occluded: false,
            glass_z: layer.center[2],
            adapter: adapter.get_info(),
        };
        renderer.report_surface("probe_started");
        Ok(renderer)
    }

    fn report_surface(&self, event: &str) {
        eprintln!(
            "{event} framework=winit_wgpu backend={:?} adapter={:?} width={} height={} scale={} present={:?}",
            self.adapter.backend,
            self.adapter.name,
            self.config.width,
            self.config.height,
            self.window.scale_factor(),
            self.config.present_mode
        );
    }

    fn resize(&mut self, size: PhysicalSize<u32>, glass_layer: Layer) {
        self.drawable = size.width > 0 && size.height > 0;
        if self.drawable {
            self.config.width = size.width;
            self.config.height = size.height;
            self.surface.configure(&self.device, &self.config);
            self.depth = depth_view(&self.device, &self.config);
            self.queue.write_buffer(
                &self.vertices,
                0,
                &vertices_for_scene(&self.config, glass_layer),
            );
            self.glass_z = glass_layer.center[2];
        }
    }

    fn draw(&mut self, glass_layer: Layer) -> Result<bool> {
        let (frame, suboptimal) = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => (frame, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => (frame, true),
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.resize(self.window.inner_size(), glass_layer);
                return Ok(false);
            }
            wgpu::CurrentSurfaceTexture::Occluded | wgpu::CurrentSurfaceTexture::Timeout => {
                return Ok(false);
            }
            error => {
                return Err(io::Error::other(format!("Metal drawable failed: {error:?}")).into());
            }
        };
        if glass_layer.center[2] != self.glass_z {
            let inverse_aspect = self.config.height as f32 / self.config.width as f32;
            let mut vertices = Vec::with_capacity((VERTICES_PER_LAYER as u64 * STRIDE) as usize);
            append_layer(&mut vertices, glass_layer, inverse_aspect);
            self.queue
                .write_buffer(&self.vertices, GLASS_OFFSET, &vertices);
            self.glass_z = glass_layer.center[2];
        }

        let view = frame.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let [r, g, b, a] = BACKGROUND.map(f64::from);
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a }),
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
            pass.set_vertex_buffer(0, self.vertices.slice(..));
            let opaque_count = VERTICES_PER_LAYER * OPAQUE.len() as u32;
            pass.set_pipeline(&self.opaque);
            for layer in 0..OPAQUE.len() as u32 {
                let first = layer * VERTICES_PER_LAYER;
                pass.draw(first..first + VERTICES_PER_LAYER, 0..1);
            }
            pass.set_pipeline(&self.transparent);
            pass.draw(opaque_count..opaque_count + VERTICES_PER_LAYER, 0..1);
        }
        self.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        self.queue.present(frame);
        if suboptimal {
            self.resize(self.window.inner_size(), glass_layer);
        }
        Ok(true)
    }
}

fn vertices_for_scene(config: &wgpu::SurfaceConfiguration, glass_layer: Layer) -> Vec<u8> {
    let inverse_aspect = config.height as f32 / config.width as f32;
    let mut vertices =
        Vec::with_capacity(GLASS_OFFSET as usize + VERTICES_PER_LAYER as usize * STRIDE as usize);
    for layer in OPAQUE.into_iter().chain([glass_layer]) {
        append_layer(&mut vertices, layer, inverse_aspect);
    }
    vertices
}

fn append_layer(vertices: &mut Vec<u8>, layer: Layer, inverse_aspect: f32) {
    let [center_x, center_y, z] = layer.center;
    let depth = (CAMERA_Z - z) / CAMERA_FAR;
    for [x, y, _] in quad_positions(layer.size) {
        let position = [(center_x + x) * inverse_aspect, center_y + y, depth];
        for value in position.into_iter().chain(layer.color) {
            vertices.extend_from_slice(&value.to_ne_bytes());
        }
    }
}

fn depth_view(device: &wgpu::Device, config: &wgpu::SurfaceConfiguration) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("probe depth"),
            size: wgpu::Extent3d {
                width: config.width,
                height: config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

fn pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("probe pipeline"),
        layout: None,
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: STRIDE,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4],
            })],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(blend.is_none()),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}
