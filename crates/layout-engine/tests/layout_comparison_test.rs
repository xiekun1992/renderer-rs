use layout_engine::bbox::{print_element_layout, BoundingBox, ElementLayout, LayoutComparison};
use layout_engine::css_parser::CssStylesheet;
use layout_engine::html_parser::HtmlParser;
use layout_engine::layout::LayoutEngine;

const HTML: &str = r#"
<!DOCTYPE html>
<html>
<head>
    <title>Layout Test</title>
</head>
<body>
    <header id="header">
        <h1>Header Title</h1>
        <nav id="nav">
            <a href="#" id="link1">Link 1</a>
            <a href="#" id="link2">Link 2</a>
        </nav>
    </header>
    <main id="main">
        <article id="article1" class="post">
            <h2>Article Title</h2>
            <p id="para1">This is paragraph 1.</p>
            <p id="para2">This is paragraph 2.</p>
        </article>
        <aside id="sidebar">
            <h3>Sidebar</h3>
            <ul id="list">
                <li id="item1">Item 1</li>
                <li id="item2">Item 2</li>
            </ul>
        </aside>
    </main>
    <footer id="footer">
        <p id="copyright">Copyright 2024</p>
    </footer>
</body>
</html>
"#;

const CSS: &str = r#"
* {
    box-sizing: border-box;
}

html, body {
    margin: 0;
    padding: 0;
    width: 100%;
}

body {
    font-family: Arial, sans-serif;
    font-size: 16px;
    line-height: 1.5;
}

#header {
    display: block;
    width: 100%;
    height: 80px;
    padding: 10px 20px;
    margin: 0;
}

#nav {
    display: block;
    margin-top: 10px;
}

#main {
    display: block;
    width: 100%;
    min-height: 400px;
    padding: 20px;
    margin: 0;
}

#article1 {
    display: block;
    width: 70%;
    padding: 15px;
    margin-bottom: 20px;
}

#sidebar {
    display: block;
    width: 25%;
    padding: 10px;
    margin-left: 5%;
}

#footer {
    display: block;
    width: 100%;
    height: 50px;
    padding: 10px 20px;
    margin-top: 20px;
}

h1 {
    margin: 0;
    font-size: 24px;
}

h2 {
    margin: 0 0 10px 0;
    font-size: 20px;
}

h3 {
    margin: 0 0 10px 0;
    font-size: 18px;
}

p {
    margin: 5px 0;
}

.post {
    padding: 20px;
}

ul {
    margin: 0;
    padding-left: 20px;
}

li {
    margin: 5px 0;
}
"#;

fn compute_engine_layout() -> ElementLayout {
    let document = HtmlParser::parse(HTML);
    let stylesheet = CssStylesheet::from_css(CSS);
    let engine = LayoutEngine::new(800.0, 600.0);
    let layout_box = engine.layout(&document, &stylesheet);
    ElementLayout::from_layout_box(&layout_box)
}

fn print_comparison(engine_layout: &ElementLayout) {
    println!("=== Layout Engine Output ===\n");
    print_element_layout(engine_layout, 0);

    println!("\n=== Key Elements Bounding Boxes ===\n");

    let elements_to_check = [
        ("body", "body"),
        ("#header", "header"),
        ("#nav", "nav"),
        ("#main", "main"),
        ("#article1", "article1"),
        ("#sidebar", "sidebar"),
        ("#footer", "footer"),
    ];

    for (name, id) in &elements_to_check {
        if let Some(elem) = engine_layout.find_by_id(id) {
            let bb = &elem.bounding_box;
            println!(
                "{:15} x={:7.1} y={:7.1} width={:7.1} height={:7.1}",
                name, bb.x, bb.y, bb.width, bb.height
            );
        }
    }
}

fn main() {
    println!("========================================");
    println!("  Layout Engine Test");
    println!("========================================\n");

    println!("HTML Document:\n");
    println!("{}", HTML);
    println!("\n----------------------------------------\n");

    println!("CSS Stylesheet:\n");
    println!("{}", CSS);
    println!("\n----------------------------------------\n");

    let engine_layout = compute_engine_layout();
    print_comparison(&engine_layout);

    println!("\n=== Layout Tree Summary ===\n");

    fn count_elements(layout: &ElementLayout) -> (usize, usize) {
        let mut total = 1;
        let mut with_id = if layout.id.is_some() { 1 } else { 0 };

        for child in &layout.children {
            let (t, w) = count_elements(child);
            total += t;
            with_id += w;
        }

        (total, with_id)
    }

    let (total, with_id) = count_elements(&engine_layout);
    println!("Total elements: {}", total);
    println!("Elements with ID: {}", with_id);

    println!("\n=== Test Complete ===\n");
    println!("To compare with Selenium:");
    println!("1. Start ChromeDriver: chromedriver --port=9515");
    println!("2. Run: cargo test -p layout-engine --test selenium_tests -- --nocapture");
}
