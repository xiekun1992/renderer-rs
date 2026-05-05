use layout_engine::text_metrics::{measure_text, get_line_height};

fn main() {
    println!("=== Font Metrics Analysis ===\n");
    
    let font_sizes = [16.0, 32.0];
    
    for &font_size in &font_sizes {
        println!("--- Font Size: {}px ---", font_size);
        
        let line_height = get_line_height(font_size);
        println!("Line height: {:.2}px (ratio: {:.2})", line_height, line_height / font_size);
        
        let test_strings = [
            "Sticky Header",
            "Content Block 1",
            "Test paragraph with normal flow positioning.",
            "Home",
            "•",
            "Inline Sticky Element",
        ];
        
        for text in &test_strings {
            let metrics = measure_text(text, font_size);
            println!("'{}': width={:.1}, height={:.1}, ascent={:.1}, descent={:.1}", 
                     text, metrics.width, metrics.height, metrics.ascent, metrics.descent);
        }
        println!();
    }
    
    println!("=== Browser Comparison (Expected Values) ===");
    println!("For 16px font:");
    println!("  - Line height should be ~19.2px (1.2x) or ~20-21px (browser default)");
    println!("  - 'Sticky Header' height should be ~19px");
    println!();
    
    println!("For h1 (32px font, 2em):");
    println!("  - Browser typically renders at ~37-38px height");
    println!("  - Line height: ~38-40px (1.2x) or ~44px (1.375x browser default)");
}