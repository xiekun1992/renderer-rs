use layout_engine::bbox::print_element_layout;
use layout_engine::css_parser::CssStylesheet;
use layout_engine::html_parser::{HtmlParser, print_dom};
use layout_engine::layout::{LayoutEngine, print_layout_box};
use layout_engine::renderer::{Renderer, TextRenderer};

fn main() {
    env_logger::init();

    println!("=== HTML/CSS Layout Engine Demo ===\n");

    let html = r#"
        <!DOCTYPE html>
        <html>
            <head>
                <title>Layout Engine Demo</title>
            </head>
            <body>
                <header id="header" class="main-header">
                    <h1>Welcome to Layout Engine</h1>
                    <nav>
                        <a href="#home">Home</a>
                        <a href="#about">About</a>
                        <a href="#contact">Contact</a>
                    </nav>
                </header>
                <main id="content">
                    <article class="post">
                        <h2>Article Title</h2>
                        <p>This is a paragraph with some text content.</p>
                        <p>Another paragraph with more content.</p>
                    </article>
                    <aside class="sidebar">
                        <h3>Sidebar</h3>
                        <ul>
                            <li>Item 1</li>
                            <li>Item 2</li>
                            <li>Item 3</li>
                        </ul>
                    </aside>
                </main>
                <footer id="footer">
                    <p>Copyright 2024</p>
                </footer>
            </body>
        </html>
    "#;

    let css = r#"
        body {
            margin: 0;
            padding: 20px;
            background-color: white;
        }
        
        header {
            display: block;
            margin-bottom: 20px;
            padding: 10px;
        }
        
        nav {
            display: block;
            margin: 10px 0;
        }
        
        main {
            display: block;
            margin: 20px 0;
        }
        
        article {
            display: block;
            padding: 15px;
            margin-bottom: 20px;
        }
        
        aside {
            display: block;
            width: 200px;
            padding: 10px;
        }
        
        footer {
            display: block;
            margin-top: 20px;
            padding: 10px;
        }
        
        h1 {
            margin: 0 0 10px 0;
        }
        
        h2 {
            margin: 10px 0;
        }
        
        p {
            margin: 5px 0;
        }
        
        .post {
            padding: 20px;
        }
        
        .sidebar {
            width: 250px;
        }
        
        #header {
            padding: 15px 20px;
        }
        
        #footer {
            padding: 10px 20px;
        }
    "#;

    println!("--- Parsing HTML ---\n");
    let document = HtmlParser::parse(html);
    println!("DOM Tree:");
    print_dom(&document, 0);

    println!("\n--- Parsing CSS ---\n");
    let stylesheet = CssStylesheet::from_css(css);
    println!("Found {} CSS rules", stylesheet.rules.len());

    for (i, rule) in stylesheet.rules.iter().enumerate() {
        println!(
            "Rule {}: {} -> {} declarations",
            i + 1,
            rule.selectors.join(", "),
            rule.declarations.len()
        );
    }

    println!("\n--- Computing Layout ---\n");
    let engine = LayoutEngine::new(800.0, 600.0);
    let layout_tree = engine.layout(&document, &stylesheet);

    println!("Layout Tree:");
    print_layout_box(&layout_tree, 0);

    println!("\n--- Element Layout (Bounding Boxes) ---\n");
    let element_layout = layout_engine::bbox::ElementLayout::from_layout_box(&layout_tree);
    print_element_layout(&element_layout, 0);

    println!("\n--- Text Renderer Output ---\n");
    TextRenderer::render(&layout_tree, 0);

    println!("\n--- ASCII Renderer Output ---\n");
    let mut renderer = Renderer::new(80, 40);
    renderer.render(&layout_tree);
    renderer.print();

    println!("\n=== Demo Complete ===");
}
