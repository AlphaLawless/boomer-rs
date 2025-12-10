mod config;
mod events;
mod flashlight;
mod navigation;
mod renderer;
mod screenshot;
mod shader;

use std::num::NonZeroU32;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;
use glam::Vec2;
use glow::HasContext;
use glutin::config::ConfigTemplateBuilder;
use glutin::context::{ContextApi, ContextAttributesBuilder, Version};
use glutin::display::GetGlDisplay;
use glutin::prelude::*;
use glutin::surface::{SurfaceAttributesBuilder, WindowSurface};
use glutin_winit::DisplayBuilder;
use raw_window_handle::HasWindowHandle;
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Fullscreen, Window, WindowAttributes, WindowId};

use crate::config::Config;
use crate::events::InputState;
use crate::flashlight::Flashlight;
use crate::navigation::{Camera, Mouse};
use crate::renderer::Renderer;
use crate::screenshot::ScreenCapture;
use crate::shader::ShaderProgram;

#[derive(Parser, Debug)]
#[command(name = "boomer")]
#[command(about = "Zoomer application for boomers - Screen magnification tool")]
#[command(version)]
struct Args {
    /// Delay execution by N seconds
    #[arg(short, long, default_value_t = 0.0)]
    delay: f64,

    /// Run in windowed mode instead of fullscreen
    #[arg(short, long)]
    windowed: bool,

    /// Path to config file
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Generate default config file
    #[arg(long)]
    new_config: Option<Option<PathBuf>>,
}

struct App {
    args: Args,
    config: Config,
    config_path: PathBuf,

    // OpenGL state
    gl: Option<glow::Context>,
    gl_surface: Option<glutin::surface::Surface<WindowSurface>>,
    gl_context: Option<glutin::context::PossiblyCurrentContext>,

    // Window
    window: Option<Window>,

    // Application state
    shader: Option<ShaderProgram>,
    renderer: Option<Renderer>,
    capture: Option<Box<dyn ScreenCapture>>,

    camera: Camera,
    mouse: Mouse,
    flashlight: Flashlight,
    input: InputState,

    last_frame: std::time::Instant,
}

impl App {
    fn new(args: Args) -> Result<Self> {
        // Handle --new-config flag
        if let Some(path) = &args.new_config {
            let path = path.clone().unwrap_or_else(Config::default_path);
            Config::generate_default(&path)?;
            log::info!("Generated default config at: {}", path.display());
            std::process::exit(0);
        }

        // Load or create config
        let config_path = args.config.clone().unwrap_or_else(Config::default_path);
        let config = if config_path.exists() {
            Config::load(&config_path)?
        } else {
            log::info!("Config not found, generating default at: {}", config_path.display());
            Config::generate_default(&config_path)?;
            Config::load(&config_path)?
        };

        log::info!("Using config: {:?}", config);

        // Delay if requested
        if args.delay > 0.0 {
            log::info!("Delaying for {} seconds", args.delay);
            std::thread::sleep(std::time::Duration::from_secs_f64(args.delay));
        }

        Ok(Self {
            args,
            config,
            config_path,
            gl: None,
            gl_surface: None,
            gl_context: None,
            window: None,
            shader: None,
            renderer: None,
            capture: None,
            camera: Camera::new(),
            mouse: Mouse::new(Vec2::ZERO),
            flashlight: Flashlight::default(),
            input: InputState::new(),
            last_frame: std::time::Instant::now(),
        })
    }

    fn init_gl(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        // Capture screenshot first (before creating window)
        let mut capture = screenshot::create_capture()?;
        let image = capture.capture()?;
        log::info!("Captured screenshot: {}x{}", image.width, image.height);

        // Window attributes
        let window_attrs = WindowAttributes::default()
            .with_title("boomer")
            .with_fullscreen(if self.args.windowed {
                None
            } else {
                Some(Fullscreen::Borderless(None))
            });

        // OpenGL config template
        let template = ConfigTemplateBuilder::new()
            .with_alpha_size(8)
            .with_depth_size(24);

        let display_builder = DisplayBuilder::new().with_window_attributes(Some(window_attrs));

        let (window, gl_config) = display_builder
            .build(event_loop, template, |configs| {
                configs
                    .reduce(|accum, config| {
                        if config.num_samples() > accum.num_samples() {
                            config
                        } else {
                            accum
                        }
                    })
                    .unwrap()
            })
            .map_err(|e| anyhow::anyhow!("Failed to create window: {}", e))?;

        let window = window.context("Window should be present")?;
        let raw_window_handle = window.window_handle().ok().map(|h| h.as_raw());

        let gl_display = gl_config.display();

        // Create OpenGL context
        let context_attrs = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::OpenGl(Some(Version::new(3, 0))))
            .build(raw_window_handle);

        let not_current_context = unsafe {
            gl_display
                .create_context(&gl_config, &context_attrs)
                .context("Failed to create OpenGL context")?
        };

        // Create surface
        let size = window.inner_size();
        let surface_attrs = SurfaceAttributesBuilder::<WindowSurface>::new().build(
            raw_window_handle.unwrap(),
            NonZeroU32::new(size.width).unwrap(),
            NonZeroU32::new(size.height).unwrap(),
        );

        let surface = unsafe {
            gl_display
                .create_window_surface(&gl_config, &surface_attrs)
                .context("Failed to create surface")?
        };

        let context = not_current_context
            .make_current(&surface)
            .context("Failed to make context current")?;

        // Load OpenGL functions
        let gl = unsafe {
            glow::Context::from_loader_function_cstr(|s| {
                gl_display.get_proc_address(s) as *const _
            })
        };

        // Create shader program
        let shader = ShaderProgram::new(&gl)?;

        // Create renderer
        let renderer = Renderer::new(&gl, &image)?;

        self.window = Some(window);
        self.gl = Some(gl);
        self.gl_surface = Some(surface);
        self.gl_context = Some(context);
        self.shader = Some(shader);
        self.renderer = Some(renderer);
        self.capture = Some(capture);

        Ok(())
    }

    fn reload_config(&mut self) {
        if self.config_path.exists() {
            match Config::load(&self.config_path) {
                Ok(config) => {
                    self.config = config;
                    log::info!("Config reloaded from: {}", self.config_path.display());
                }
                Err(e) => {
                    log::error!("Failed to reload config: {}", e);
                }
            }
        } else if let Err(e) = Config::generate_default(&self.config_path) {
            log::error!("Failed to generate config: {}", e);
        } else if let Ok(config) = Config::load(&self.config_path) {
            self.config = config;
            log::info!("Generated and loaded default config");
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            if let Err(e) = self.init_gl(event_loop) {
                log::error!("Failed to initialize: {}", e);
                event_loop.exit();
            }
        }
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::Poll) {
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }

            WindowEvent::RedrawRequested => {
                let now = std::time::Instant::now();
                let dt = (now - self.last_frame).as_secs_f32();
                self.last_frame = now;

                // Handle config reload
                if self.input.config_reload_requested {
                    self.reload_config();
                    self.input.config_reload_requested = false;
                }

                // Update state
                if let Some(window) = &self.window {
                    let size = window.inner_size();
                    let window_size = Vec2::new(size.width as f32, size.height as f32);

                    self.camera.update(&self.config, dt, &self.mouse, window_size);
                    self.flashlight.update(dt);

                    // Render
                    if let (Some(gl), Some(shader), Some(renderer), Some(surface), Some(context)) = (
                        &self.gl,
                        &self.shader,
                        &self.renderer,
                        &self.gl_surface,
                        &self.gl_context,
                    ) {
                        unsafe {
                            gl.viewport(0, 0, size.width as i32, size.height as i32);
                        }

                        renderer.draw(
                            gl,
                            shader,
                            &self.camera,
                            &self.mouse,
                            &self.flashlight,
                            window_size,
                        );

                        surface.swap_buffers(context).unwrap();
                    }
                }

                if self.input.quitting {
                    event_loop.exit();
                }
            }

            WindowEvent::Resized(size) => {
                if let (Some(surface), Some(context)) = (&self.gl_surface, &self.gl_context) {
                    surface.resize(
                        context,
                        NonZeroU32::new(size.width).unwrap(),
                        NonZeroU32::new(size.height).unwrap(),
                    );
                }
            }

            WindowEvent::KeyboardInput { event, .. } => {
                if let winit::keyboard::PhysicalKey::Code(key) = event.physical_key {
                    self.input.handle_key(
                        key,
                        event.state,
                        &mut self.camera,
                        &mut self.flashlight,
                        &self.config,
                        &self.mouse,
                    );
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
            }

            WindowEvent::ModifiersChanged(modifiers) => {
                self.input.handle_modifiers(modifiers.state());
            }

            WindowEvent::MouseInput { button, state, .. } => {
                self.input
                    .handle_mouse_button(button, state, &mut self.camera, &mut self.mouse);
            }

            WindowEvent::CursorMoved { position, .. } => {
                let pos = Vec2::new(position.x as f32, position.y as f32);
                self.input.handle_mouse_move(pos, &mut self.camera, &mut self.mouse);
                // Request redraw for flashlight cursor tracking and drag
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }

            WindowEvent::MouseWheel { delta, .. } => {
                self.input.handle_scroll_delta(
                    delta,
                    &mut self.camera,
                    &mut self.flashlight,
                    &self.config,
                    &self.mouse,
                );
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }

            _ => {}
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        _event: DeviceEvent,
    ) {
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        // Only request redraw if there's animation happening
        let has_animation = self.camera.velocity.length() > 1.0
            || self.camera.delta_scale.abs() > 0.1
            || self.flashlight.delta_radius.abs() > 1.0
            || (self.flashlight.is_enabled && self.flashlight.shadow < 0.79)
            || (!self.flashlight.is_enabled && self.flashlight.shadow > 0.01);

        if has_animation {
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // Cleanup
        if let Some(gl) = &self.gl {
            if let Some(shader) = &self.shader {
                shader.destroy(gl);
            }
            if let Some(renderer) = &self.renderer {
                renderer.destroy(gl);
            }
        }
    }
}

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let args = Args::parse();
    let app = App::new(args)?;

    let event_loop = EventLoop::new().context("Failed to create event loop")?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = app;
    event_loop.run_app(&mut app).context("Event loop error")?;

    Ok(())
}
