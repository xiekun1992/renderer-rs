#[cfg(test)]
mod performance_benchmarks {
    use crate::layout::LayoutEngine;
    use crate::css_parser::CssStylesheet;
    use crate::html_parser::HtmlParser;

    #[test]
    fn benchmark_simple_layout() {
        let html = r#"<html><body>
            <div style="width:100px;height:50px;"></div>
            <div style="width:200px;height:100px;"></div>
            <p>Some text content</p>
        </body></html>"#;
        
        let css = "div { display: block; } p { margin: 10px; }";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        
        let start = std::time::Instant::now();
        for _ in 0..100 {
            let _layout = engine.layout(&document, &stylesheet);
        }
        let duration = start.elapsed();
        
        println!("Simple layout (100 iterations): {:?}", duration);
        println!("Average per layout: {:?}", duration / 100);
        
        assert!(duration.as_millis() < 5000); // Should complete in under 5 seconds
    }

    #[test]
    fn benchmark_complex_layout() {
        let html = r#"<html><body>
            <div style="display:flex;flex-direction:column;">
                <div style="display:flex;">
                    <div style="width:30%;"></div>
                    <div style="width:70%;"></div>
                </div>
                <div style="display:grid;grid-template-columns:1fr 1fr 1fr;">
                    <div></div><div></div><div></div>
                    <div></div><div></div><div></div>
                    <div></div><div></div><div></div>
                </div>
                <table style="display:table;width:100%;">
                    <tr style="display:table-row;">
                        <td style="display:table-cell;">Cell 1</td>
                        <td style="display:table-cell;">Cell 2</td>
                        <td style="display:table-cell;">Cell 3</td>
                    </tr>
                </table>
            </div>
        </body></html>"#;
        
        let css = "";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        
        let start = std::time::Instant::now();
        for _ in 0..50 {
            let _layout = engine.layout(&document, &stylesheet);
        }
        let duration = start.elapsed();
        
        println!("Complex layout (50 iterations): {:?}", duration);
        println!("Average per layout: {:?}", duration / 50);
        
        assert!(duration.as_millis() < 10000); // Should complete in under 10 seconds
    }

    #[test]
    fn benchmark_text_heavy_layout() {
        let mut html = String::from("<html><body>");
        for i in 0..20 {
            html.push_str(&format!("<p>Paragraph {} with some text content to measure text rendering performance.</p>", i));
        }
        html.push_str("</body></html>");
        
        let css = "p { margin: 5px 0; line-height: 1.5; font-size: 16px; }";
        
        let document = HtmlParser::parse(&html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        
        let start = std::time::Instant::now();
        for _ in 0..10 {
            let _layout = engine.layout(&document, &stylesheet);
        }
        let duration = start.elapsed();
        
        println!("Text-heavy layout (10 iterations): {:?}", duration);
        println!("Average per layout: {:?}", duration / 10);
        
        assert!(duration.as_millis() < 15000); // Should complete in under 15 seconds
    }

    #[test]
    fn benchmark_nested_elements() {
        let mut html = String::from("<html><body><div>");
        for _ in 0..5 {
            html.push_str("<div><div><span>Text</span></div></div>");
        }
        html.push_str("</div></body></html>");
        
        let css = "";
        
        let document = HtmlParser::parse(&html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        
        let start = std::time::Instant::now();
        for _ in 0..100 {
            let _layout = engine.layout(&document, &stylesheet);
        }
        let duration = start.elapsed();
        
        println!("Nested elements (100 iterations): {:?}", duration);
        println!("Average per layout: {:?}", duration / 100);
        
        assert!(duration.as_millis() < 5000); // Should complete in under 5 seconds
    }

    #[test]
    fn benchmark_positioning_variants() {
        let html = r#"<html><body>
            <div style="position:relative;top:10px;left:20px;"></div>
            <div style="position:absolute;top:5px;right:10px;"></div>
            <div style="position:fixed;bottom:0;left:0;"></div>
            <div style="position:sticky;top:0;"></div>
        </body></html>"#;
        
        let css = "";
        
        let document = HtmlParser::parse(html);
        let stylesheet = CssStylesheet::from_css(css);
        let engine = LayoutEngine::new(800.0, 600.0);
        
        let start = std::time::Instant::now();
        for _ in 0..100 {
            let _layout = engine.layout(&document, &stylesheet);
        }
        let duration = start.elapsed();
        
        println!("Positioning variants (100 iterations): {:?}", duration);
        println!("Average per layout: {:?}", duration / 100);
        
        assert!(duration.as_millis() < 5000); // Should complete in under 5 seconds
    }
}