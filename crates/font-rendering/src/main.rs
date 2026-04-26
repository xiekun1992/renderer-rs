mod font;
mod shader;

use font::FontRenderer;
use glfw::{Action, Context, Key};
use shader::{Program, Shader};
use std::ffi::CStr;
use std::time::Duration;

static VERTEX_SHADER: &CStr = unsafe {
    CStr::from_bytes_with_nul_unchecked(
        b"#version 330 core\n\
        layout (location = 0) in vec2 aPos;\n\
        layout (location = 1) in vec2 aTexCoord;\n\
        out vec2 TexCoord;\n\
        uniform mat4 projection;\n\
        void main() {\n\
            gl_Position = projection * vec4(aPos, 0.0, 1.0);\n\
            TexCoord = aTexCoord;\n\
        }\0"
    )
};

static FRAGMENT_SHADER: &CStr = unsafe {
    CStr::from_bytes_with_nul_unchecked(
        b"#version 330 core\n\
        in vec2 TexCoord;\n\
        out vec4 FragColor;\n\
        uniform sampler2D textTexture;\n\
        uniform vec3 textColor;\n\
        void main() {\n\
            vec4 sampled = texture(textTexture, TexCoord);\n\
            FragColor = vec4(textColor, sampled.a);\n\
        }\0"
    )
};

fn load_system_font() -> Vec<u8> {
    let font_paths = [
        "C:\\Windows\\Fonts\\arial.ttf",
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ];

    for path in &font_paths {
        if let Ok(data) = std::fs::read(path) {
            if data.len() > 1000 {
                return data;
            }
        }
    }

    vec![0u8; 0]
}

fn main() {
    env_logger::init();

    let mut glfw = glfw::init(glfw::FAIL_ON_ERRORS).unwrap();

    let (mut window, events) = glfw.create_window(800, 600, "Font Rendering - Rust OpenGL", glfw::WindowMode::Windowed)
        .expect("Failed to create GLFW window");

    window.set_key_polling(true);
    window.make_current();
    glfw.set_swap_interval(glfw::SwapInterval::Sync(1));

    gl::load_with(|s| window.get_proc_address(s) as *const _);

    unsafe {
        gl::ClearColor(0.1, 0.1, 0.1, 1.0);
        gl::Enable(gl::BLEND);
        gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
    }

    let vertex_shader = Shader::from_source(VERTEX_SHADER, gl::VERTEX_SHADER)
        .expect("Failed to compile vertex shader");
    let fragment_shader = Shader::from_source(FRAGMENT_SHADER, gl::FRAGMENT_SHADER)
        .expect("Failed to compile fragment shader");
    let program = Program::new(&[vertex_shader, fragment_shader])
        .expect("Failed to link shader program");

    let projection: [f32; 16] = ortho(0.0, 800.0, 0.0, 600.0);

    unsafe {
        gl::UseProgram(program.id());
        let projection_loc = gl::GetUniformLocation(program.id(), b"projection\0".as_ptr() as *const i8);
        gl::UniformMatrix4fv(projection_loc, 1, gl::FALSE, projection.as_ptr());

        let text_color_loc = gl::GetUniformLocation(program.id(), b"textColor\0".as_ptr() as *const i8);
        gl::Uniform3f(text_color_loc, 1.0, 1.0, 1.0);
    }

    let font_data = load_system_font();
    let font_renderer = if !font_data.is_empty() {
        FontRenderer::new(&font_data, 32.0).ok()
    } else {
        None
    };

    let mut texture_id: gl::types::GLuint = 0;
    if font_renderer.is_some() {
        unsafe {
            gl::GenTextures(1, &mut texture_id);
            gl::BindTexture(gl::TEXTURE_2D, texture_id);

            let (width, height) = font_renderer.as_ref().unwrap().get_atlas_size();
            let data = font_renderer.as_ref().unwrap().get_texture_data();

            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                gl::RGBA as gl::types::GLint,
                width as gl::types::GLsizei,
                height as gl::types::GLsizei,
                0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                data.as_ptr() as *const _,
            );

            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE as gl::types::GLint);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as gl::types::GLint);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR as gl::types::GLint);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as gl::types::GLint);
        }
    }

    let mut last_time = std::time::Instant::now();
    let mut frame_count = 0;
    let mut fps = 0.0;

    while !window.should_close() {
        let current_time = std::time::Instant::now();
        let elapsed = current_time.duration_since(last_time);
        frame_count += 1;

        if elapsed >= Duration::from_secs(1) {
            fps = frame_count as f64 / elapsed.as_secs_f64();
            frame_count = 0;
            last_time = current_time;
            window.set_title(&format!("Font Rendering - FPS: {:.1}", fps));
        }

        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events) {
            handle_event(event);
        }

        unsafe {
            gl::Clear(gl::COLOR_BUFFER_BIT);

            gl::UseProgram(program.id());
            
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, texture_id);
            
            let text_tex_loc = gl::GetUniformLocation(program.id(), b"textTexture\0".as_ptr() as *const i8);
            gl::Uniform1i(text_tex_loc, 0);

            if let Some(ref fr) = font_renderer {
                fr.render_text("Hello World!", 100.0, 500.0, 1.0, &program);
                fr.render_text("Font Rendering in Rust!", 100.0, 450.0, 0.8, &program);
                fr.render_text("ABCDEFGHIJKLMNOPQRSTUVWXYZ", 100.0, 400.0, 0.6, &program);
                fr.render_text("abcdefghijklmnopqrstuvwxyz", 100.0, 370.0, 0.6, &program);
                fr.render_text("0123456789 !@#$%^&*()", 100.0, 340.0, 0.6, &program);
            }

            gl::BindVertexArray(0);
        }

        window.swap_buffers();
    }
}

fn ortho(left: f32, right: f32, bottom: f32, top: f32) -> [f32; 16] {
    let mut result = [0.0f32; 16];
    result[0] = 2.0 / (right - left);
    result[5] = 2.0 / (top - bottom);
    result[10] = -1.0;
    result[12] = -(right + left) / (right - left);
    result[13] = -(top + bottom) / (top - bottom);
    result[15] = 1.0;
    result
}

fn handle_event(event: glfw::WindowEvent) {
    match event {
        glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
            std::process::exit(0);
        }
        _ => {}
    }
}
