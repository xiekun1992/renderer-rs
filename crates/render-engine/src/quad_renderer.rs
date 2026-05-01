use crate::shader::{Program, Shader, QUAD_VERTEX_SHADER, QUAD_FRAGMENT_SHADER};
use gl::types::*;

pub struct QuadRenderer {
    program: Program,
    vao: GLuint,
    vbo: GLuint,
}

impl QuadRenderer {
    pub fn new() -> Result<Self, String> {
        let vertex_shader = Shader::from_source(QUAD_VERTEX_SHADER, gl::VERTEX_SHADER)?;
        let fragment_shader = Shader::from_source(QUAD_FRAGMENT_SHADER, gl::FRAGMENT_SHADER)?;
        let program = Program::new(&[vertex_shader, fragment_shader])?;

        let mut vao: GLuint = 0;
        let mut vbo: GLuint = 0;

        unsafe {
            gl::GenVertexArrays(1, &mut vao);
            gl::GenBuffers(1, &mut vbo);
        }

        Ok(QuadRenderer {
            program,
            vao,
            vbo,
        })
    }

    pub fn draw_rect(&self, x: f32, y: f32, width: f32, height: f32, color: [f32; 4]) {
        self.draw_rect_with_border(x, y, width, height, color, None, 0.0);
    }

    pub fn draw_rect_with_border(
        &self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: [f32; 4],
        border_color: Option<[f32; 4]>,
        border_width: f32,
    ) {
        let vertices: [f32; 8] = [
            x, y,
            x + width, y,
            x + width, y + height,
            x, y + height,
        ];

        unsafe {
            gl::UseProgram(self.program.id());
            gl::BindVertexArray(self.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);

            gl::BufferData(
                gl::ARRAY_BUFFER,
                (vertices.len() * std::mem::size_of::<f32>()) as GLsizeiptr,
                vertices.as_ptr() as *const _,
                gl::DYNAMIC_DRAW,
            );

            let stride = 2 * std::mem::size_of::<f32>() as GLsizei;
            gl::EnableVertexAttribArray(0);
            gl::VertexAttribPointer(0, 2, gl::FLOAT, gl::FALSE, stride, std::ptr::null());

            self.program.set_uniform_4f("color", color[0], color[1], color[2], color[3]);

            gl::DrawArrays(gl::TRIANGLE_FAN, 0, 4);
        }

        if let Some(bc) = border_color {
            if border_width > 0.0 {
                self.draw_border(x, y, width, height, bc, border_width);
            }
        }
    }

    fn draw_border(&self, x: f32, y: f32, width: f32, height: f32, color: [f32; 4], border_width: f32) {
        let hw = border_width / 2.0;
        
        self.draw_rect(x - hw, y - hw, width + border_width, border_width, color);
        self.draw_rect(x - hw, y + height - hw, width + border_width, border_width, color);
        self.draw_rect(x - hw, y, border_width, height, color);
        self.draw_rect(x + width - hw, y, border_width, height, color);
    }

    pub fn program(&self) -> &Program {
        &self.program
    }
}

impl Drop for QuadRenderer {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &self.vao);
            gl::DeleteBuffers(1, &self.vbo);
        }
    }
}
