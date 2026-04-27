use layout_engine::bbox::{print_element_layout, BoundingBox, ElementLayout, LayoutComparison};
use layout_engine::css_parser::CssStylesheet;
use layout_engine::html_parser::HtmlParser;
use layout_engine::layout::LayoutEngine;
use thirtyfour::prelude::*;

const TEST_HTML: &str = r#"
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

const TEST_CSS: &str = r#"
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

async fn setup_driver() -> WebDriverResult<WebDriver> {
    let mut caps = DesiredCapabilities::chrome();
    caps.add_arg("--headless")?;
    caps.add_arg("--window-size=800,600")?;
    caps.add_arg("--disable-gpu")?;
    caps.add_arg("--no-sandbox")?;
    caps.add_arg("--disable-dev-shm-usage")?;

    WebDriver::new("http://localhost:9515", caps).await
}

async fn get_browser_layout(driver: &WebDriver) -> WebDriverResult<ElementLayout> {
    let full_html = format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <style>{}</style>
</head>
{}
</html>"#,
        TEST_CSS, TEST_HTML
    );

    let data_url = format!(
        "data:text/html;charset=utf-8,{}",
        urlencoding::encode(&full_html)
    );

    driver.goto(&data_url).await?;

    let body_element = driver.find(ByTag("body")).await?;
    let layout = get_element_layout(driver, &body_element).await?;

    Ok(layout)
}

async fn get_element_layout(driver: &WebDriver, element: &WebElement) -> WebDriverResult<ElementLayout> {
    let rect = element.rect().await?;
    let tag_name = element.tag_name().await?.to_lowercase();
    let id = element.attr("id").await?;
    let class_attr = element.attr("class").await?;
    let classes: Vec<String> = class_attr
        .map(|c| c.split_whitespace().map(|s| s.to_string()).collect())
        .unwrap_or_default();

    let bounding_box = BoundingBox::new(rect.x as f32, rect.y as f32, rect.width as f32, rect.height as f32);

    let children_elements = element.find_all(ByXPath("./*")).await?;
    let mut children = Vec::new();

    for child in children_elements {
        let child_layout = get_element_layout(driver, &child).await?;
        children.push(child_layout);
    }

    Ok(ElementLayout::new(tag_name, id, classes, bounding_box))
}

fn get_engine_layout() -> ElementLayout {
    let document = HtmlParser::parse(TEST_HTML);
    let stylesheet = CssStylesheet::from_css(TEST_CSS);
    let engine = LayoutEngine::new(800.0, 600.0);
    let layout_box = engine.layout(&document, &stylesheet);
    ElementLayout::from_layout_box(&layout_box)
}

fn print_bbox_comparison(browser: &ElementLayout, engine: &ElementLayout, id: &str) {
    let browser_elem = browser.find_by_id(id);
    let engine_elem = engine.find_by_id(id);

    match (browser_elem, engine_elem) {
        (Some(b), Some(e)) => {
            let bb = &b.bounding_box;
            let eb = &e.bounding_box;
            let diff = bb.difference(eb);

            println!(
                "  #{}:",
                id
            );
            println!(
                "    Browser:  x={:7.1} y={:7.1} w={:7.1} h={:7.1}",
                bb.x, bb.y, bb.width, bb.height
            );
            println!(
                "    Engine:   x={:7.1} y={:7.1} w={:7.1} h={:7.1}",
                eb.x, eb.y, eb.width, eb.height
            );
            println!(
                "    Diff:     x={:7.1} y={:7.1} w={:7.1} h={:7.1}",
                diff.x_diff, diff.y_diff, diff.width_diff, diff.height_diff
            );
            println!();
        }
        _ => {
            println!("  #{}: NOT FOUND", id);
        }
    }
}

#[tokio::test]
async fn test_full_layout_comparison() -> WebDriverResult<()> {
    println!("\n========================================");
    println!("  Full Layout Comparison Test");
    println!("========================================\n");

    let driver = setup_driver().await?;

    println!("Getting browser layout...");
    let browser_layout = get_browser_layout(&driver).await?;

    println!("Computing engine layout...");
    let engine_layout = get_engine_layout();

    println!("\n--- Browser Layout ---\n");
    print_element_layout(&browser_layout, 0);

    println!("\n--- Engine Layout ---\n");
    print_element_layout(&engine_layout, 0);

    println!("\n--- Bounding Box Comparison ---\n");

    let elements_to_check = [
        "body", "header", "nav", "main", "article1", "sidebar", "footer", "para1", "para2"
    ];

    for id in &elements_to_check {
        print_bbox_comparison(&browser_layout, &engine_layout, id);
    }

    let tolerance = 50.0;
    println!("--- Layout Comparison (tolerance: {}) ---\n", tolerance);

    let comparison = LayoutComparison::compare(&browser_layout, &engine_layout, tolerance);

    if comparison.matches {
        println!("SUCCESS: All elements match within tolerance!");
    } else {
        println!("DIFFERENCES FOUND:");
        for diff in &comparison.differences {
            println!(
                "  {}: max_diff={:.1}",
                diff.selector,
                diff.difference.max_diff()
            );
        }
    }

    driver.quit().await?;

    println!("\n========================================");
    println!("  Test Complete");
    println!("========================================\n");

    Ok(())
}

#[tokio::test]
async fn test_body_element() -> WebDriverResult<()> {
    let driver = setup_driver().await?;
    let browser_layout = get_browser_layout(&driver).await?;
    let engine_layout = get_engine_layout();

    println!("\n--- Body Element Test ---\n");

    let browser_body = browser_layout.find_by_tag("body").first();
    let engine_body = engine_layout.find_by_tag("body").first();

    if let (Some(b), Some(e)) = (browser_body, engine_body) {
        let diff = b.bounding_box.difference(&e.bounding_box);
        println!("Browser body: {:?}", b.bounding_box);
        println!("Engine body:  {:?}", e.bounding_box);
        println!("Difference: {:?}", diff);

        assert!(
            diff.is_within_tolerance(20.0),
            "Body bounding boxes differ too much"
        );
    }

    driver.quit().await?;
    Ok(())
}

#[tokio::test]
async fn test_header_element() -> WebDriverResult<()> {
    let driver = setup_driver().await?;
    let browser_layout = get_browser_layout(&driver).await?;
    let engine_layout = get_engine_layout();

    println!("\n--- Header Element Test ---\n");

    if let (Some(b), Some(e)) = (
        browser_layout.find_by_id("header"),
        engine_layout.find_by_id("header"),
    ) {
        let diff = b.bounding_box.difference(&e.bounding_box);
        println!("Browser #header: {:?}", b.bounding_box);
        println!("Engine #header:  {:?}", e.bounding_box);
        println!("Difference: {:?}", diff);

        assert!(
            diff.is_within_tolerance(30.0),
            "Header bounding boxes differ too much"
        );
    }

    driver.quit().await?;
    Ok(())
}

#[tokio::test]
async fn test_main_element() -> WebDriverResult<()> {
    let driver = setup_driver().await?;
    let browser_layout = get_browser_layout(&driver).await?;
    let engine_layout = get_engine_layout();

    println!("\n--- Main Element Test ---\n");

    if let (Some(b), Some(e)) = (
        browser_layout.find_by_id("main"),
        engine_layout.find_by_id("main"),
    ) {
        let diff = b.bounding_box.difference(&e.bounding_box);
        println!("Browser #main: {:?}", b.bounding_box);
        println!("Engine #main:  {:?}", e.bounding_box);
        println!("Difference: {:?}", diff);

        assert!(
            diff.is_within_tolerance(30.0),
            "Main bounding boxes differ too much"
        );
    }

    driver.quit().await?;
    Ok(())
}
