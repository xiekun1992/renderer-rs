use glfw::{Action, Key};
use layout_engine::{HtmlParser, LayoutEngine};
use render_engine::{GlWindow, LayoutRenderer};
use std::time::Duration;

const HTML_EXAMPLE: &str = r#"
<!DOCTYPE html>
<html>
<head>
    <style>
        body {
            margin: 0;
            padding: 20px;
        }
        .header {
            width: 100%;
            height: 60px;
            background-color: #2196F3;
            margin-bottom: 10px;
        }
        .sidebar {
            width: 200px;
            height: 400px;
            background-color: #4CAF50;
            float: left;
            margin-right: 10px;
        }
        .content {
            height: 400px;
            background-color: #FF9800;
            overflow: hidden;
        }
        .footer {
            width: 100%;
            height: 40px;
            background-color: #9C27B0;
            margin-top: 10px;
        }
        .box {
            width: 100px;
            height: 100px;
            background-color: #E91E63;
            margin: 10px;
        }
        .flex-container {
            display: flex;
            background-color: #00BCD4;
            padding: 10px;
        }
        .flex-item {
            width: 80px;
            height: 80px;
            background-color: #FF5722;
            margin: 5px;
        }
    </style>
</head>
<body>
    <div class="header"></div>
    <div class="sidebar"></div>
    <div class="content">
        <div class="flex-container">
            <div class="flex-item"></div>
            <div class="flex-item"></div>
            <div class="flex-item"></div>
        </div>
    </div>
    <div class="footer"></div>
</body>
</html>
"#;

fn main() {
    env_logger::init();

    let width = 800;
    let height = 600;

    let mut window = GlWindow::new(width, height, "Layout Engine Renderer").unwrap();
    let mut renderer = LayoutRenderer::new(width, height).unwrap();

    let parser = HtmlParser::new();
    let document = parser.parse(HTML_EXAMPLE);
    
    let layout_engine = LayoutEngine::new(width as f32, height as f32);
    let stylesheet = layout_engine::CssStylesheet::new();
    let layout_box = layout_engine.layout(&document, &stylesheet);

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
            window.set_title(&format!("Layout Engine Renderer - FPS: {:.1}", fps));
        }

        for event in window.poll_events() {
            match event {
                glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                    std::process::exit(0);
                }
                glfw::WindowEvent::Size(w, h) => {
                    renderer.resize(w as u32, h as u32);
                    unsafe {
                        gl::Viewport(0, 0, w, h);
                    }
                }
                _ => {}
            }
        }

        renderer.render(&layout_box);
        window.swap_buffers();
    }
}
