use crate::quad_renderer::QuadRenderer;
use crate::shader::ortho;
use crate::text_renderer::{TextRenderer, load_system_font};
use glfw::Context;
use layout_engine::layout::{LayoutBox, BoxType};
use std::sync::mpsc::Receiver;

pub struct LayoutRenderer {
    quad_renderer: QuadRenderer,
    text_renderer: Option<TextRenderer>,
    projection: [f32; 16],
    width: u32,
    height: u32,
}

impl LayoutRenderer {
    pub fn new(width: u32, height: u32) -> Result<Self, String> {
        let quad_renderer = QuadRenderer::new()?;
        
        let font_data = load_system_font();
        let text_renderer = if !font_data.is_empty() {
            TextRenderer::new(&font_data, 16.0).ok()
        } else {
            None
        };

        let projection = ortho(0.0, width as f32, height as f32, 0.0);

        Ok(LayoutRenderer {
            quad_renderer,
            text_renderer,
            projection,
            width,
            height,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        self.projection = ortho(0.0, width as f32, height as f32, 0.0);
    }

    pub fn render(&self, layout_box: &LayoutBox) {
        unsafe {
            gl::ClearColor(1.0, 1.0, 1.0, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
        }

        self.quad_renderer.program().use_program();
        self.quad_renderer.program().set_uniform_matrix4("projection", &self.projection);

        if let Some(ref text_renderer) = self.text_renderer {
            text_renderer.program().use_program();
            text_renderer.program().set_uniform_matrix4("projection", &self.projection);
        }

        self.render_layout_box(layout_box, 0);
    }

    fn render_layout_box(&self, layout_box: &LayoutBox, depth: usize) {
        let rect = &layout_box.content_rect;

        if rect.width > 0.0 && rect.height > 0.0 {
            let bg_color = self.get_background_color(layout_box);
            let border_color = self.get_border_color(layout_box);
            let border_width = self.get_border_width(layout_box);

            self.quad_renderer.program().use_program();
            self.quad_renderer.program().set_uniform_matrix4("projection", &self.projection);

            if let Some(color) = bg_color {
                self.quad_renderer.draw_rect(
                    rect.x,
                    rect.y,
                    rect.width,
                    rect.height,
                    color,
                );
            }

            if let Some(color) = border_color {
                if border_width > 0.0 {
                    self.quad_renderer.draw_rect_with_border(
                        rect.x,
                        rect.y,
                        rect.width,
                        rect.height,
                        bg_color.unwrap_or([0.0, 0.0, 0.0, 0.0]),
                        Some(color),
                        border_width,
                    );
                }
            }

            self.render_text_content(layout_box);
        }

        for child in &layout_box.children {
            self.render_layout_box(child, depth + 1);
        }
    }

    fn render_text_content(&self, layout_box: &LayoutBox) {
        if let Some(text_renderer) = &self.text_renderer {
            if let BoxType::AnonymousBlock { text: _ } = &layout_box.box_type {
                let text = self.get_text_content(layout_box);
                if !text.trim().is_empty() {
                    let rect = &layout_box.content_rect;
                    let color = self.get_text_color(layout_box);
                    let font_size = self.get_font_size(layout_box);
                    let baseline_y = rect.y + rect.height - font_size * 0.2;
                    text_renderer.render_text(&text, rect.x, baseline_y, 1.0, color);
                }
            }
        }
    }

    fn get_font_size(&self, layout_box: &LayoutBox) -> f32 {
        if let Some(size) = layout_box.style.get("font-size") {
            if size.ends_with("px") {
                size.trim_end_matches("px").parse().unwrap_or(16.0)
            } else if let Ok(size_num) = size.parse::<f32>() {
                size_num
            } else {
                16.0
            }
        } else {
            16.0
        }
    }

    fn get_text_content(&self, layout_box: &LayoutBox) -> String {
        match &layout_box.box_type {
            BoxType::AnonymousBlock { text } => text.clone(),
            _ => String::new(),
        }
    }

    fn get_background_color(&self, layout_box: &LayoutBox) -> Option<[f32; 4]> {
        if let Some(bg) = layout_box.style.get("background-color") {
            self.parse_color(bg)
        } else if let Some(bg) = layout_box.style.get("background") {
            let parts: Vec<&str> = bg.split_whitespace().collect();
            for part in parts {
                if let Some(color) = self.parse_color(part) {
                    return Some(color);
                }
            }
            None
        } else {
            None
        }
    }

    fn get_border_color(&self, layout_box: &LayoutBox) -> Option<[f32; 4]> {
        if let Some(border) = layout_box.style.get("border") {
            let parts: Vec<&str> = border.split_whitespace().collect();
            for part in parts {
                if let Some(color) = self.parse_color(part) {
                    return Some(color);
                }
            }
        }
        if let Some(color) = layout_box.style.get("border-color") {
            self.parse_color(color)
        } else {
            None
        }
    }

    fn get_border_width(&self, layout_box: &LayoutBox) -> f32 {
        if let Some(border) = layout_box.style.get("border") {
            let parts: Vec<&str> = border.split_whitespace().collect();
            for part in parts {
                if part.ends_with("px") {
                    return part.trim_end_matches("px").parse().unwrap_or(0.0);
                }
            }
        }
        layout_box.dimensions.border.top
    }

    fn get_text_color(&self, layout_box: &LayoutBox) -> [f32; 4] {
        if let Some(color) = layout_box.style.get("color") {
            self.parse_color(color).unwrap_or([0.0, 0.0, 0.0, 1.0])
        } else {
            [0.0, 0.0, 0.0, 1.0]
        }
    }

    fn parse_color(&self, value: &str) -> Option<[f32; 4]> {
        let value = value.trim();
        
        if value == "transparent" {
            return Some([0.0, 0.0, 0.0, 0.0]);
        }

        if value.starts_with('#') {
            let hex = value.trim_start_matches('#');
            match hex.len() {
                6 => {
                    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                    return Some([r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]);
                }
                8 => {
                    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                    let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                    return Some([r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0]);
                }
                3 => {
                    let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
                    let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
                    let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
                    return Some([r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]);
                }
                _ => {}
            }
        }

        if value.starts_with("rgb(") || value.starts_with("rgba(") {
            let is_rgba = value.starts_with("rgba(");
            let inner = value.trim_start_matches("rgb(").trim_start_matches("rgba(");
            let inner = inner.trim_end_matches(')');
            let parts: Vec<&str> = inner.split(',').collect();
            
            if is_rgba && parts.len() == 4 {
                let r: f32 = parts[0].trim().parse().ok()?;
                let g: f32 = parts[1].trim().parse().ok()?;
                let b: f32 = parts[2].trim().parse().ok()?;
                let a: f32 = parts[3].trim().parse().ok()?;
                return Some([r / 255.0, g / 255.0, b / 255.0, a]);
            } else if parts.len() == 3 {
                let r: f32 = parts[0].trim().parse().ok()?;
                let g: f32 = parts[1].trim().parse().ok()?;
                let b: f32 = parts[2].trim().parse().ok()?;
                return Some([r / 255.0, g / 255.0, b / 255.0, 1.0]);
            }
        }

        match value {
            "black" => Some([0.0, 0.0, 0.0, 1.0]),
            "white" => Some([1.0, 1.0, 1.0, 1.0]),
            "red" => Some([1.0, 0.0, 0.0, 1.0]),
            "green" => Some([0.0, 0.5, 0.0, 1.0]),
            "blue" => Some([0.0, 0.0, 1.0, 1.0]),
            "yellow" => Some([1.0, 1.0, 0.0, 1.0]),
            "cyan" => Some([0.0, 1.0, 1.0, 1.0]),
            "magenta" => Some([1.0, 0.0, 1.0, 1.0]),
            "gray" | "grey" => Some([0.5, 0.5, 0.5, 1.0]),
            "lightgray" | "lightgrey" => Some([0.83, 0.83, 0.83, 1.0]),
            "darkgray" | "darkgrey" => Some([0.66, 0.66, 0.66, 1.0]),
            "orange" => Some([1.0, 0.65, 0.0, 1.0]),
            "pink" => Some([1.0, 0.75, 0.8, 1.0]),
            "purple" => Some([0.5, 0.0, 0.5, 1.0]),
            "brown" => Some([0.65, 0.16, 0.16, 1.0]),
            _ => None,
        }
    }

    fn get_debug_color(&self, depth: usize) -> [f32; 3] {
        let colors = [
            [0.3, 0.6, 0.9],
            [0.9, 0.3, 0.6],
            [0.6, 0.9, 0.3],
            [0.9, 0.6, 0.3],
            [0.3, 0.9, 0.6],
            [0.6, 0.3, 0.9],
        ];
        colors[depth % colors.len()]
    }
}

pub struct GlWindow {
    glfw: glfw::Glfw,
    window: glfw::Window,
    events: Receiver<(f64, glfw::WindowEvent)>,
}

impl GlWindow {
    pub fn new(width: u32, height: u32, title: &str) -> Result<Self, String> {
        let mut glfw = glfw::init(glfw::FAIL_ON_ERRORS)
            .map_err(|e| format!("Failed to init GLFW: {:?}", e))?;

        let (mut window, events) = glfw.create_window(width, height, title, glfw::WindowMode::Windowed)
            .ok_or("Failed to create GLFW window")?;

        window.set_key_polling(true);
        window.set_size_polling(true);
        window.make_current();
        glfw.set_swap_interval(glfw::SwapInterval::Sync(1));

        gl::load_with(|s| window.get_proc_address(s) as *const _);

        unsafe {
            gl::Enable(gl::BLEND);
            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
        }

        Ok(GlWindow {
            glfw,
            window,
            events,
        })
    }

    pub fn should_close(&self) -> bool {
        self.window.should_close()
    }

    pub fn poll_events(&mut self) -> Vec<glfw::WindowEvent> {
        self.glfw.poll_events();
        let mut events = Vec::new();
        for (_, event) in glfw::flush_messages(&self.events) {
            events.push(event);
        }
        events
    }

    pub fn swap_buffers(&mut self) {
        self.window.swap_buffers();
    }

    pub fn get_size(&self) -> (i32, i32) {
        self.window.get_size()
    }

    pub fn set_title(&mut self, title: &str) {
        self.window.set_title(title);
    }
}
