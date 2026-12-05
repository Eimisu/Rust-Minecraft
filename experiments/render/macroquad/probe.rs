use macroquad::miniquad::{self as quad, gl};
use macroquad::prelude::{get_screen_data, next_frame};
use macroquad::window::get_internal_gl;
use rustcraft_macroquad_probe::{
    BACKGROUND, CAMERA_FAR, CAMERA_Z, Frames, HEIGHT, Layer, OPAQUE, QUAD_VERTEX_COUNT, WIDTH,
    glass, quad_positions,
};
use std::ffi::CStr;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

#[repr(C)]
struct Vertex {
    position: [f32; 3],
    color: [f32; 4],
}

struct Renderer {
    shader: quad::ShaderId,
    solid: quad::Pipeline,
    transparent: quad::Pipeline,
    vertices: quad::BufferId,
    indices: quad::BufferId,
}

const QUAD: i32 = QUAD_VERTEX_COUNT as i32;

impl Renderer {
    fn new() -> Result<Self, quad::ShaderError> {
        let graphics = unsafe { get_internal_gl() }.quad_context;
        let shader = graphics.new_shader(
            quad::ShaderSource::Glsl {
                vertex: "#version 100\nattribute vec3 position; attribute vec4 color; varying lowp vec4 tint;\n\
                    void main() { tint = color; gl_Position = vec4(position, 1.0); }",
                fragment: "#version 100\nvarying lowp vec4 tint;\nvoid main() { gl_FragColor = tint; }",
            },
            quad::ShaderMeta { images: vec![], uniforms: quad::UniformBlockLayout { uniforms: vec![] } },
        )?;
        let attributes = [
            quad::VertexAttribute::new("position", quad::VertexFormat::Float3),
            quad::VertexAttribute::new("color", quad::VertexFormat::Float4),
        ];
        let layout = [quad::BufferLayout::default()];
        let solid = graphics.new_pipeline(
            &layout,
            &attributes,
            shader,
            quad::PipelineParams {
                depth_test: quad::Comparison::Less,
                depth_write: true,
                ..Default::default()
            },
        );
        let transparent = graphics.new_pipeline(
            &layout,
            &attributes,
            shader,
            quad::PipelineParams {
                depth_write: false,
                color_blend: Some(quad::BlendState::new(
                    quad::Equation::Add,
                    quad::BlendFactor::Value(quad::BlendValue::SourceAlpha),
                    quad::BlendFactor::OneMinusValue(quad::BlendValue::SourceAlpha),
                )),
                alpha_blend: Some(quad::BlendState::new(
                    quad::Equation::Add,
                    quad::BlendFactor::One,
                    quad::BlendFactor::OneMinusValue(quad::BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
        );
        let front = glass(Duration::ZERO);
        let between = glass(Duration::from_millis(500));
        let vertices: Vec<_> = OPAQUE
            .into_iter()
            .chain([front, between])
            .flat_map(|layer: Layer| {
                let [x, y, z] = layer.center;
                let depth = 2.0 * (CAMERA_Z - z) / CAMERA_FAR - 1.0;
                quad_positions(layer.size).map(|[px, py, _]| Vertex {
                    position: [(x + px) * HEIGHT as f32 / WIDTH as f32, y + py, depth],
                    color: layer.color,
                })
            })
            .collect();
        let indices: Vec<u16> = (0..vertices.len() as u16).collect();
        eprintln!(
            "probe_buffer_created vertices={} bytes={}",
            vertices.len(),
            std::mem::size_of_val(vertices.as_slice()) + std::mem::size_of_val(indices.as_slice())
        );
        let vertices = graphics.new_buffer(
            quad::BufferType::VertexBuffer,
            quad::BufferUsage::Immutable,
            quad::BufferSource::slice(&vertices),
        );
        let indices = graphics.new_buffer(
            quad::BufferType::IndexBuffer,
            quad::BufferUsage::Immutable,
            quad::BufferSource::slice(&indices),
        );
        Ok(Self {
            shader,
            solid,
            transparent,
            vertices,
            indices,
        })
    }

    fn draw(&self, layer: Layer) {
        let graphics = unsafe { get_internal_gl() }.quad_context;
        let [r, g, b, a] = BACKGROUND;
        graphics.begin_default_pass(quad::PassAction::Clear {
            color: Some((r, g, b, a)),
            depth: Some(1.0),
            stencil: None,
        });
        graphics.apply_pipeline(&self.solid);
        graphics.apply_bindings_from_slice(&[self.vertices], self.indices, &[]);
        graphics.draw(0, QUAD, 1);
        graphics.draw(QUAD, QUAD, 1);
        graphics.apply_pipeline(&self.transparent);
        graphics.apply_bindings_from_slice(&[self.vertices], self.indices, &[]);
        // Preserve opaque depth while blending, as in the game's OpenGL pipeline.
        unsafe {
            gl::glEnable(gl::GL_DEPTH_TEST);
            gl::glDepthFunc(gl::GL_LESS);
            gl::glDepthMask(gl::GL_FALSE as gl::GLboolean);
        }
        let offset = if layer.center[2] > OPAQUE[0].center[2] {
            2
        } else {
            3
        };
        graphics.draw(offset * QUAD, QUAD, 1);
        unsafe {
            gl::glDepthMask(gl::GL_TRUE as gl::GLboolean);
        }
        graphics.end_render_pass();
    }

    fn release(self) {
        let graphics = unsafe { get_internal_gl() }.quad_context;
        graphics.delete_buffer(self.vertices);
        graphics.delete_buffer(self.indices);
        graphics.delete_pipeline(self.solid);
        graphics.delete_pipeline(self.transparent);
        graphics.delete_shader(self.shader);
        eprintln!("probe_buffers_released count=2");
    }
}

fn report_surface(event: &str) -> io::Result<()> {
    let (width, height) = quad::window::screen_size();
    // The OpenGL context is current on the window thread.
    const GL_RENDERER: gl::GLenum = 0x1F01;
    let renderer = unsafe { gl::glGetString(GL_RENDERER) };
    if renderer.is_null() {
        return Err(io::Error::other("OpenGL renderer is unavailable"));
    }
    let renderer = unsafe { CStr::from_ptr(renderer.cast()) }.to_string_lossy();
    eprintln!(
        "{event} framework=macroquad backend=OpenGl adapter={renderer:?} width={width} height={height} scale={} present=CVDisplayLink",
        quad::window::dpi_scale()
    );
    if (width, height) != (WIDTH as f32, HEIGHT as f32) {
        return Err(io::Error::other(
            "expected 1536 × 1024 physical framebuffer",
        ));
    }
    Ok(())
}

async fn probe(output: &Path, capture: bool) -> Result<(), Box<dyn std::error::Error>> {
    let renderer = Renderer::new()?;
    report_surface("probe_started")?;
    if capture {
        for (name, at) in [
            ("front.png", Duration::ZERO),
            ("between.png", Duration::from_millis(500)),
        ] {
            renderer.draw(glass(at));
            get_screen_data().export_png(
                output
                    .join(name)
                    .to_str()
                    .ok_or_else(|| io::Error::other("non-UTF-8 output path"))?,
            );
            next_frame().await;
        }
    } else {
        let mut frames = Frames::default();
        loop {
            renderer.draw(glass(frames.elapsed()));
            if frames.sample(Instant::now()) {
                report_surface("probe_finished")?;
                frames.write(output)?;
                break;
            }
            next_frame().await;
        }
    }
    renderer.release();
    Ok(())
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let Some(output) = args.next() else {
        eprintln!("usage: macroquad_probe <output> [--capture]");
        std::process::exit(2);
    };
    let capture = args.next().is_some_and(|arg| arg == "--capture");
    let config = quad::conf::Conf {
        window_title: "RustCraft Macroquad Probe".into(),
        window_width: (WIDTH / 2) as i32,
        window_height: (HEIGHT / 2) as i32,
        high_dpi: true,
        ..Default::default()
    };
    macroquad::Window::from_config(config, async move {
        if let Err(error) = probe(Path::new(&output), capture).await {
            eprintln!("probe_failed: {error}");
            std::process::exit(1);
        }
    });
}
