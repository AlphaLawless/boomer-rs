use anyhow::{Context, Result};
use glow::HasContext;

const VERTEX_SHADER_SRC: &str = include_str!("shaders/vert.glsl");
const FRAGMENT_SHADER_SRC: &str = include_str!("shaders/frag.glsl");

pub struct ShaderProgram {
    program: glow::Program,
}

impl ShaderProgram {
    pub fn new(gl: &glow::Context) -> Result<Self> {
        unsafe {
            let program = gl.create_program().map_err(|e| anyhow::anyhow!(e))?;

            let vertex_shader = compile_shader(gl, glow::VERTEX_SHADER, VERTEX_SHADER_SRC)
                .context("Failed to compile vertex shader")?;
            let fragment_shader = compile_shader(gl, glow::FRAGMENT_SHADER, FRAGMENT_SHADER_SRC)
                .context("Failed to compile fragment shader")?;

            gl.attach_shader(program, vertex_shader);
            gl.attach_shader(program, fragment_shader);
            gl.link_program(program);

            if !gl.get_program_link_status(program) {
                let log = gl.get_program_info_log(program);
                anyhow::bail!("Shader program linking failed: {}", log);
            }

            gl.delete_shader(vertex_shader);
            gl.delete_shader(fragment_shader);

            gl.use_program(Some(program));

            Ok(Self { program })
        }
    }

    pub fn use_program(&self, gl: &glow::Context) {
        unsafe {
            gl.use_program(Some(self.program));
        }
    }

    pub fn set_uniform_2f(&self, gl: &glow::Context, name: &str, x: f32, y: f32) {
        unsafe {
            if let Some(loc) = gl.get_uniform_location(self.program, name) {
                gl.uniform_2_f32(Some(&loc), x, y);
            }
        }
    }

    pub fn set_uniform_1f(&self, gl: &glow::Context, name: &str, value: f32) {
        unsafe {
            if let Some(loc) = gl.get_uniform_location(self.program, name) {
                gl.uniform_1_f32(Some(&loc), value);
            }
        }
    }

    #[allow(dead_code)] // Reserved for advanced shader operations
    pub fn program(&self) -> glow::Program {
        self.program
    }

    pub fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_program(self.program);
        }
    }
}

fn compile_shader(gl: &glow::Context, shader_type: u32, source: &str) -> Result<glow::Shader> {
    unsafe {
        let shader = gl.create_shader(shader_type).map_err(|e| anyhow::anyhow!(e))?;
        gl.shader_source(shader, source);
        gl.compile_shader(shader);

        if !gl.get_shader_compile_status(shader) {
            let log = gl.get_shader_info_log(shader);
            gl.delete_shader(shader);
            anyhow::bail!("Shader compilation failed: {}", log);
        }

        Ok(shader)
    }
}
