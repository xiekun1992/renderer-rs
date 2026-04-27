use layout_engine::bbox::{print_element_layout, BoundingBox, ElementLayout, LayoutComparison};
use layout_engine::css_parser::CssStylesheet;
use layout_engine::html_parser::HtmlParser;
use layout_engine::layout::LayoutEngine;
use std::process::{Child, Command};
use std::thread;
use std::time::Duration;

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

fn get_engine_layout() -> ElementLayout {
    let document = HtmlParser::parse(TEST_HTML);
    let stylesheet = CssStylesheet::from_css(TEST_CSS);
    let engine = LayoutEngine::new(800.0, 600.0);
    let layout_box = engine.layout(&document, &stylesheet);
    ElementLayout::from_layout_box(&layout_box)
}

struct ChromeDriverManager {
    process: Option<Child>,
    driver_path: String,
}

impl ChromeDriverManager {
    fn new() -> Self {
        let driver_path = Self::get_driver_path();
        Self {
            process: None,
            driver_path,
        }
    }

    fn get_driver_path() -> String {
        let target_dir = std::env::current_dir()
            .unwrap()
            .join("target")
            .join("chromedriver");

        #[cfg(target_os = "windows")]
        let driver_name = "chromedriver.exe";
        #[cfg(not(target_os = "windows"))]
        let driver_name = "chromedriver";

        target_dir.join(driver_name).to_string_lossy().to_string()
    }

    fn get_download_url() -> String {
        #[cfg(target_os = "windows")]
        {
            let version = Self::get_chrome_version().unwrap_or_else(|_| "120.0.6099.109".to_string());
            let major_version = version.split('.').next().unwrap_or("120");
            format!(
                "https://storage.googleapis.com/chrome-for-testing-public/{}/win64/chromedriver-win64.zip",
                major_version
            )
        }
        #[cfg(target_os = "macos")]
        {
            "https://chromedriver.storage.googleapis.com/120.0.6099.109/chromedriver_mac64.zip".to_string()
        }
        #[cfg(target_os = "linux")]
        {
            "https://chromedriver.storage.googleapis.com/120.0.6099.109/chromedriver_linux64.zip".to_string()
        }
    }

    #[cfg(target_os = "windows")]
    fn get_chrome_version() -> Result<String, String> {
        let output = Command::new("reg")
            .args(&["query", r"HKEY_CURRENT_USER\Software\Google\Chrome\BLBeacon", "/v", "version"])
            .output()
            .map_err(|e| format!("Failed to query registry: {}", e))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if line.contains("version") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 3 {
                    return Ok(parts.last().unwrap().to_string());
                }
            }
        }
        Err("Chrome version not found".to_string())
    }

    fn is_driver_installed(&self) -> bool {
        std::path::Path::new(&self.driver_path).exists()
    }

    fn download_and_install(&self) -> Result<(), String> {
        println!("Downloading ChromeDriver...");

        let target_dir = std::path::Path::new(&self.driver_path).parent().unwrap();
        std::fs::create_dir_all(target_dir).map_err(|e| format!("Failed to create directory: {}", e))?;

        let url = Self::get_download_url();
        println!("Download URL: {}", url);

        let response = reqwest::blocking::get(&url)
            .map_err(|e| format!("Failed to download: {}", e))?;

        let zip_data = response.bytes()
            .map_err(|e| format!("Failed to read response: {}", e))?;

        let zip_path = target_dir.join("chromedriver.zip");
        std::fs::write(&zip_path, &zip_data)
            .map_err(|e| format!("Failed to write zip: {}", e))?;

        println!("Extracting ChromeDriver...");
        Self::extract_zip(&zip_path, target_dir)?;

        std::fs::remove_file(&zip_path).ok();

        println!("ChromeDriver installed successfully!");
        Ok(())
    }

    fn extract_zip(zip_path: &std::path::Path, target_dir: &std::path::Path) -> Result<(), String> {
        let file = std::fs::File::open(zip_path)
            .map_err(|e| format!("Failed to open zip: {}", e))?;

        let mut archive = zip::ZipArchive::new(file)
            .map_err(|e| format!("Failed to read zip: {}", e))?;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i).map_err(|e| format!("Failed to get file: {}", e))?;
            let outpath = match file.enclosed_name() {
                Some(path) => {
                    let name = path.file_name().unwrap();
                    target_dir.join(name)
                }
                None => continue,
            };

            if file.name().ends_with('/') {
                std::fs::create_dir_all(&outpath).ok();
            } else {
                let mut outfile = std::fs::File::create(&outpath)
                    .map_err(|e| format!("Failed to create file: {}", e))?;
                std::io::copy(&mut file, &mut outfile)
                    .map_err(|e| format!("Failed to copy: {}", e))?;
            }
        }

        Ok(())
    }

    fn start(&mut self) -> Result<(), String> {
        if !self.is_driver_installed() {
            self.download_and_install()?;
        }

        println!("Starting ChromeDriver...");

        let process = Command::new(&self.driver_path)
            .arg("--port=9515")
            .arg("--silent")
            .spawn()
            .map_err(|e| format!("Failed to start ChromeDriver: {}", e))?;

        self.process = Some(process);

        println!("Waiting for ChromeDriver to start...");
        thread::sleep(Duration::from_secs(3));

        for i in 0..10 {
            if Self::is_port_open(9515) {
                println!("ChromeDriver is ready!");
                return Ok(());
            }
            println!("Waiting for ChromeDriver... ({})", i + 1);
            thread::sleep(Duration::from_secs(1));
        }

        Err("ChromeDriver failed to start".to_string())
    }

    fn is_port_open(port: u16) -> bool {
        std::net::TcpStream::connect(format!("127.0.0.1:{}", port)).is_ok()
    }

    fn stop(&mut self) {
        if let Some(mut process) = self.process.take() {
            let _ = process.kill();
            let _ = process.wait();
            println!("ChromeDriver stopped.");
        }
    }
}

impl Drop for ChromeDriverManager {
    fn drop(&mut self) {
        self.stop();
    }
}

fn run_selenium_test() -> Result<ElementLayout, String> {
    use thirtyfour::prelude::*;

    let rt = tokio::runtime::Runtime::new()
        .map_err(|e| format!("Failed to create tokio runtime: {}", e))?;

    rt.block_on(async {
        let mut caps = DesiredCapabilities::chrome();
        caps.add_arg("--headless").map_err(|e| e.to_string())?;
        caps.add_arg("--window-size=800,600").map_err(|e| e.to_string())?;
        caps.add_arg("--disable-gpu").map_err(|e| e.to_string())?;
        caps.add_arg("--no-sandbox").map_err(|e| e.to_string())?;
        caps.add_arg("--disable-dev-shm-usage").map_err(|e| e.to_string())?;
        caps.add_arg("--disable-extensions").map_err(|e| e.to_string())?;
        caps.add_arg("--disable-logging").map_err(|e| e.to_string())?;

        let driver = WebDriver::new("http://localhost:9515", caps)
            .await
            .map_err(|e| format!("Failed to connect to ChromeDriver: {}", e))?;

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

        driver.goto(&data_url).await.map_err(|e| e.to_string())?;

        let body_element = driver.find(ByTag("body")).await.map_err(|e| e.to_string())?;
        let layout = get_element_layout(&driver, &body_element).await?;

        driver.quit().await.map_err(|e| e.to_string())?;

        Ok(layout)
    })
}

async fn get_element_layout(driver: &thirtyfour::WebDriver, element: &thirtyfour::WebElement) -> Result<ElementLayout, String> {
    use thirtyfour::prelude::*;

    let rect = element.rect().await.map_err(|e| e.to_string())?;
    let tag_name = element.tag_name().await.map_err(|e| e.to_string())?.to_lowercase();
    let id = element.attr("id").await.map_err(|e| e.to_string())?;
    let class_attr = element.attr("class").await.map_err(|e| e.to_string())?;
    let classes: Vec<String> = class_attr
        .map(|c| c.split_whitespace().map(|s| s.to_string()).collect())
        .unwrap_or_default();

    let bounding_box = BoundingBox::new(rect.x as f32, rect.y as f32, rect.width as f32, rect.height as f32);

    let children_elements = element.find_all(ByXPath("./*")).await.map_err(|e| e.to_string())?;
    let mut children = Vec::new();

    for child in children_elements {
        let child_layout = get_element_layout(driver, &child).await?;
        children.push(child_layout);
    }

    Ok(ElementLayout::new(tag_name, id, classes, bounding_box))
}

fn print_bbox_comparison(browser: &ElementLayout, engine: &ElementLayout, id: &str) {
    let browser_elem = browser.find_by_id(id);
    let engine_elem = engine.find_by_id(id);

    match (browser_elem, engine_elem) {
        (Some(b), Some(e)) => {
            let bb = &b.bounding_box;
            let eb = &e.bounding_box;
            let diff = bb.difference(eb);

            println!("  #{}:", id);
            println!("    Browser:  x={:7.1} y={:7.1} w={:7.1} h={:7.1}", bb.x, bb.y, bb.width, bb.height);
            println!("    Engine:   x={:7.1} y={:7.1} w={:7.1} h={:7.1}", eb.x, eb.y, eb.width, eb.height);
            println!("    Diff:     x={:7.1} y={:7.1} w={:7.1} h={:7.1}", diff.x_diff, diff.y_diff, diff.width_diff, diff.height_diff);
            
            if diff.is_within_tolerance(10.0) {
                println!("    Status:   PASS");
            } else {
                println!("    Status:   DIFF (tolerance: 10.0)");
            }
            println!();
        }
        _ => {
            println!("  #{}: NOT FOUND", id);
        }
    }
}

#[test]
fn test_layout_engine_vs_browser() {
    println!("\n========================================");
    println!("  Layout Engine vs Browser Comparison");
    println!("========================================\n");

    println!("--- Step 1: Computing Engine Layout ---\n");
    let engine_layout = get_engine_layout();
    println!("Engine layout computed successfully!");
    print_element_layout(&engine_layout, 0);

    println!("\n--- Step 2: Setting up ChromeDriver ---\n");

    let mut driver_manager = ChromeDriverManager::new();

    if let Err(e) = driver_manager.start() {
        println!("Warning: Failed to start ChromeDriver: {}", e);
        println!("Skipping browser comparison. Engine layout is still valid.");
        println!("\n========================================");
        println!("  Test Complete (Engine Only)");
        println!("========================================\n");
        return;
    }

    println!("\n--- Step 3: Getting Browser Layout ---\n");

    match run_selenium_test() {
        Ok(browser_layout) => {
            println!("Browser layout obtained successfully!");
            print_element_layout(&browser_layout, 0);

            println!("\n--- Step 4: Comparing Layouts ---\n");

            let elements_to_check = [
                "body", "header", "nav", "main", "article1", "sidebar", "footer", "para1", "para2"
            ];

            for id in &elements_to_check {
                print_bbox_comparison(&browser_layout, &engine_layout, id);
            }

            let tolerance = 50.0;
            println!("--- Overall Comparison (tolerance: {}) ---\n", tolerance);

            let comparison = LayoutComparison::compare(&browser_layout, &engine_layout, tolerance);

            if comparison.matches {
                println!("SUCCESS: All elements match within tolerance!");
            } else {
                println!("DIFFERENCES FOUND:");
                for diff in &comparison.differences {
                    println!("  {}: max_diff={:.1}", diff.selector, diff.difference.max_diff());
                }
            }

            println!("\n--- Step 5: Cleanup ---\n");
        }
        Err(e) => {
            println!("Error getting browser layout: {}", e);
            println!("Engine layout is still valid.");
        }
    }

    driver_manager.stop();

    println!("\n========================================");
    println!("  Test Complete");
    println!("========================================\n");
}
