use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use once_cell::sync::Lazy;
use std::collections::HashMap;

static DEFAULT_FONT: Lazy<FontArc> = Lazy::new(|| {
    #[cfg(target_os = "windows")]
    {
        let font_paths = [
            "C:\\Windows\\Fonts\\arial.ttf",
            "C:\\Windows\\Fonts\\segoeui.ttf",
            "C:\\Windows\\Fonts\\calibri.ttf",
            "C:\\Windows\\Fonts\\tahoma.ttf",
        ];
        
        for path in &font_paths {
            if let Ok(data) = std::fs::read(path) {
                if let Ok(font) = FontArc::try_from_vec(data) {
                    return font;
                }
            }
        }
    }
    
    #[cfg(target_os = "macos")]
    {
        let font_paths = [
            "/Library/Fonts/Arial.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
            "/System/Library/Fonts/SFNSDisplay.ttf",
        ];
        
        for path in &font_paths {
            if let Ok(data) = std::fs::read(path) {
                if let Ok(font) = FontArc::try_from_vec(data) {
                    return font;
                }
            }
        }
    }
    
    #[cfg(target_os = "linux")]
    {
        let font_paths = [
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ];
        
        for path in &font_paths {
            if let Ok(data) = std::fs::read(path) {
                if let Ok(font) = FontArc::try_from_vec(data) {
                    return font;
                }
            }
        }
    }
    
    panic!("No suitable font found. Please install a system font.");
});

#[derive(Debug, Clone)]
pub struct TextMetrics {
    pub width: f32,
    pub height: f32,
    pub ascent: f32,
    pub descent: f32,
    pub line_gap: f32,
}

#[derive(Debug, Clone)]
pub struct FontCache {
    fonts: HashMap<String, FontArc>,
    default_font: FontArc,
}

impl Default for FontCache {
    fn default() -> Self {
        Self::new()
    }
}

impl FontCache {
    pub fn new() -> Self {
        Self {
            fonts: HashMap::new(),
            default_font: DEFAULT_FONT.clone(),
        }
    }

    pub fn measure_text(&self, text: &str, font_size: f32) -> TextMetrics {
        let font = &self.default_font;
        let scaled_font = font.as_scaled(PxScale::from(font_size));

        let mut width = 0.0_f32;
        let ascent = scaled_font.ascent();
        let descent = scaled_font.descent();
        let line_gap = scaled_font.line_gap();

        for c in text.chars() {
            let glyph_id = scaled_font.font().glyph_id(c);
            width += scaled_font.h_advance(glyph_id);
        }

        let height = ascent - descent + line_gap;

        TextMetrics {
            width,
            height,
            ascent,
            descent,
            line_gap,
        }
    }

    pub fn measure_text_with_font(&self, text: &str, font_size: f32, font_family: &str) -> TextMetrics {
        let font = self.fonts.get(font_family).unwrap_or(&self.default_font);
        let scaled_font = font.as_scaled(PxScale::from(font_size));

        let mut width = 0.0_f32;
        let ascent = scaled_font.ascent();
        let descent = scaled_font.descent();
        let line_gap = scaled_font.line_gap();

        for c in text.chars() {
            let glyph_id = scaled_font.font().glyph_id(c);
            width += scaled_font.h_advance(glyph_id);
        }

        let height = ascent - descent + line_gap;

        TextMetrics {
            width,
            height,
            ascent,
            descent,
            line_gap,
        }
    }

    pub fn get_line_height(&self, font_size: f32) -> f32 {
        font_size * 1.2
    }
}

pub fn measure_text(text: &str, font_size: f32) -> TextMetrics {
    static CACHE: Lazy<FontCache> = Lazy::new(FontCache::new);
    CACHE.measure_text(text, font_size)
}

pub fn get_line_height(font_size: f32) -> f32 {
    static CACHE: Lazy<FontCache> = Lazy::new(FontCache::new);
    CACHE.get_line_height(font_size)
}

pub fn get_font_content_height(font_size: f32) -> f32 {
    static CACHE: Lazy<FontCache> = Lazy::new(FontCache::new);
    let font = &CACHE.default_font;
    let scaled_font = font.as_scaled(PxScale::from(font_size));
    scaled_font.ascent() - scaled_font.descent()
}

pub fn measure_text_wrapped(text: &str, font_size: f32, max_width: f32, line_height: f32) -> (f32, f32) {
    measure_text_wrapped_with_tab_size(text, font_size, max_width, line_height, 8.0)
}

pub fn measure_text_wrapped_with_tab_size(text: &str, font_size: f32, max_width: f32, line_height: f32, tab_size: f32) -> (f32, f32) {
    if max_width <= 0.0 || text.trim().is_empty() {
        return (0.0, line_height);
    }
    
    let font = &DEFAULT_FONT;
    let scaled_font = font.as_scaled(PxScale::from(font_size));
    
    let space_glyph_id = scaled_font.font().glyph_id(' ');
    let space_width = scaled_font.h_advance(space_glyph_id);
    let tab_width = space_width * tab_size;
    
    let mut lines = 1;
    let mut current_line_width = 0.0_f32;
    let mut words: Vec<&str> = Vec::new();
    let mut current_word_start = 0usize;
    let mut in_word = false;
    
    for (i, c) in text.char_indices() {
        if c == ' ' || c == '\t' || c == '\n' {
            if in_word {
                words.push(&text[current_word_start..i]);
                in_word = false;
            }
            if c == '\n' {
                words.push("\n");
            }
        } else {
            if !in_word {
                current_word_start = i;
                in_word = true;
            }
        }
    }
    
    if in_word {
        words.push(&text[current_word_start..]);
    }
    
    for word in words {
        if word == "\n" {
            lines += 1;
            current_line_width = 0.0;
            continue;
        }
        
        let mut word_width = 0.0_f32;
        for c in word.chars() {
            if c == '\t' {
                word_width += tab_width;
            } else {
                let glyph_id = scaled_font.font().glyph_id(c);
                word_width += scaled_font.h_advance(glyph_id);
            }
        }
        
        if current_line_width > 0.0 {
            if current_line_width + space_width + word_width <= max_width {
                current_line_width += space_width + word_width;
            } else {
                lines += 1;
                current_line_width = word_width;
            }
        } else {
            if word_width <= max_width {
                current_line_width = word_width;
            } else {
                for c in word.chars() {
                    if c == '\t' {
                        let char_width = tab_width;
                        
                        if current_line_width + char_width > max_width {
                            lines += 1;
                            current_line_width = char_width;
                        } else {
                            current_line_width += char_width;
                        }
                    } else {
                        let glyph_id = scaled_font.font().glyph_id(c);
                        let char_width = scaled_font.h_advance(glyph_id);
                        
                        if current_line_width + char_width > max_width {
                            lines += 1;
                            current_line_width = char_width;
                        } else {
                            current_line_width += char_width;
                        }
                    }
                }
            }
        }
    }
    
    let total_height = if lines == 1 {
        get_font_content_height(font_size)
    } else {
        let first_line_height = get_font_content_height(font_size);
        let last_line_height = get_font_content_height(font_size);
        let middle_lines = if lines > 2 { lines - 2 } else { 0 };
        first_line_height + (middle_lines as f32 * line_height) + last_line_height
    };
    (max_width, total_height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_measure_text() {
        let metrics = measure_text("Hello, World!", 16.0);
        assert!(metrics.width > 0.0);
        assert!(metrics.height > 0.0);
    }

    #[test]
    fn test_line_height() {
        let line_height = get_line_height(16.0);
        println!("line_height for font_size 16.0: {}", line_height);
        assert!(line_height > 0.0);
    }

    #[test]
    fn test_text_wrapped() {
        let text = "This is a longer text that will wrap to multiple lines to demonstrate line-height effect on multi-line content.";
        let (width, height) = measure_text_wrapped(text, 16.0, 200.0, 40.0);
        println!("text_wrapped: width={}, height={}, lines={}", width, height, height / 40.0);
        
        let metrics = measure_text("This", 16.0);
        println!("'This' width: {}", metrics.width);
        
        let metrics2 = measure_text("This is", 16.0);
        println!("'This is' width: {}", metrics2.width);
        
        let space_metrics = measure_text(" ", 16.0);
        println!("' ' (space) width: {}", space_metrics.width);
        
        let all_text = measure_text(text, 16.0);
        println!("Full text width: {}", all_text.width);
        
        println!("\n--- Line-by-line analysis ---");
        let words: Vec<&str> = text.split_whitespace().collect();
        let mut current_line_width = 0.0_f32;
        let mut line_num = 1;
        let mut current_line = String::new();
        
        let font = &DEFAULT_FONT;
        let scaled_font = font.as_scaled(PxScale::from(16.0));
        let space_width = scaled_font.h_advance(scaled_font.font().glyph_id(' '));
        
        for word in words {
            let mut word_width = 0.0_f32;
            for c in word.chars() {
                let glyph_id = scaled_font.font().glyph_id(c);
                word_width += scaled_font.h_advance(glyph_id);
            }
            
            if current_line_width > 0.0 {
                if current_line_width + space_width + word_width <= 200.0 {
                    current_line_width += space_width + word_width;
                    current_line.push_str(" ");
                    current_line.push_str(word);
                } else {
                    println!("Line {}: '{}' (width={:.1})", line_num, current_line, current_line_width);
                    line_num += 1;
                    current_line = word.to_string();
                    current_line_width = word_width;
                }
            } else {
                current_line = word.to_string();
                current_line_width = word_width;
            }
        }
        if !current_line.is_empty() {
            println!("Line {}: '{}' (width={:.1})", line_num, current_line, current_line_width);
        }
    }
}
