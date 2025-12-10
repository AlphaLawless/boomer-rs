use anyhow::Result;
use glam::Vec2;
use glow::HasContext;

use crate::flashlight::Flashlight;
use crate::navigation::{Camera, Mouse};
use crate::screenshot::CaptureImage;
use crate::shader::ShaderProgram;

pub struct Renderer {
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    ebo: glow::Buffer,
    texture: glow::Texture,
    screenshot_size: Vec2,
}

impl Renderer {
    pub fn new(gl: &glow::Context, image: &CaptureImage) -> Result<Self> {
        let (vao, vbo, ebo) = Self::setup_buffers(gl, image.width as f32, image.height as f32)?;
        let texture = Self::setup_texture(gl, image)?;

        Ok(Self {
            vao,
            vbo,
            ebo,
            texture,
            screenshot_size: Vec2::new(image.width as f32, image.height as f32),
        })
    }

    fn setup_buffers(
        gl: &glow::Context,
        width: f32,
        height: f32,
    ) -> Result<(glow::VertexArray, glow::Buffer, glow::Buffer)> {
        unsafe {
            let vao = gl.create_vertex_array().map_err(|e| anyhow::anyhow!(e))?;
            let vbo = gl.create_buffer().map_err(|e| anyhow::anyhow!(e))?;
            let ebo = gl.create_buffer().map_err(|e| anyhow::anyhow!(e))?;

            // Vertices: position (x, y, z) + texcoord (u, v)
            #[rustfmt::skip]
            let vertices: [f32; 20] = [
                // Position              // TexCoord
                width,  0.0,    0.0,     1.0, 1.0,  // Top right
                width,  height, 0.0,     1.0, 0.0,  // Bottom right
                0.0,    height, 0.0,     0.0, 0.0,  // Bottom left
                0.0,    0.0,    0.0,     0.0, 1.0,  // Top left
            ];

            let indices: [u32; 6] = [0, 1, 3, 1, 2, 3];

            gl.bind_vertex_array(Some(vao));

            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                bytemuck::cast_slice(&vertices),
                glow::STATIC_DRAW,
            );

            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ebo));
            gl.buffer_data_u8_slice(
                glow::ELEMENT_ARRAY_BUFFER,
                bytemuck::cast_slice(&indices),
                glow::STATIC_DRAW,
            );

            let stride = 5 * std::mem::size_of::<f32>() as i32;

            // Position attribute (location = 0)
            gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);
            gl.enable_vertex_attrib_array(0);

            // TexCoord attribute (location = 1)
            gl.vertex_attrib_pointer_f32(
                1,
                2,
                glow::FLOAT,
                false,
                stride,
                3 * std::mem::size_of::<f32>() as i32,
            );
            gl.enable_vertex_attrib_array(1);

            Ok((vao, vbo, ebo))
        }
    }

    fn setup_texture(gl: &glow::Context, image: &CaptureImage) -> Result<glow::Texture> {
        unsafe {
            let texture = gl.create_texture().map_err(|e| anyhow::anyhow!(e))?;
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));

            let format = match image.format {
                crate::screenshot::PixelFormat::Bgra => glow::BGRA,
                crate::screenshot::PixelFormat::Rgba => glow::RGBA,
                crate::screenshot::PixelFormat::Rgb => glow::RGB,
            };

            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGB as i32,
                image.width as i32,
                image.height as i32,
                0,
                format,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&image.data)),
            );

            gl.generate_mipmap(glow::TEXTURE_2D);

            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::NEAREST as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::NEAREST as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_BORDER as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_BORDER as i32);

            Ok(texture)
        }
    }

    #[allow(dead_code)] // Reserved for live refresh feature
    pub fn update_texture(&self, gl: &glow::Context, image: &CaptureImage) {
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));

            let format = match image.format {
                crate::screenshot::PixelFormat::Bgra => glow::BGRA,
                crate::screenshot::PixelFormat::Rgba => glow::RGBA,
                crate::screenshot::PixelFormat::Rgb => glow::RGB,
            };

            gl.tex_sub_image_2d(
                glow::TEXTURE_2D,
                0,
                0,
                0,
                image.width as i32,
                image.height as i32,
                format,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&image.data)),
            );
        }
    }

    pub fn draw(
        &self,
        gl: &glow::Context,
        shader: &ShaderProgram,
        camera: &Camera,
        mouse: &Mouse,
        flashlight: &Flashlight,
        window_size: Vec2,
    ) {
        unsafe {
            gl.clear_color(0.1, 0.1, 0.1, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

            shader.use_program(gl);

            shader.set_uniform_2f(gl, "cameraPos", camera.position.x, camera.position.y);
            shader.set_uniform_1f(gl, "cameraScale", camera.scale);
            shader.set_uniform_2f(gl, "screenshotSize", self.screenshot_size.x, self.screenshot_size.y);
            shader.set_uniform_2f(gl, "windowSize", window_size.x, window_size.y);
            shader.set_uniform_2f(gl, "cursorPos", mouse.curr.x, mouse.curr.y);
            shader.set_uniform_1f(gl, "flShadow", flashlight.shadow);
            shader.set_uniform_1f(gl, "flRadius", flashlight.radius);

            gl.bind_vertex_array(Some(self.vao));
            gl.draw_elements(glow::TRIANGLES, 6, glow::UNSIGNED_INT, 0);
        }
    }

    #[allow(dead_code)] // Reserved for future use
    pub fn screenshot_size(&self) -> Vec2 {
        self.screenshot_size
    }

    pub fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_vertex_array(self.vao);
            gl.delete_buffer(self.vbo);
            gl.delete_buffer(self.ebo);
            gl.delete_texture(self.texture);
        }
    }
}
