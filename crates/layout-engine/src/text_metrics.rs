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
        let font = &self.default_font;
        let scaled_font = font.as_scaled(PxScale::from(font_size));
        scaled_font.ascent() - scaled_font.descent() + scaled_font.line_gap()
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

pub fn measure_text_wrapped(text: &str, font_size: f32, max_width: f32, line_height: f32) -> (f32, f32) {
    if max_width <= 0.0 || text.trim().is_empty() {
        return (0.0, line_height);
    }
    
    let font = &DEFAULT_FONT;
    let scaled_font = font.as_scaled(PxScale::from(font_size));
    
    let mut lines = 0;
    let mut current_line_width = 0.0_f32;
    let mut current_word_width = 0.0_f32;
    let mut in_word = false;
    
    for c in text.chars() {
        if c == '\n' {
            if in_word {
                if current_line_width + current_word_width > max_width && current_line_width > 0.0 {
                    lines += 1;
                    current_line_width = current_word_width;
                } else {
                    current_line_width += current_word_width;
                }
                current_word_width = 0.0;
                in_word = false;
            }
            if current_line_width > 0.0 {
                lines += 1;
            }
            current_line_width = 0.0;
        } else if c == ' ' || c == '\t' {
            if in_word {
                if current_line_width + current_word_width > max_width && current_line_width > 0.0 {
                    lines += 1;
                    current_line_width = current_word_width;
                } else {
                    current_line_width += current_word_width;
                }
                current_word_width = 0.0;
                in_word = false;
            }
            
            let glyph_id = scaled_font.font().glyph_id(c);
            let char_width = scaled_font.h_advance(glyph_id);
            if current_line_width + char_width > max_width && current_line_width > 0.0 {
                lines += 1;
                current_line_width = 0.0;
            } else {
                current_line_width += char_width;
            }
        } else {
            let glyph_id = scaled_font.font().glyph_id(c);
            let char_width = scaled_font.h_advance(glyph_id);
            
            if !in_word {
                in_word = true;
            }
            
            if current_line_width + current_word_width + char_width > max_width {
                if current_line_width > 0.0 {
                    lines += 1;
                    current_line_width = 0.0;
                } else if current_word_width > 0.0 {
                    lines += 1;
                    current_word_width = 0.0;
                }
            }
            
            current_word_width += char_width;
        }
    }
    
    if in_word && current_word_width > 0.0 {
        if current_line_width + current_word_width > max_width && current_line_width > 0.0 {
            lines += 1;
        }
        current_line_width += current_word_width;
    }
    
    if current_line_width > 0.0 {
        lines += 1;
    }
    
    if lines == 0 {
        lines = 1;
    }
    
    let total_height = lines as f32 * line_height;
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
        assert!(line_height > 0.0);
    }
}
