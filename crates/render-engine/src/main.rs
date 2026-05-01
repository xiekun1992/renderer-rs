use glfw::{Action, Key};
use layout_engine::{HtmlParser, LayoutEngine, CssStylesheet};
use layout_engine::layout::{LayoutBox, BoxType};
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

fn extract_css(html: &str) -> String {
    let mut css = String::new();
    let mut in_style = false;
    
    for line in html.lines() {
        let trimmed = line.trim();
        
        if trimmed.contains("<style>") {
            in_style = true;
            continue;
        }
        
        if trimmed.contains("</style>") {
            in_style = false;
            continue;
        }
        
        if in_style {
            css.push_str(line);
            css.push('\n');
        }
    }
    
    css
}

fn main() {
    env_logger::init();

    let width = 800;
    let height = 600;

    println!("Creating window...");
    let mut window = match GlWindow::new(width, height, "Renderer") {
        Ok(w) => w,
        Err(e) => {
            eprintln!("Failed to create window: {}", e);
            return;
        }
    };
    println!("Window created successfully!");

    println!("Creating renderer...");
    let mut renderer = match LayoutRenderer::new(width, height) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Failed to create renderer: {}", e);
            return;
        }
    };
    println!("Renderer created successfully!");

    println!("Parsing HTML...");
    let document = HtmlParser::parse(HTML_EXAMPLE);
    println!("HTML parsed successfully!");

    println!("Extracting CSS...");
    let css = extract_css(HTML_EXAMPLE);
    println!("CSS extracted: {} rules", css.lines().filter(|l| l.contains('{')).count());

    println!("Parsing CSS...");
    let stylesheet = CssStylesheet::from_css(&css);
    println!("CSS parsed: {} rules", stylesheet.rules.len());

    println!("Creating layout engine...");
    let layout_engine = LayoutEngine::new(width as f32, height as f32);
    let layout_box = layout_engine.layout(&document, &stylesheet);
    println!("Layout created successfully!");
    
    println!("\n=== Layout Tree ===");
    print_layout_box(&layout_box, 0);
    println!("===================\n");

    println!("Starting render loop...");
    println!("Press ESC to exit.");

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
            window.set_title(&format!("Renderer - FPS: {:.1}", fps));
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

fn print_layout_box(layout_box: &LayoutBox, indent: usize) {
    let prefix = "  ".repeat(indent);
    
    let type_str = match &layout_box.box_type {
        BoxType::BlockNode(elem) => format!("Block({})", elem.tag_name),
        BoxType::InlineNode(elem) => format!("Inline({})", elem.tag_name),
        BoxType::AnonymousBlock => "Anonymous".to_string(),
    };
    
    let rect = &layout_box.content_rect;
    let none_val = "none".to_string();
    let bg = layout_box.style.get("background-color").unwrap_or(&none_val);
    
    println!(
        "{}{}: x={:.1}, y={:.1}, w={:.1}, h={:.1}, bg={}",
        prefix, type_str, rect.x, rect.y, rect.width, rect.height, bg
    );
    
    for child in &layout_box.children {
        print_layout_box(child, indent + 1);
    }
}
