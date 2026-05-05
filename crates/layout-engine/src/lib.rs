pub mod bbox;
pub mod color;
pub mod css_parser;
pub mod dom;
pub mod html_parser;
pub mod layout;
pub mod renderer;
pub mod text_metrics;

#[cfg(test)]
mod benchmarks;

pub use bbox::{BoundingBox, ElementLayout, LayoutComparison};
pub use color::Color;
pub use css_parser::CssStylesheet;
pub use dom::{Document, Node, NodeType};
pub use html_parser::HtmlParser;
pub use layout::LayoutEngine;
pub use text_metrics::{measure_text, measure_text_wrapped, get_line_height, TextMetrics, FontCache};

#[cfg(test)]
mod tests {
    use crate::layout::LayoutEngine;
    use crate::css_parser::CssStylesheet;
    use crate::html_parser::HtmlParser;

    #[test]
    fn test_layout_engine_creation() {
        let engine = LayoutEngine::new(800.0, 600.0);
        let _ = engine; // Just test creation
    }

    #[test]
    fn test_simple_block_layout() {
        let html = r#"<html><body><div style="width:100px;height:50px;"></div></body></html>"#;
        let css = "div { display: block; }";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        let layout = engine.layout(&document, &stylesheet);
        
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn test_flexbox_layout() {
        let html = r#"<html><body><div style="display:flex;"><div style="width:50px;"></div><div style="width:50px;"></div></div></body></html>"#;
        let css = "";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        let layout = engine.layout(&document, &stylesheet);
        
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn test_grid_layout() {
        let html = r#"<html><body><div style="display:grid;grid-template-columns:100px 100px;"><div></div><div></div></div></body></html>"#;
        let css = "";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        let layout = engine.layout(&document, &stylesheet);
        
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn test_position_relative() {
        let html = r#"<html><body><div style="position:relative;top:10px;left:20px;width:100px;height:50px;"></div></body></html>"#;
        let css = "";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        let layout = engine.layout(&document, &stylesheet);
        
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn test_position_absolute() {
        let html = r#"<html><body><div style="position:absolute;top:5px;left:10px;width:80px;height:40px;"></div></body></html>"#;
        let css = "";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        let layout = engine.layout(&document, &stylesheet);
        
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn test_box_sizing_border_box() {
        let html = r#"<html><body><div style="box-sizing:border-box;width:100px;padding:10px;border:2px solid black;"></div></body></html>"#;
        let css = "";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        let layout = engine.layout(&document, &stylesheet);
        
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn test_margin_calculation() {
        let html = r#"<html><body><div style="margin:10px 20px;width:100px;height:50px;"></div></body></html>"#;
        let css = "";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        let layout = engine.layout(&document, &stylesheet);
        
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn test_float_layout() {
        let html = r#"<html><body><div style="float:left;width:100px;height:50px;"></div><p>Text content</p></body></html>"#;
        let css = "";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        let layout = engine.layout(&document, &stylesheet);
        
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn test_table_layout() {
        let html = r#"<html><body><table style="display:table;"><tr style="display:table-row;"><td style="display:table-cell;">Cell</td></tr></table></body></html>"#;
        let css = "";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        let layout = engine.layout(&document, &stylesheet);
        
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn test_multi_column_layout() {
        let html = r#"<html><body><div style="column-count:2;column-gap:20px;"><p>Column content here</p></div></body></html>"#;
        let css = "";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        let layout = engine.layout(&document, &stylesheet);
        
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn test_inline_style_parsing() {
        let html = r#"<html><body><div style="width:200px;height:100px;background-color:red;display:block;"></div></body></html>"#;
        let css = "";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        let layout = engine.layout(&document, &stylesheet);
        
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn test_z_index_stacking() {
        let html = r#"<html><body>
            <div style="position:relative;z-index:1;width:100px;height:50px;background:red;"></div>
            <div style="position:relative;z-index:2;width:100px;height:50px;background:blue;"></div>
        </body></html>"#;
        let css = "";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        let layout = engine.layout(&document, &stylesheet);
        
        assert!(!layout.children.is_empty());
    }
}

#[cfg(test)]
mod color_tests {
    use crate::color::Color;

    #[test]
    fn test_color_creation() {
        let color = Color::new(255.0, 0.0, 0.0, 1.0);
        assert_eq!(color.r, 255.0);
        assert_eq!(color.g, 0.0);
        assert_eq!(color.b, 0.0);
        assert_eq!(color.a, 1.0);
    }

    #[test]
    fn test_from_rgba() {
        let color = Color::from_rgba([255.0, 128.0, 0.0, 1.0]);
        assert_eq!(color.r, 255.0);
        assert_eq!(color.g, 128.0);
        assert_eq!(color.b, 0.0);
        assert_eq!(color.a, 1.0);
    }

    #[test]
    fn test_parse_hex_color() {
        let color = Color::parse("#FF0000").unwrap();
        assert!((color.r - 1.0).abs() < 0.01); // Normalized to 0-1
        assert!((color.g).abs() < 0.01);
        assert!((color.b).abs() < 0.01);
    }

    #[test]
    fn test_parse_named_color() {
        let red = Color::parse("red").unwrap();
        assert!((red.r - 1.0).abs() < 0.01);

        let transparent = Color::parse("transparent").unwrap();
        assert_eq!(transparent.a, 0.0);
    }

    #[test]
    fn test_invalid_color_returns_none() {
        assert!(Color::parse("invalid").is_none());
    }

    #[test]
    fn test_to_array() {
        let color = Color::new(255.0, 128.0, 0.0, 1.0);
        let arr = color.to_array();
        assert_eq!(arr[0], 255.0);
        assert_eq!(arr[1], 128.0);
        assert_eq!(arr[2], 0.0);
        assert_eq!(arr[3], 1.0);
    }

    #[test]
    fn test_is_transparent() {
        let opaque = Color::new(255.0, 0.0, 0.0, 1.0);
        assert!(!opaque.is_transparent());

        let transparent = Color::new(0.0, 0.0, 0.0, 0.0);
        assert!(transparent.is_transparent());
    }
}

#[cfg(test)]
mod text_metrics_tests {
    use crate::text_metrics::{measure_text, get_line_height, get_font_content_height};

    #[test]
    fn test_measure_short_text() {
        let metrics = measure_text("Hello", 16.0);
        assert!(metrics.width > 0.0);
        assert!(metrics.height > 0.0);
    }

    #[test]
    fn test_measure_longer_text() {
        let short = measure_text("Hi", 16.0);
        let long = measure_text("Hello World", 16.0);
        assert!(long.width > short.width);
    }

    #[test]
    fn test_measure_empty_text() {
        let metrics = measure_text("", 16.0);
        assert_eq!(metrics.width, 0.0);
    }

    #[test]
    fn test_get_line_height() {
        let line_height = get_line_height(16.0);
        assert!(line_height > 16.0); // Should be 1.2x font size
        assert!((line_height - 19.2).abs() < 0.1); // 16 * 1.2 = 19.2
    }

    #[test]
    fn test_get_font_content_height() {
        let height = get_font_content_height(16.0);
        assert!(height > 0.0);
        assert!(height < 20.0); // Should be reasonable for 16px font
    }

    #[test]
    fn test_different_font_sizes() {
        let small = get_line_height(12.0);
        let medium = get_line_height(16.0);
        let large = get_line_height(24.0);
        
        assert!(large > medium);
        assert!(medium > small);
    }
}

#[cfg(test)]
mod css_parser_tests {
    use crate::css_parser::CssStylesheet;

    #[test]
    fn test_basic_css_parsing() {
        let css = "div { color: red; }";
        let stylesheet = CssStylesheet::from_css(css);
        assert!(!stylesheet.rules.is_empty());
    }

    #[test]
    fn test_multiple_rules() {
        let css = "div { color: red; } p { color: blue; }";
        let stylesheet = CssStylesheet::from_css(css);
        assert_eq!(stylesheet.rules.len(), 2);
    }

    #[test]
    fn test_class_selector() {
        let css = ".container { width: 100%; }";
        let stylesheet = CssStylesheet::from_css(css);
        assert!(!stylesheet.rules.is_empty());
    }

    #[test]
    fn test_id_selector() {
        let css = "#header { height: 60px; }";
        let stylesheet = CssStylesheet::from_css(css);
        assert!(!stylesheet.rules.is_empty());
    }

    #[test]
    fn test_complex_selector() {
        let css = "div.container > p.text { margin: 10px; }";
        let stylesheet = CssStylesheet::from_css(css);
        assert!(!stylesheet.rules.is_empty());
    }

    #[test]
    fn test_empty_css() {
        let css = "";
        let stylesheet = CssStylesheet::from_css(css);
        assert!(stylesheet.rules.is_empty());
    }
}

#[cfg(test)]
mod html_parser_tests {
    use crate::html_parser::HtmlParser;

    #[test]
    fn test_parse_simple_html() {
        let html = "<html><body><div></div></body></html>";
        let document = HtmlParser::parse(html);
        assert!(!document.children.is_empty());
    }

    #[test]
    fn test_parse_with_attributes() {
        let html = r#"<div id="test" class="container" style="color:red"></div>"#;
        let document = HtmlParser::parse(html);
        assert!(!document.children.is_empty());
    }

    #[test]
    fn test_parse_nested_elements() {
        let html = "<div><span><a href='#'>link</a></span></div>";
        let document = HtmlParser::parse(html);
        assert!(!document.children.is_empty());
    }

    #[test]
    fn test_parse_with_text_nodes() {
        let html = "<p>Hello World</p>";
        let document = HtmlParser::parse(html);
        assert!(!document.children.is_empty());
    }

    #[test]
    fn test_parse_inline_styles() {
        let html = r#"<div style="width:100px;height:50px;"></div>"#;
        let document = HtmlParser::parse(html);
        assert!(!document.children.is_empty());
    }
}