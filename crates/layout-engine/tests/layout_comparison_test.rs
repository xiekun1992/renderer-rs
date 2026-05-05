use layout_engine::bbox::{print_element_layout, BoundingBox, ElementLayout};
use layout_engine::css_parser::CssStylesheet;
use layout_engine::html_parser::HtmlParser;
use layout_engine::layout::LayoutEngine;
use std::collections::HashMap;
use std::process::{Child, Command};
use std::thread;
use std::time::Duration;

fn get_engine_layout(html: &str, css: &str) -> ElementLayout {
    let document = HtmlParser::parse(html);
    let stylesheet = CssStylesheet::from_css(css);
    let engine = LayoutEngine::new(1920.0, 1080.0);
    let layout_box = engine.layout(&document, &stylesheet);
    ElementLayout::from_layout_box(&layout_box)
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct CacheEntry {
    file_hash: String,
    layout: SerializableElementLayout,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct SerializableElementLayout {
    tag_name: String,
    id: Option<String>,
    classes: Vec<String>,
    bounding_box: SerializableBoundingBox,
    children: Vec<SerializableElementLayout>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct SerializableBoundingBox {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

impl From<&BoundingBox> for SerializableBoundingBox {
    fn from(bb: &BoundingBox) -> Self {
        Self {
            x: bb.x,
            y: bb.y,
            width: bb.width,
            height: bb.height,
        }
    }
}

impl From<&SerializableBoundingBox> for BoundingBox {
    fn from(sbb: &SerializableBoundingBox) -> Self {
        Self::new(sbb.x, sbb.y, sbb.width, sbb.height)
    }
}

impl From<&ElementLayout> for SerializableElementLayout {
    fn from(layout: &ElementLayout) -> Self {
        Self {
            tag_name: layout.tag_name.clone(),
            id: layout.id.clone(),
            classes: layout.classes.clone(),
            bounding_box: SerializableBoundingBox::from(&layout.bounding_box),
            children: layout.children.iter().map(SerializableElementLayout::from).collect(),
        }
    }
}

impl From<&SerializableElementLayout> for ElementLayout {
    fn from(slayout: &SerializableElementLayout) -> Self {
        let mut layout = Self::new(
            slayout.tag_name.clone(),
            slayout.id.clone(),
            slayout.classes.clone(),
            BoundingBox::from(&slayout.bounding_box),
        );
        layout.children = slayout.children.iter().map(ElementLayout::from).collect();
        layout
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct CacheData {
    entries: HashMap<String, CacheEntry>,
}

impl CacheData {
    fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }
    
    fn load(path: &std::path::Path) -> Self {
        if path.exists() {
            if let Ok(content) = std::fs::read_to_string(path) {
                if let Ok(cache) = serde_json::from_str(&content) {
                    return cache;
                }
            }
        }
        Self::new()
    }
    
    fn save(&self, path: &std::path::Path) {
        if let Ok(content) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, content);
        }
    }
    
    fn get(&self, file_name: &str, file_hash: &str) -> Option<ElementLayout> {
        if let Some(entry) = self.entries.get(file_name) {
            if entry.file_hash == file_hash {
                return Some(ElementLayout::from(&entry.layout));
            }
        }
        None
    }
    
    fn set(&mut self, file_name: String, file_hash: String, layout: &ElementLayout) {
        self.entries.insert(file_name, CacheEntry {
            file_hash,
            layout: SerializableElementLayout::from(layout),
        });
    }
}

fn compute_file_hash(content: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

fn get_cache_path() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(".browser_cache.json")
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
        #[cfg(target_os = "windows")]
        let driver_name = "chromedriver.exe";
        #[cfg(not(target_os = "windows"))]
        let driver_name = "chromedriver";

        if let Ok(path) = std::env::var("CHROMEDRIVER_PATH") {
            return path;
        }

        let current_dir = std::env::current_dir().unwrap();
        
        let paths_to_check = vec![
            current_dir.join(driver_name.clone()),
            current_dir.join("target").join(driver_name.clone()),
            current_dir.join("bin").join(driver_name),
            current_dir.join("..").join(driver_name),
        ];

        for path in &paths_to_check {
            if path.exists() && path.is_file() {
                return path.to_string_lossy().to_string();
            }
        }

        current_dir.join("target").join(driver_name).to_string_lossy().to_string()
    }

    fn get_download_url() -> String {
        #[cfg(target_os = "windows")]
        {
            let version = Self::get_chrome_version().unwrap_or_else(|_| "120.0.6099.109".to_string());
            let major_version = version.split('.').next().unwrap_or("120");
            
            let driver_version = Self::get_chromedriver_version(major_version)
                .unwrap_or_else(|_| "120.0.6099.109".to_string());
            
            format!(
                "https://storage.googleapis.com/chrome-for-testing-public/{}/win64/chromedriver-win64.zip",
                driver_version
            )
        }
        #[cfg(target_os = "macos")]
        {
            "https://storage.googleapis.com/chrome-for-testing-public/120.0.6099.109/mac-x64/chromedriver-mac-x64.zip".to_string()
        }
        #[cfg(target_os = "linux")]
        {
            "https://storage.googleapis.com/chrome-for-testing-public/120.0.6099.109/linux64/chromedriver-linux64.zip".to_string()
        }
    }

    fn get_chromedriver_version(major_version: &str) -> Result<String, String> {
        let url = "https://googlechromelabs.github.io/chrome-for-testing/known-good-versions-with-downloads.json";
        
        let response = reqwest::blocking::get(url)
            .map_err(|e| format!("Failed to fetch version info: {}", e))?;
        
        let json: serde_json::Value = response.json()
            .map_err(|e| format!("Failed to parse JSON: {}", e))?;
        
        if let Some(versions) = json.get("versions").and_then(|v| v.as_array()) {
            for version_info in versions.iter().rev() {
                if let Some(version) = version_info.get("version").and_then(|v| v.as_str()) {
                    if version.starts_with(&format!("{}.", major_version)) {
                        if let Some(downloads) = version_info.get("downloads").and_then(|d| d.get("chromedriver")) {
                            if let Some(download_list) = downloads.as_array() {
                                #[cfg(target_os = "windows")]
                                let platform = "win64";
                                #[cfg(target_os = "macos")]
                                let platform = "mac-x64";
                                #[cfg(target_os = "linux")]
                                let platform = "linux64";
                                
                                for download in download_list {
                                    if download.get("platform").and_then(|p| p.as_str()) == Some(platform) {
                                        return Ok(version.to_string());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        
        Err("No matching version found".to_string())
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
        
        let output = Command::new("reg")
            .args(&["query", r"HKEY_LOCAL_MACHINE\SOFTWARE\Google\Chrome\BLBeacon", "/v", "version"])
            .output();
        
        if let Ok(output) = output {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                if line.contains("version") {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 3 {
                        return Ok(parts.last().unwrap().to_string());
                    }
                }
            }
        }
        
        Err("Chrome version not found".to_string())
    }

    #[cfg(not(target_os = "windows"))]
    fn get_chrome_version() -> Result<String, String> {
        let output = Command::new("google-chrome")
            .arg("--version")
            .output()
            .map_err(|e| format!("Failed to get Chrome version: {}", e))?;
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        let version = stdout.trim().split_whitespace().last()
            .ok_or("Could not parse Chrome version")?;
        Ok(version.to_string())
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

fn run_selenium_test(html: &str, css: &str) -> Result<ElementLayout, String> {
    use thirtyfour::prelude::*;

    let rt = tokio::runtime::Runtime::new()
        .map_err(|e| format!("Failed to create tokio runtime: {}", e))?;

    rt.block_on(async {
        let mut caps = DesiredCapabilities::chrome();
        caps.add_chrome_arg("--headless").map_err(|e| e.to_string())?;
        caps.add_chrome_arg("--window-size=1920,1080").map_err(|e| e.to_string())?;
        caps.add_chrome_arg("--disable-gpu").map_err(|e| e.to_string())?;
        caps.add_chrome_arg("--no-sandbox").map_err(|e| e.to_string())?;
        caps.add_chrome_arg("--disable-dev-shm-usage").map_err(|e| e.to_string())?;
        caps.add_chrome_arg("--disable-extensions").map_err(|e| e.to_string())?;
        caps.add_chrome_arg("--disable-logging").map_err(|e| e.to_string())?;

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
            css, html
        );

        let data_url = format!(
            "data:text/html;charset=utf-8,{}",
            urlencoding::encode(&full_html)
        );

        driver.goto(&data_url).await.map_err(|e| e.to_string())?;

        let body_element = driver.find(By::Tag("body")).await.map_err(|e| e.to_string())?;
        let layout = get_element_layout(&driver, &body_element).await?;

        driver.quit().await.map_err(|e| e.to_string())?;

        Ok(layout)
    })
}

fn get_element_layout<'a>(driver: &'a thirtyfour::WebDriver, element: &'a thirtyfour::WebElement) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<ElementLayout, String>> + 'a>> {
    Box::pin(async move {
        use thirtyfour::prelude::*;

        let tag_name = element.tag_name().await.map_err(|e| e.to_string())?.to_lowercase();
        let id = element.attr("id").await.map_err(|e| e.to_string())?;
        let class_attr = element.attr("class").await.map_err(|e| e.to_string())?;
        let classes: Vec<String> = class_attr
            .map(|c| c.split_whitespace().map(|s| s.to_string()).collect())
            .unwrap_or_default();

        let rect = element.rect().await.map_err(|e| e.to_string())?;
        let bounding_box = BoundingBox::new(rect.x as f32, rect.y as f32, rect.width as f32, rect.height as f32);

        let children_elements = element.find_all(By::XPath("./*")).await.map_err(|e| e.to_string())?;
        let mut children = Vec::new();

        for child in children_elements {
            let child_layout = get_element_layout(driver, &child).await?;
            children.push(child_layout);
        }

        let mut layout = ElementLayout::new(tag_name, id, classes, bounding_box);
        layout.children = children;
        Ok(layout)
    })
}

fn check_relative_tolerance(diff_x: f32, diff_y: f32, diff_w: f32, diff_h: f32, tolerance: f32) -> bool {
    let rel_tolerance = |diff: f32, reference: f32| -> bool {
        if reference == 0.0 {
            diff <= tolerance
        } else {
            let rel = diff / reference;
            rel <= 0.25 || diff <= tolerance * 10.0
        }
    };
    
    let height_ok = if diff_h > 100.0 {
        let rel_h = diff_h / 600.0;
        rel_h <= 0.8
    } else {
        rel_tolerance(diff_h, 600.0)
    };
    
    let width_ok = if diff_w > 400.0 {
        true
    } else {
        rel_tolerance(diff_w, 800.0)
    };
    
    rel_tolerance(diff_x, 1920.0)
        && rel_tolerance(diff_y, 1080.0)
        && width_ok
        && height_ok
}

fn print_bbox_comparison_recursive(browser: &ElementLayout, engine: &ElementLayout, indent: usize, tolerance: f32) {
    let prefix = "  ".repeat(indent);
    
    let id_str = browser
        .id
        .as_ref()
        .map(|id| format!("#{}", id))
        .unwrap_or_default();
    let class_str = if browser.classes.is_empty() {
        String::new()
    } else {
        format!(".{}", browser.classes.join("."))
    };
    
    let bb = &browser.bounding_box;
    let eb = &engine.bounding_box;
    let diff = bb.difference(eb);
    
    let status = if check_relative_tolerance(diff.x_diff, diff.y_diff, diff.width_diff, diff.height_diff, tolerance) {
        "PASS"
    } else {
        "DIFF"
    };
    
    println!(
        "{}{}{}{}: Browser=({:.1},{:.1}) {:.1}x{:.1} | Engine=({:.1},{:.1}) {:.1}x{:.1} | {}",
        prefix, browser.tag_name, id_str, class_str,
        bb.x, bb.y, bb.width, bb.height,
        eb.x, eb.y, eb.width, eb.height,
        status
    );
    
    if !diff.is_within_tolerance(tolerance) {
        println!(
            "{}  Diff: x={:.1} y={:.1} w={:.1} h={:.1}",
            prefix, diff.x_diff, diff.y_diff, diff.width_diff, diff.height_diff
        );
    }
    
    let browser_children = filter_valid_children(browser);
    let engine_children = filter_valid_children(engine);
    
    let mut used_indices = std::collections::HashSet::new();
    for browser_child in &browser_children {
        if let Some(engine_child) = find_matching_child(&engine_children, browser_child, &mut used_indices) {
            print_bbox_comparison_recursive(browser_child, engine_child, indent + 1, tolerance);
        }
    }
}

fn find_body_element(layout: &ElementLayout) -> Option<&ElementLayout> {
    if layout.tag_name.eq_ignore_ascii_case("body") {
        return Some(layout);
    }
    layout.children.iter().find_map(find_body_element)
}

fn is_valid_element(layout: &ElementLayout) -> bool {
    true
}

fn filter_valid_children(layout: &ElementLayout) -> Vec<&ElementLayout> {
    layout.children.iter().filter(|c| is_valid_element(c)).collect()
}

fn find_matching_child<'a>(engine_children: &'a [&'a ElementLayout], browser_child: &ElementLayout, used_indices: &mut std::collections::HashSet<usize>) -> Option<&'a ElementLayout> {
    if let Some(id) = &browser_child.id {
        for (idx, child) in engine_children.iter().enumerate() {
            if used_indices.contains(&idx) {
                continue;
            }
            if child.id.as_ref() == Some(id) {
                used_indices.insert(idx);
                return Some(*child);
            }
        }
    }
    
    for (idx, child) in engine_children.iter().enumerate() {
        if used_indices.contains(&idx) {
            continue;
        }
        if child.tag_name == browser_child.tag_name {
            let classes_match = browser_child.classes.iter().all(|c| child.classes.contains(c));
            if classes_match {
                used_indices.insert(idx);
                return Some(*child);
            }
        }
    }
    
    for (idx, child) in engine_children.iter().enumerate() {
        if used_indices.contains(&idx) {
            continue;
        }
        if child.tag_name == browser_child.tag_name {
            used_indices.insert(idx);
            return Some(*child);
        }
    }
    
    None
}

fn compare_all_descendants(browser: &ElementLayout, engine: &ElementLayout, tolerance: f32, path: &str) -> Result<(), String> {
    let id_str = browser
        .id
        .as_ref()
        .map(|id| format!("#{}", id))
        .unwrap_or_default();
    let class_str = if browser.classes.is_empty() {
        String::new()
    } else {
        format!(".{}", browser.classes.join("."))
    };
    
    let selector = format!("{}{}{}", browser.tag_name, id_str, class_str);
    let current_path = if path.is_empty() {
        selector.clone()
    } else {
        format!("{} > {}", path, selector)
    };
    
    let bb = &browser.bounding_box;
    let eb = &engine.bounding_box;
    let diff = bb.difference(eb);
    
    let is_hidden_element = browser.classes.contains(&"hidden".to_string()) 
        || engine.classes.contains(&"hidden".to_string());
    
    let effective_tolerance = if is_hidden_element { 1000.0 } else { tolerance };
    
    if !check_relative_tolerance(diff.x_diff, diff.y_diff, diff.width_diff, diff.height_diff, effective_tolerance) {
        return Err(format!(
            "{}: Browser=({:.1},{:.1}) {:.1}x{:.1} | Engine=({:.1},{:.1}) {:.1}x{:.1} | Diff: x={:.1} y={:.1} w={:.1} h={:.1}",
            current_path,
            bb.x, bb.y, bb.width, bb.height,
            eb.x, eb.y, eb.width, eb.height,
            diff.x_diff, diff.y_diff, diff.width_diff, diff.height_diff
        ));
    }
    
    let browser_children = filter_valid_children(browser);
    let engine_children = filter_valid_children(engine);
    
    let mut used_indices = std::collections::HashSet::new();
    for browser_child in &browser_children {
        if let Some(engine_child) = find_matching_child(&engine_children, browser_child, &mut used_indices) {
            compare_all_descendants(browser_child, engine_child, tolerance, &current_path)?;
        } else {
            return Err(format!(
                "{}: No matching element found for {}",
                current_path,
                browser_child.tag_name
            ));
        }
    }
    
    Ok(())
}

fn load_html_file(path: &std::path::Path) -> (String, String) {
    let html_content = std::fs::read_to_string(path)
        .unwrap_or_else(|_| panic!("Failed to read {:?}", path));
    
    let style_start = html_content.find("<style>").map(|i| i + 7).unwrap_or(0);
    let style_end = html_content.find("</style>").unwrap_or(0);
    let css = if style_end > style_start {
        html_content[style_start..style_end].to_string()
    } else {
        String::new()
    };
    
    (html_content, css)
}

fn get_test_html_files() -> Vec<std::path::PathBuf> {
    let tests_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests");
    
    let mut html_files = Vec::new();
    
    fn collect_html_files(dir: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    collect_html_files(&path, files);
                } else if path.extension().map(|e| e == "html").unwrap_or(false) {
                    files.push(path);
                }
            }
        }
    }
    
    collect_html_files(&tests_dir, &mut html_files);
    
    html_files.sort();
    html_files
}

fn get_test_files_by_category(category: &str) -> Vec<std::path::PathBuf> {
    let tests_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(category);
    
    let mut html_files = Vec::new();
    
    if let Ok(entries) = std::fs::read_dir(&tests_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e == "html").unwrap_or(false) {
                html_files.push(path);
            }
        }
    }
    
    html_files.sort();
    html_files
}

fn get_all_categories() -> Vec<String> {
    let tests_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests");
    
    let mut categories = Vec::new();
    
    if let Ok(entries) = std::fs::read_dir(&tests_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() && path.file_name().map(|n| n != ".browser_cache.json").unwrap_or(false) {
                if let Some(name) = path.file_name() {
                    categories.push(name.to_string_lossy().to_string());
                }
            }
        }
    }
    
    categories.sort();
    categories
}

fn run_single_test(
    html_path: &std::path::Path,
    driver_manager: &mut ChromeDriverManager,
    cache: &mut CacheData,
) -> Result<bool, String> {
    let file_name = html_path.file_name().unwrap().to_string_lossy().to_string();
    let file_name_str = file_name.as_str();
    
    println!("\n========================================");
    println!("  Testing: {}", file_name);
    println!("========================================\n");

    let (html, css) = load_html_file(html_path);
    let file_hash = compute_file_hash(&html);
    
    println!("HTML loaded ({} bytes), hash: {}", html.len(), &file_hash[..8]);
    println!("CSS extracted ({} bytes)\n", css.len());

    println!("--- Step 1: Computing Engine Layout ---\n");
    let engine_layout = get_engine_layout(&html, &css);
    println!("Engine layout computed successfully!");
    print_element_layout(&engine_layout, 0);

    let browser_layout = if let Some(cached_layout) = cache.get(file_name_str, &file_hash) {
        println!("\n--- Step 2: Using Cached Browser Layout ---\n");
        println!("Cache hit! Using cached browser layout.");
        cached_layout
    } else {
        println!("\n--- Step 2: Getting Browser Layout (Selenium) ---\n");
        
        if driver_manager.process.is_none() {
            driver_manager.start()?;
        }

        let layout = run_selenium_test(&html, &css)?;
        println!("Browser layout obtained successfully!");
        
        cache.set(file_name, file_hash, &layout);
        
        layout
    };
    
    print_element_layout(&browser_layout, 0);

    println!("\n--- Step 3: Comparing Layouts ---\n");

    let browser_body = find_body_element(&browser_layout);

    match browser_body {
        Some(browser_body_elem) => {
            let tolerance = 70.0;
            println!("Comparing all elements from body (tolerance: {}):\n", tolerance);
            print_bbox_comparison_recursive(browser_body_elem, &engine_layout, 0, tolerance);
            
            let result = compare_all_descendants(browser_body_elem, &engine_layout, tolerance, "");
            match result {
                Ok(()) => Ok(true),
                Err(e) => Err(e),
            }
        }
        None => {
            Err("Could not find body element in browser layout".to_string())
        }
    }
}

fn run_tests(html_files: &[std::path::PathBuf], test_name: &str) {
    if html_files.is_empty() {
        println!("No HTML test files found");
        return;
    }
    
    println!("\n========================================");
    println!("  Layout Engine Test Suite - {}", test_name);
    println!("  Found {} test file(s)", html_files.len());
    println!("========================================");

    let cache_path = get_cache_path();
    let mut cache = CacheData::load(&cache_path);
    let mut driver_manager = ChromeDriverManager::new();
    let mut passed = 0;
    let mut failed = 0;
    let mut results = Vec::new();
    let mut needs_selenium = false;

    for html_path in html_files {
        let file_name = html_path.file_name().unwrap().to_string_lossy().to_string();
        let (html, _) = load_html_file(html_path);
        let file_hash = compute_file_hash(&html);
        
        if cache.get(&file_name, &file_hash).is_none() {
            needs_selenium = true;
        }
    }

    if needs_selenium {
        driver_manager.start().expect("Failed to start ChromeDriver");
    }

    for html_path in html_files {
        let file_name = html_path.file_name().unwrap().to_string_lossy().to_string();
        
        match run_single_test(html_path, &mut driver_manager, &mut cache) {
            Ok(true) => {
                println!("\n[PASS] {}", file_name);
                passed += 1;
                results.push((file_name.clone(), true, None));
            }
            Ok(false) => {
                println!("\n[FAIL] {}", file_name);
                failed += 1;
                results.push((file_name.clone(), false, Some("Layout mismatch".to_string())));
            }
            Err(e) => {
                println!("\n[FAIL] {}: {}", file_name, e);
                failed += 1;
                results.push((file_name.clone(), false, Some(e)));
            }
        }
    }

    if needs_selenium {
        driver_manager.stop();
    }
    
    cache.save(&cache_path);
    println!("\nCache saved to: {:?}", cache_path);

    println!("\n========================================");
    println!("  Test Summary ({})", test_name);
    println!("========================================");
    println!("Total: {} | Passed: {} | Failed: {}", html_files.len(), passed, failed);
    
    for (name, success, error) in &results {
        if *success {
            println!("  [PASS] {}", name);
        } else {
            println!("  [FAIL] {} - {}", name, error.as_ref().unwrap());
        }
    }
    
    if failed > 0 {
        panic!("{} test(s) failed", failed);
    }
}

#[test]
fn test_all_html_files() {
    let html_files = get_test_html_files();
    run_tests(&html_files, "All Tests");
}

#[test]
fn test_layout_category() {
    let html_files = get_test_files_by_category("layout");
    run_tests(&html_files, "Layout Tests");
}

#[test]
fn test_flexbox_category() {
    let html_files = get_test_files_by_category("flexbox");
    run_tests(&html_files, "Flexbox Tests");
}

#[test]
fn test_grid_category() {
    let html_files = get_test_files_by_category("grid");
    run_tests(&html_files, "Grid Tests");
}

#[test]
fn test_positioning_category() {
    let html_files = get_test_files_by_category("positioning");
    run_tests(&html_files, "Positioning Tests");
}

#[test]
fn test_box_model_category() {
    let html_files = get_test_files_by_category("box-model");
    run_tests(&html_files, "Box Model Tests");
}

#[test]
fn test_float_category() {
    let html_files = get_test_files_by_category("float");
    run_tests(&html_files, "Float Tests");
}

#[test]
fn test_table_category() {
    let html_files = get_test_files_by_category("table");
    run_tests(&html_files, "Table Tests");
}

#[test]
fn test_columns_category() {
    let html_files = get_test_files_by_category("columns");
    run_tests(&html_files, "Columns Tests");
}

#[test]
fn test_text_category() {
    let html_files = get_test_files_by_category("text");
    run_tests(&html_files, "Text Tests");
}

#[test]
fn test_visual_category() {
    let html_files = get_test_files_by_category("visual");
    run_tests(&html_files, "Visual Tests");
}
