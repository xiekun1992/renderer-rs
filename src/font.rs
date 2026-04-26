use ab_glyph::{FontRef, Font, Rect, point, PxScale, ScaleFont};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Glyph {
    pub character: char,
    pub uv: Rect,
    pub size: (f32, f32),
    pub bearing: (f32, f32),
    pub advance: f32,
    pub bounds_min_y: f32,
}

pub struct FontAtlas {
    glyphs: HashMap<char, Glyph>,
    texture_data: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl FontAtlas {
    pub fn new(font_data: &[u8], font_size: f32) -> Result<Self, String> {
        let font = FontRef::try_from_slice(font_data)
            .map_err(|e| format!("Failed to load font: {:?}", e))?;

        let atlas_size: u32 = 512;
        let mut texture_data = vec![0u8; (atlas_size * atlas_size * 4) as usize];
        let mut glyphs = HashMap::new();

        let scale = PxScale::from(font_size);
        let scaled_font = font.as_scaled(scale);

        let mut current_x: u32 = 0;
        let mut current_y: u32 = 0;
        let mut row_height: u32 = 0;

        for c in 32u8..=126u8 {
            let ch = c as char;

            let glyph_id = font.glyph_id(ch);
            let h_advance = scaled_font.h_advance(glyph_id);

            let glyph = glyph_id.with_scale(scale);

            if let Some(outlined) = font.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();

                let width = bounds.width() as u32;
                let height = bounds.height() as u32;

                let padding: u32 = 2;
                let glyph_width_with_padding = width + padding * 2;
                let glyph_height_with_padding = height + padding * 2;

                if current_x + glyph_width_with_padding > atlas_size {
                    current_x = 0;
                    current_y += row_height;
                    row_height = 0;
                }

                if current_y + glyph_height_with_padding > atlas_size {
                    break;
                }

                let mut glyph_pixels = vec![0u8; (width * height) as usize];

                outlined.draw(|x, y, coverage| {
                    let idx = y as usize * width as usize + x as usize;
                    if idx < glyph_pixels.len() {
                        glyph_pixels[idx] = (coverage * 255.0) as u8;
                    }
                });

                for y in 0..height {
                    for x in 0..width {
                        let src_idx = y * width + x;
                        let dst_x = current_x + x + padding;
                        let dst_y = current_y + y + padding;
                        let dst_idx = (dst_y * atlas_size + dst_x) * 4;

                        if dst_idx + 3 < texture_data.len() as u32 && src_idx < glyph_pixels.len() as u32 {
                            let alpha = glyph_pixels[src_idx as usize];
                            texture_data[dst_idx as usize] = 255;
                            texture_data[dst_idx as usize + 1] = 255;
                            texture_data[dst_idx as usize + 2] = 255;
                            texture_data[dst_idx as usize + 3] = alpha;
                        }
                    }
                }

                let uv = Rect {
                    min: point(
                        current_x as f32 / atlas_size as f32,
                        current_y as f32 / atlas_size as f32,
                    ),
                    max: point(
                        (current_x + width + padding * 2) as f32 / atlas_size as f32,
                        (current_y + height + padding * 2) as f32 / atlas_size as f32,
                    ),
                };

                let bearing_x = bounds.min.x;

                glyphs.insert(ch, Glyph {
                    character: ch,
                    uv,
                    size: ((width + padding * 2) as f32, (height + padding * 2) as f32),
                    bearing: (bearing_x - padding as f32, -bounds.min.y + padding as f32),
                    advance: h_advance,
                    bounds_min_y: -bounds.max.y - padding as f32,
                });

                row_height = row_height.max(glyph_height_with_padding);
                current_x += glyph_width_with_padding;
            } else {
                glyphs.insert(ch, Glyph {
                    character: ch,
                    uv: Rect {
                        min: point(0.0, 0.0),
                        max: point(0.0, 0.0),
                    },
                    size: (0.0, 0.0),
                    bearing: (0.0, 0.0),
                    advance: h_advance,
                    bounds_min_y: 0.0,
                });
            }
        }

        Ok(FontAtlas {
            glyphs,
            texture_data,
            width: atlas_size,
            height: atlas_size,
        })
    }

    pub fn debug_info(&self) {
        let non_empty_glyphs: Vec<char> = self.glyphs.iter()
            .filter(|(_, g)| g.size.0 > 0.0)
            .map(|(c, _)| *c)
            .collect();
        println!("Non-empty glyphs: {} / {}", non_empty_glyphs.len(), self.glyphs.len());
        
        let non_zero_pixels: usize = self.texture_data.iter().filter(|&&p| p > 0).count();
        println!("Non-zero pixels in texture: {}", non_zero_pixels);

        if let Some(g) = self.glyphs.get(&'H') {
            println!("'H' glyph: size=({:?}, {:?}), bearing=({:?}, {:?}), advance={:?}, uv=({:?}, {:?}, {:?}, {:?})", 
                g.size.0, g.size.1, g.bearing.0, g.bearing.1, g.advance,
                g.uv.min.x, g.uv.min.y, g.uv.max.x, g.uv.max.y);
        }
        if let Some(g) = self.glyphs.get(&'e') {
            println!("'e' glyph: size=({:?}, {:?}), bearing=({:?}, {:?}), advance={:?}", 
                g.size.0, g.size.1, g.bearing.0, g.bearing.1, g.advance);
        }
    }

    pub fn get_glyph(&self, c: char) -> Option<&Glyph> {
        self.glyphs.get(&c)
    }

    pub fn get_texture_data(&self) -> &[u8] {
        &self.texture_data
    }
}

pub struct FontRenderer {
    atlas: FontAtlas,
    vao: gl::types::GLuint,
    vbo: gl::types::GLuint,
}

impl FontRenderer {
    pub fn new(font_data: &[u8], font_size: f32) -> Result<Self, String> {
        let atlas = FontAtlas::new(font_data, font_size)?;

        let mut vao: gl::types::GLuint = 0;
        let mut vbo: gl::types::GLuint = 0;

        unsafe {
            gl::GenVertexArrays(1, &mut vao);
            gl::GenBuffers(1, &mut vbo);
        }

        Ok(FontRenderer {
            atlas,
            vao,
            vbo,
        })
    }

    pub fn get_texture_data(&self) -> &[u8] {
        self.atlas.get_texture_data()
    }

    pub fn get_atlas_size(&self) -> (u32, u32) {
        (self.atlas.width, self.atlas.height)
    }

    pub fn debug_info(&self) {
        self.atlas.debug_info();
    }

    pub fn render_text(&self, text: &str, x: f32, y: f32, scale: f32, _program: &crate::shader::Program) {
        unsafe {
            gl::BindVertexArray(self.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
        }

        let mut vertices: Vec<f32> = Vec::new();
        let mut cursor_x = x;

        for c in text.chars() {
            if let Some(glyph) = self.atlas.get_glyph(c) {
                if glyph.size.0 > 0.0 && glyph.size.1 > 0.0 {
                    let xpos = cursor_x + glyph.bearing.0 * scale;
                    let y_top = y + glyph.bearing.1 * scale;
                    let y_bottom = y + glyph.bounds_min_y * scale;

                    let width = glyph.size.0 * scale;

                    let x0 = xpos;
                    let y0 = y_bottom;
                    let x1 = xpos + width;
                    let y1 = y_top;

                    let u0 = glyph.uv.min.x;
                    let v0 = glyph.uv.max.y;
                    let u1 = glyph.uv.max.x;
                    let v1 = glyph.uv.min.y;

                    vertices.extend_from_slice(&[
                        x0, y0, u0, v0,
                        x1, y0, u1, v0,
                        x1, y1, u1, v1,
                        x0, y0, u0, v0,
                        x1, y1, u1, v1,
                        x0, y1, u0, v1,
                    ]);
                }

                cursor_x += glyph.advance * scale;
            }
        }

        if vertices.is_empty() {
            return;
        }

        unsafe {
            gl::BufferData(
                gl::ARRAY_BUFFER,
                (vertices.len() * std::mem::size_of::<f32>()) as gl::types::GLsizeiptr,
                vertices.as_ptr() as *const _,
                gl::DYNAMIC_DRAW,
            );

            let stride = 4 * std::mem::size_of::<f32>() as gl::types::GLsizei;

            gl::EnableVertexAttribArray(0);
            gl::VertexAttribPointer(0, 2, gl::FLOAT, gl::FALSE, stride, std::ptr::null());

            gl::EnableVertexAttribArray(1);
            gl::VertexAttribPointer(1, 2, gl::FLOAT, gl::FALSE, stride, (2 * std::mem::size_of::<f32>()) as *const _);

            let vertex_count = (vertices.len() / 4) as gl::types::GLsizei;
            gl::DrawArrays(gl::TRIANGLES, 0, vertex_count);
        }
    }
}

impl Drop for FontRenderer {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &self.vao);
            gl::DeleteBuffers(1, &self.vbo);
        }
    }
}
