use layout_engine::bbox::{BoundingBox, ElementLayout, LayoutComparison};
use layout_engine::css_parser::CssStylesheet;
use layout_engine::html_parser::HtmlParser;
use layout_engine::layout::LayoutEngine;
use thirtyfour::prelude::*;

async fn setup_driver() -> WebDriverResult<WebDriver> {
    let mut caps = DesiredCapabilities::chrome();
    caps.add_arg("--headless")?;
    caps.add_arg("--window-size=800,600")?;
    caps.add_arg("--disable-gpu")?;
    caps.add_arg("--no-sandbox")?;
    caps.add_arg("--disable-dev-shm-usage")?;

    WebDriver::new("http://localhost:9515", caps).await
}

async fn get_browser_bounding_boxes(
    driver: &WebDriver,
    html: &str,
    css: &str,
) -> WebDriverResult<ElementLayout> {
    let full_html = format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <style>{}</style>
</head>
<body>{}</body>
</html>"#,
        css, html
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

fn get_engine_layout(html: &str, css: &str, viewport_width: f32, viewport_height: f32) -> ElementLayout {
    let document = HtmlParser::parse(html);
    let stylesheet = CssStylesheet::from_css(css);
    let engine = LayoutEngine::new(viewport_width, viewport_height);
    let layout_box = engine.layout(&document, &stylesheet);
    ElementLayout::from_layout_box(&layout_box)
}

#[tokio::test]
async fn test_body_bounding_box() -> WebDriverResult<()> {
    let driver = setup_driver().await?;

    let html = r#"<div id="main">Hello World</div>"#;
    let css = r#"
        body { margin: 0; padding: 0; }
        #main { width: 200px; height: 100px; }
    "#;

    let browser_layout = get_browser_bounding_boxes(&driver, html, css).await?;
    let engine_layout = get_engine_layout(html, css, 800.0, 600.0);

    println!("Browser body layout:");
    layout_engine::bbox::print_element_layout(&browser_layout, 0);

    println!("\nEngine body layout:");
    layout_engine::bbox::print_element_layout(&engine_layout, 0);

    let body_browser = browser_layout.find_by_tag("body").first().unwrap();
    let body_engine = engine_layout.find_by_tag("body").first().unwrap();

    let diff = body_browser.bounding_box.difference(&body_engine.bounding_box);
    println!("\nBody bounding box difference: {:?}", diff);

    assert!(
        diff.is_within_tolerance(10.0),
        "Body bounding boxes differ too much: {:?}",
        diff
    );

    driver.quit().await?;
    Ok(())
}

#[tokio::test]
async fn test_block_elements_layout() -> WebDriverResult<()> {
    let driver = setup_driver().await?;

    let html = r#"
        <header id="header">Header</header>
        <main id="content">Content</main>
        <footer id="footer">Footer</footer>
    "#;

    let css = r#"
        body { margin: 0; padding: 0; }
        #header { height: 50px; }
        #content { height: 400px; }
        #footer { height: 30px; }
    "#;

    let browser_layout = get_browser_bounding_boxes(&driver, html, css).await?;
    let engine_layout = get_engine_layout(html, css, 800.0, 600.0);

    let comparison = LayoutComparison::compare(&browser_layout, &engine_layout, 15.0);

    println!("Layout comparison:");
    if comparison.matches {
        println!("All elements match within tolerance!");
    } else {
        println!("Differences found:");
        for diff in &comparison.differences {
            println!(
                "  {}: expected {:?}, actual {:?}, diff: {:.1}",
                diff.selector,
                diff.expected,
                diff.actual,
                diff.difference.max_diff()
            );
        }
    }

    assert!(
        comparison.matches,
        "Layout differences exceed tolerance"
    );

    driver.quit().await?;
    Ok(())
}

#[tokio::test]
async fn test_padding_and_margin() -> WebDriverResult<()> {
    let driver = setup_driver().await?;

    let html = r#"<div id="box">Content</div>"#;
    let css = r#"
        body { margin: 0; padding: 0; }
        #box {
            width: 300px;
            height: 200px;
            padding: 20px;
            margin: 10px;
        }
    "#;

    let browser_layout = get_browser_bounding_boxes(&driver, html, css).await?;
    let engine_layout = get_engine_layout(html, css, 800.0, 600.0);

    let browser_box = browser_layout.find_by_id("box").unwrap();
    let engine_box = engine_layout.find_by_id("box").unwrap();

    println!("Browser #box: {:?}", browser_box.bounding_box);
    println!("Engine #box: {:?}", engine_box.bounding_box);

    let diff = browser_box.bounding_box.difference(&engine_box.bounding_box);
    println!("Difference: {:?}", diff);

    assert!(
        diff.is_within_tolerance(15.0),
        "Box bounding boxes differ too much: {:?}",
        diff
    );

    driver.quit().await?;
    Ok(())
}

#[tokio::test]
async fn test_nested_elements() -> WebDriverResult<()> {
    let driver = setup_driver().await?;

    let html = r#"
        <div id="container">
            <div id="inner1">Inner 1</div>
            <div id="inner2">Inner 2</div>
        </div>
    "#;

    let css = r#"
        body { margin: 0; padding: 0; }
        #container {
            width: 400px;
            height: 300px;
            padding: 20px;
        }
        #inner1 {
            width: 100%;
            height: 100px;
        }
        #inner2 {
            width: 100%;
            height: 100px;
        }
    "#;

    let browser_layout = get_browser_bounding_boxes(&driver, html, css).await?;
    let engine_layout = get_engine_layout(html, css, 800.0, 600.0);

    let comparison = LayoutComparison::compare(&browser_layout, &engine_layout, 20.0);

    println!("Nested elements comparison:");
    for diff in &comparison.differences {
        println!(
            "  {}: expected {:?}, actual {:?}",
            diff.selector, diff.expected, diff.actual
        );
    }

    driver.quit().await?;
    Ok(())
}
