use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Color { r, g, b, a }
    }

    pub fn from_rgba(rgba: [f32; 4]) -> Self {
        Color {
            r: rgba[0],
            g: rgba[1],
            b: rgba[2],
            a: rgba[3],
        }
    }

    pub fn to_array(&self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    pub fn is_transparent(&self) -> bool {
        self.a == 0.0
    }

    pub fn parse(value: &str) -> Option<Color> {
        let value = value.trim();

        if value.is_empty() || value == "none" || value == "transparent" {
            return Some(Color::new(0.0, 0.0, 0.0, 0.0));
        }

        if let Some(color) = Self::parse_hex(value) {
            return Some(color);
        }

        if let Some(color) = Self::parse_rgb(value) {
            return Some(color);
        }

        if let Some(color) = Self::parse_hsl(value) {
            return Some(color);
        }

        Self::parse_color_name(value)
    }

    fn parse_hex(value: &str) -> Option<Color> {
        if !value.starts_with('#') {
            return None;
        }

        let hex = value.trim_start_matches('#');
        
        match hex.len() {
            3 => {
                let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
                let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
                let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
                Some(Color::new(
                    r as f32 / 255.0,
                    g as f32 / 255.0,
                    b as f32 / 255.0,
                    1.0,
                ))
            }
            4 => {
                let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
                let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
                let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
                let a = u8::from_str_radix(&hex[3..4].repeat(2), 16).ok()?;
                Some(Color::new(
                    r as f32 / 255.0,
                    g as f32 / 255.0,
                    b as f32 / 255.0,
                    a as f32 / 255.0,
                ))
            }
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                Some(Color::new(
                    r as f32 / 255.0,
                    g as f32 / 255.0,
                    b as f32 / 255.0,
                    1.0,
                ))
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                Some(Color::new(
                    r as f32 / 255.0,
                    g as f32 / 255.0,
                    b as f32 / 255.0,
                    a as f32 / 255.0,
                ))
            }
            _ => None,
        }
    }

    fn parse_rgb(value: &str) -> Option<Color> {
        let value_lower = value.to_lowercase();
        
        if value_lower.starts_with("rgb") {
            let is_rgba = value_lower.starts_with("rgba");
            let start = if is_rgba { "rgba(" } else { "rgb(" };
            let inner = value[start.len()..value.len() - 1].trim();
            
            let parts: Vec<&str> = inner.split(',').collect();
            
            if is_rgba && parts.len() == 4 {
                let r = Self::parse_color_component(parts[0].trim())?;
                let g = Self::parse_color_component(parts[1].trim())?;
                let b = Self::parse_color_component(parts[2].trim())?;
                let a = Self::parse_alpha(parts[3].trim())?;
                return Some(Color::new(r, g, b, a));
            } else if parts.len() == 3 {
                let r = Self::parse_color_component(parts[0].trim())?;
                let g = Self::parse_color_component(parts[1].trim())?;
                let b = Self::parse_color_component(parts[2].trim())?;
                return Some(Color::new(r, g, b, 1.0));
            }
        }

        None
    }

    fn parse_color_component(value: &str) -> Option<f32> {
        if value.ends_with('%') {
            let pct: f32 = value.trim_end_matches('%').trim().parse().ok()?;
            Some(pct / 100.0)
        } else {
            let val: f32 = value.parse().ok()?;
            Some(val / 255.0)
        }
    }

    fn parse_alpha(value: &str) -> Option<f32> {
        if value.ends_with('%') {
            let pct: f32 = value.trim_end_matches('%').trim().parse().ok()?;
            Some(pct / 100.0)
        } else {
            value.trim().parse().ok()
        }
    }

    fn parse_hsl(value: &str) -> Option<Color> {
        let value_lower = value.to_lowercase();
        
        if !value_lower.starts_with("hsl") {
            return None;
        }

        let is_hsla = value_lower.starts_with("hsla");
        let start = if is_hsla { "hsla(" } else { "hsl(" };
        let inner = value[start.len()..value.len() - 1].trim();
        
        let parts: Vec<&str> = inner.split(',').collect();
        
        if parts.len() < 3 {
            return None;
        }

        let h: f32 = Self::parse_hsl_value(parts[0].trim())?;
        let s: f32 = Self::parse_hsl_percentage(parts[1].trim())?;
        let l: f32 = Self::parse_hsl_percentage(parts[2].trim())?;
        let a: f32 = if is_hsla && parts.len() == 4 {
            let alpha_val = parts[3].trim();
            if alpha_val.ends_with('%') {
                Self::parse_hsl_percentage(alpha_val)?
            } else {
                alpha_val.parse().ok()?
            }
        } else {
            1.0
        };

        Some(Self::hsl_to_rgb(h, s, l, a))
    }

    fn hsl_to_rgb(h: f32, s: f32, l: f32, a: f32) -> Color {
        if s == 0.0 {
            return Color::new(l, l, l, a);
        }

        let h = h % 360.0;
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = l - c / 2.0;

        let (r, g, b) = if h < 60.0 {
            (c, x, 0.0)
        } else if h < 120.0 {
            (x, c, 0.0)
        } else if h < 180.0 {
            (0.0, c, x)
        } else if h < 240.0 {
            (0.0, x, c)
        } else if h < 300.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };

        Color::new(r + m, g + m, b + m, a)
    }

    fn parse_color_name(value: &str) -> Option<Color> {
        let value_lower = value.to_lowercase();
        let value_lower = value_lower.trim();
        
        NAMED_COLORS.get(value_lower).copied()
    }

    fn parse_hsl_value(value: &str) -> Option<f32> {
        value.parse().ok()
    }

    fn parse_hsl_percentage(value: &str) -> Option<f32> {
        let value = value.trim_end_matches('%').trim();
        let val: f32 = value.parse().ok()?;
        Some(val / 100.0)
    }
}

lazy_static::lazy_static! {
    static ref NAMED_COLORS: HashMap<&'static str, Color> = {
        let mut m = HashMap::new();
        
        m.insert("black", Color::new(0.0, 0.0, 0.0, 1.0));
        m.insert("white", Color::new(1.0, 1.0, 1.0, 1.0));
        m.insert("red", Color::new(1.0, 0.0, 0.0, 1.0));
        m.insert("green", Color::new(0.0, 128.0/255.0, 0.0, 1.0));
        m.insert("blue", Color::new(0.0, 0.0, 1.0, 1.0));
        m.insert("yellow", Color::new(1.0, 1.0, 0.0, 1.0));
        m.insert("cyan", Color::new(0.0, 1.0, 1.0, 1.0));
        m.insert("magenta", Color::new(1.0, 0.0, 1.0, 1.0));
        m.insert("gray", Color::new(128.0/255.0, 128.0/255.0, 128.0/255.0, 1.0));
        m.insert("grey", Color::new(128.0/255.0, 128.0/255.0, 128.0/255.0, 1.0));
        m.insert("silver", Color::new(192.0/255.0, 192.0/255.0, 192.0/255.0, 1.0));
        m.insert("maroon", Color::new(128.0/255.0, 0.0, 0.0, 1.0));
        m.insert("olive", Color::new(128.0/255.0, 128.0/255.0, 0.0, 1.0));
        m.insert("lime", Color::new(0.0, 1.0, 0.0, 1.0));
        m.insert("aqua", Color::new(0.0, 1.0, 1.0, 1.0));
        m.insert("teal", Color::new(0.0, 128.0/255.0, 128.0/255.0, 1.0));
        m.insert("navy", Color::new(0.0, 0.0, 128.0/255.0, 1.0));
        m.insert("fuchsia", Color::new(1.0, 0.0, 1.0, 1.0));
        m.insert("purple", Color::new(128.0/255.0, 0.0, 128.0/255.0, 1.0));
        m.insert("orange", Color::new(255.0/255.0, 165.0/255.0, 0.0, 1.0));
        m.insert("pink", Color::new(255.0/255.0, 192.0/255.0, 203.0/255.0, 1.0));
        m.insert("tomato", Color::new(255.0/255.0, 99.0/255.0, 71.0/255.0, 1.0));
        m.insert("coral", Color::new(255.0/255.0, 127.0/255.0, 80.0/255.0, 1.0));
        m.insert("gold", Color::new(255.0/255.0, 215.0/255.0, 0.0, 1.0));
        m.insert("khaki", Color::new(240.0/255.0, 230.0/255.0, 140.0/255.0, 1.0));
        m.insert("violet", Color::new(238.0/255.0, 130.0/255.0, 238.0/255.0, 1.0));
        m.insert("indigo", Color::new(75.0/255.0, 0.0/255.0, 130.0/255.0, 1.0));
        m.insert("brown", Color::new(165.0/255.0, 42.0/255.0, 42.0/255.0, 1.0));
        m.insert("beige", Color::new(245.0/255.0, 245.0/255.0, 220.0/255.0, 1.0));
        m.insert("tan", Color::new(210.0/255.0, 180.0/255.0, 140.0/255.0, 1.0));
        m.insert("wheat", Color::new(245.0/255.0, 222.0/255.0, 179.0/255.0, 1.0));
        m.insert("sienna", Color::new(160.0/255.0, 82.0/255.0, 45.0/255.0, 1.0));
        m.insert("chocolate", Color::new(210.0/255.0, 105.0/255.0, 30.0/255.0, 1.0));
        m.insert("salmon", Color::new(250.0/255.0, 128.0/255.0, 114.0/255.0, 1.0));
        m.insert("orangered", Color::new(255.0/255.0, 69.0/255.0, 0.0, 1.0));
        m.insert("crimson", Color::new(220.0/255.0, 20.0/255.0, 60.0/255.0, 1.0));
        m.insert("darkred", Color::new(139.0/255.0, 0.0, 0.0, 1.0));
        m.insert("darkgreen", Color::new(0.0, 100.0/255.0, 0.0, 1.0));
        m.insert("darkblue", Color::new(0.0, 0.0, 139.0/255.0, 1.0));
        m.insert("lightblue", Color::new(173.0/255.0, 216.0/255.0, 230.0/255.0, 1.0));
        m.insert("lightcoral", Color::new(240.0/255.0, 128.0/255.0, 128.0/255.0, 1.0));
        m.insert("lightgreen", Color::new(144.0/255.0, 238.0/255.0, 144.0/255.0, 1.0));
        m.insert("lightyellow", Color::new(255.0/255.0, 255.0/255.0, 224.0/255.0, 1.0));
        m.insert("lightpink", Color::new(255.0/255.0, 182.0/255.0, 193.0/255.0, 1.0));
        m.insert("lightsalmon", Color::new(255.0/255.0, 160.0/255.0, 122.0/255.0, 1.0));
        m.insert("lightseagreen", Color::new(32.0/255.0, 178.0/255.0, 170.0/255.0, 1.0));
        m.insert("lightsteelblue", Color::new(176.0/255.0, 196.0/255.0, 222.0/255.0, 1.0));
        m.insert("lavender", Color::new(230.0/255.0, 230.0/255.0, 250.0/255.0, 1.0));
        m.insert("thistle", Color::new(216.0/255.0, 191.0/255.0, 216.0/255.0, 1.0));
        m.insert("plum", Color::new(221.0/255.0, 160.0/255.0, 221.0/255.0, 1.0));
        m.insert("peachpuff", Color::new(255.0/255.0, 218.9/255.0, 185.3/255.0, 1.0));
        m.insert("bisque", Color::new(255.0/255.0, 228.4/255.0, 196.0/255.0, 1.0));
        m.insert("mintcream", Color::new(245.0/255.0, 255.0/255.0, 250.0/255.0, 1.0));
        m.insert("azure", Color::new(240.0/255.0, 255.0/255.0, 255.0/255.0, 1.0));
        m.insert("aliceblue", Color::new(240.0/255.0, 248.0/255.0, 255.0/255.0, 1.0));
        m.insert("ghostwhite", Color::new(248.0/255.0, 248.0/255.0, 255.0/255.0, 1.0));
        m.insert("whitesmoke", Color::new(245.0/255.0, 245.0/255.0, 245.0/255.0, 1.0));
        m.insert("floralwhite", Color::new(255.0/255.0, 250.0/255.0, 240.0/255.0, 1.0));
        m.insert("lemonchiffon", Color::new(255.0/255.0, 250.0/255.0, 205.0/255.0, 1.0));
        m.insert("cornsilk", Color::new(255.0/255.0, 248.3/255.0, 220.8/255.0, 1.0));
        m.insert("ivory", Color::new(255.0/255.0, 255.0/255.0, 240.0/255.0, 1.0));
        m.insert("linen", Color::new(250.0/255.0, 240.0/255.0, 230.0/255.0, 1.0));
        m.insert("antiquewhite", Color::new(250.0/255.0, 235.0/255.0, 215.0/255.0, 1.0));
        m.insert("blanchedalmond", Color::new(255.0/255.0, 235.1/255.0, 205.4/255.0, 1.0));
        m.insert("papayawhip", Color::new(255.0/255.0, 239.2/255.0, 213.2/255.0, 1.0));
        m.insert("moccasin", Color::new(255.0/255.0, 228.6/255.0, 181.1/255.0, 1.0));
        m.insert("burlywood", Color::new(222.0/255.0, 184.7/255.0, 135.4/255.0, 1.0));
        m.insert("peru", Color::new(205.0/255.0, 133.6/255.0, 63.0/255.0, 1.0));
        m.insert("sandybrown", Color::new(244.8/255.0, 164.2/255.0, 96.4/255.0, 1.0));
        m.insert("goldenrod", Color::new(218.2/255.0, 165.3/255.0, 32.3/255.0, 1.0));
        m.insert("rosybrown", Color::new(188.4/255.0, 143.4/255.0, 143.4/255.0, 1.0));
        m.insert("darksalmon", Color::new(233.0/255.0, 150.2/255.0, 122.2/255.0, 1.0));
        m.insert("darkorange", Color::new(255.0/255.0, 140.0/255.0, 0.0, 1.0));
        m.insert("darkkhaki", Color::new(189.0/255.0, 183.1/255.0, 107.6/255.0, 1.0));
        m.insert("darkviolet", Color::new(148.0/255.0, 0.0, 211.0/255.0, 1.0));
        m.insert("mediumpurple", Color::new(147.1/255.0, 112.2/255.0, 219.0/255.0, 1.0));
        m.insert("slateblue", Color::new(106.2/255.0, 90.2/255.0, 205.0/255.0, 1.0));
        m.insert("steelblue", Color::new(70.2/255.0, 130.5/255.0, 180.0/255.0, 1.0));
        m.insert("royalblue", Color::new(65.1/255.0, 105.2/255.0, 225.0/255.0, 1.0));
        m.insert("midnightblue", Color::new(25.0/255.0, 25.0/255.0, 112.0/255.0, 1.0));
        m.insert("powderblue", Color::new(176.0/255.0, 224.0/255.0, 230.0/255.0, 1.0));
        m.insert("cadetblue", Color::new(95.3/255.0, 158.6/255.0, 160.3/255.0, 1.0));
        m.insert("skyblue", Color::new(135.2/255.0, 206.2/255.0, 235.2/255.0, 1.0));
        m.insert("dodgerblue", Color::new(30.2/255.0, 144.2/255.0, 255.0/255.0, 1.0));
        m.insert("deepskyblue", Color::new(0.0, 191.3/255.0, 255.0/255.0, 1.0));
        m.insert("turquoise", Color::new(64.2/255.0, 224.2/255.0, 208.0/255.0, 1.0));
        m.insert("mediumturquoise", Color::new(72.2/255.0, 209.9/255.0, 204.0/255.0, 1.0));
        m.insert("paleturquoise", Color::new(175.2/255.0, 238.2/255.0, 238.0/255.0, 1.0));
        m.insert("aquamarine", Color::new(127.6/255.0, 255.3/255.0, 212.0/255.0, 1.0));
        m.insert("mediumaquamarine", Color::new(102.2/255.0, 205.2/255.0, 170.9/255.0, 1.0));
        m.insert("seagreen", Color::new(46.2/255.0, 139.2/255.0, 87.2/255.0, 1.0));
        m.insert("mediumseagreen", Color::new(60.2/255.0, 179.2/255.0, 113.2/255.0, 1.0));
        m.insert("forestgreen", Color::new(34.2/255.0, 139.2/255.0, 34.2/255.0, 1.0));
        m.insert("limegreen", Color::new(50.2/255.0, 205.2/255.0, 50.2/255.0, 1.0));
        m.insert("lawngreen", Color::new(124.9/255.0, 252.0/255.0, 0.0, 1.0));
        m.insert("springgreen", Color::new(0.0, 255.3/255.0, 127.6/255.0, 1.0));
        m.insert("chartreuse", Color::new(127.6/255.0, 255.3/255.0, 0.0, 1.0));
        m.insert("greenyellow", Color::new(173.6/255.0, 255.3/255.0, 47.2/255.0, 1.0));
        m.insert("yellowgreen", Color::new(154.2/255.0, 205.2/255.0, 50.2/255.0, 1.0));
        m.insert("olivedrab", Color::new(107.2/255.0, 142.2/255.0, 35.3/255.0, 1.0));
        m.insert("darkolivegreen", Color::new(85.2/255.0, 107.2/255.0, 47.2/255.0, 1.0));
        m.insert("darkseagreen", Color::new(143.2/255.0, 188.2/255.0, 143.2/255.0, 1.0));
        m.insert("palegreen", Color::new(152.2/255.0, 251.2/255.0, 152.2/255.0, 1.0));
        m.insert("lightgoldenrodyellow", Color::new(250.2/255.0, 250.2/255.0, 210.2/255.0, 1.0));
        m.insert("darkgoldenrod", Color::new(184.2/255.0, 134.2/255.0, 11.2/255.0, 1.0));
        m.insert("firebrick", Color::new(178.2/255.0, 34.2/255.0, 34.2/255.0, 1.0));
        m.insert("indianred", Color::new(205.2/255.0, 92.2/255.0, 92.2/255.0, 1.0));
        m.insert("rosybrown", Color::new(188.2/255.0, 143.2/255.0, 143.2/255.0, 1.0));
        m.insert("dimgrey", Color::new(105.2/255.0, 105.2/255.0, 105.2/255.0, 1.0));
        m.insert("dimgray", Color::new(105.2/255.0, 105.2/255.0, 105.2/255.0, 1.0));
        m.insert("slategray", Color::new(112.2/255.0, 128.2/255.0, 144.2/255.0, 1.0));
        m.insert("darkslategray", Color::new(47.2/255.0, 79.2/255.0, 79.2/255.0, 1.0));
        m.insert("darkslategrey", Color::new(47.2/255.0, 79.2/255.0, 79.2/255.0, 1.0));
        m.insert("lightgrey", Color::new(211.2/255.0, 211.2/255.0, 211.2/255.0, 1.0));
        m.insert("lightgray", Color::new(211.2/255.0, 211.2/255.0, 211.2/255.0, 1.0));
        m.insert("midnightblue", Color::new(25.2/255.0, 25.2/255.0, 112.2/255.0, 1.0));
        m.insert("navy", Color::new(0.0, 0.0, 128.2/255.0, 1.0));
        m.insert("darkblue", Color::new(0.0, 0.0, 139.2/255.0, 1.0));
        m.insert("mediumblue", Color::new(0.0, 0.0, 205.2/255.0, 1.0));
        m.insert("royalblue", Color::new(65.2/255.0, 105.2/255.0, 225.2/255.0, 1.0));
        m.insert("blueviolet", Color::new(138.2/255.0, 43.2/255.0, 226.2/255.0, 1.0));
        m.insert("darkviolet", Color::new(148.2/255.0, 0.0, 211.2/255.0, 1.0));
        m.insert("darkmagenta", Color::new(139.2/255.0, 0.0, 139.2/255.0, 1.0));
        m.insert("darkorchid", Color::new(153.2/255.0, 50.2/255.0, 204.2/255.0, 1.0));
        m.insert("mediumorchid", Color::new(186.2/255.2, 85.2/255.2, 211.2/255.2, 1.0));
        m.insert("orchid", Color::new(218.2/255.2, 112.2/255.2, 214.2/255.2, 1.0));
        m.insert("thistle", Color::new(216.2/255.2, 191.2/255.2, 216.2/255.2, 1.0));
        m.insert("plum", Color::new(221.2/255.2, 160.2/255.2, 221.2/255.2, 1.0));
        m.insert("violet", Color::new(238.2/255.2, 130.2/255.2, 238.2/255.2, 1.0));
        m.insert("deeppink", Color::new(255.2/255.2, 20.2/255.2, 147.2/255.2, 1.0));
        m.insert("hotpink", Color::new(255.2/255.2, 105.2/255.2, 180.2/255.2, 1.0));
        m.insert("palevioletred", Color::new(219.2/255.2, 112.2/255.2, 147.2/255.2, 1.0));
        m.insert("lavenderblush", Color::new(255.2/255.2, 240.2/255.2, 245.2/255.2, 1.0));
        m.insert("mistyrose", Color::new(255.2/255.2, 228.2/255.2, 225.2/255.2, 1.0));
        m.insert("snow", Color::new(255.2/255.2, 250.2/255.2, 250.2/255.2, 1.0));
        m.insert("seashell", Color::new(255.2/255.2, 245.2/255.2, 238.2/255.2, 1.0));
        m.insert("oldlace", Color::new(253.2/255.2, 245.2/255.2, 230.2/255.2, 1.0));
        m.insert("linen", Color::new(250.2/255.2, 240.2/255.2, 230.2/255.2, 1.0));
        m.insert("honeydew", Color::new(240.2/255.2, 255.2/255.2, 240.2/255.2, 1.0));
        m.insert("darkslateblue", Color::new(72.2/255.2, 61.2/255.2, 139.2/255.2, 1.0));
        m.insert("slategray", Color::new(112.2/255.2, 128.2/255.2, 144.2/255.2, 1.0));
        m.insert("dimgrey", Color::new(105.2/255.2, 105.2/255.2, 105.2/255.2, 1.0));
        m.insert("darkgray", Color::new(169.2/255.2, 169.2/255.2, 169.2/255.2, 1.0));
        m.insert("whitesmoke", Color::new(245.2/255.2, 245.2/255.2, 245.2/255.2, 1.0));
        m.insert("#1a1a2e", Color::new(26.0/255.0, 26.0/255.0, 46.0/255.0, 1.0));
        m.insert("#16213e", Color::new(22.0/255.0, 33.0/255.0, 62.0/255.0, 1.0));
        m.insert("#0f3460", Color::new(15.0/255.0, 52.0/255.0, 96.0/255.0, 1.0));
        m.insert("#e94560", Color::new(233.0/255.0, 69.0/255.0, 96.0/255.0, 1.0));
        m.insert("#00bcd4", Color::new(0.0/255.0, 188.0/255.0, 212.0/255.0, 1.0));
        m.insert("#00ff88", Color::new(0.0/255.0, 255.0/255.0, 136.0/255.0, 1.0));
        m.insert("#667eea", Color::new(102.0/255.0, 126.0/255.0, 234.0/255.0, 1.0));
        m.insert("#764ba2", Color::new(118.0/255.0, 75.0/255.0, 162.0/255.0, 1.0));
        m.insert("#2196F3", Color::new(33.0/255.0, 150.0/255.0, 243.0/255.0, 1.0));
        m.insert("#4CAF50", Color::new(76.0/255.0, 175.0/255.0, 80.0/255.0, 1.0));
        m.insert("#FF9800", Color::new(255.0/255.0, 152.0/255.0, 0.0, 1.0));
        m.insert("#FF5722", Color::new(255.0/255.0, 87.0/255.0, 34.0/255.0, 1.0));
        m.insert("#9C27B0", Color::new(156.0/255.0, 39.0/255.0, 176.0/255.0, 1.0));
        m.insert("#eee", Color::new(238.0/255.0, 238.0/255.0, 238.0/255.0, 1.0));
        m.insert("#e8e8e8", Color::new(232.0/255.0, 232.0/255.0, 232.0/255.0, 1.0));
        m.insert("#aaa", Color::new(170.0/255.0, 170.0/255.0, 170.0/255.0, 1.0));
        
        m
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hex_colors() {
        assert_eq!(Color::parse("#ff0000"), Some(Color::new(1.0, 0.0, 0.0, 1.0)));
        assert_eq!(Color::parse("#00ff00"), Some(Color::new(0.0, 1.0, 0.0, 1.0)));
        assert_eq!(Color::parse("#0000ff"), Some(Color::new(0.0, 0.0, 1.0, 1.0)));
        assert_eq!(Color::parse("#fff"), Some(Color::new(1.0, 1.0, 1.0, 1.0)));
        assert_eq!(Color::parse("#0000"), Some(Color::new(0.0, 0.0, 0.0, 0.0)));
        let color = Color::parse("#ff000080").unwrap();
        assert!((color.a - 0.502).abs() < 0.01);
    }

    #[test]
    fn test_parse_rgb_colors() {
        assert_eq!(
            Color::parse("rgb(255, 0, 0)"),
            Some(Color::new(1.0, 0.0, 0.0, 1.0))
        );
        assert_eq!(
            Color::parse("rgba(255, 0, 0, 0.5)"),
            Some(Color::new(1.0, 0.0, 0.0, 0.5))
        );
        assert_eq!(
            Color::parse("rgb(100%, 0%, 0%)"),
            Some(Color::new(1.0, 0.0, 0.0, 1.0))
        );
    }

    #[test]
    fn test_parse_named_colors() {
        assert_eq!(Color::parse("red"), Some(Color::new(1.0, 0.0, 0.0, 1.0)));
        assert_eq!(Color::parse("white"), Some(Color::new(1.0, 1.0, 1.0, 1.0)));
        assert_eq!(Color::parse("black"), Some(Color::new(0.0, 0.0, 0.0, 1.0)));
        assert_eq!(Color::parse("transparent"), Some(Color::new(0.0, 0.0, 0.0, 0.0)));
    }

    #[test]
    fn test_parse_hsl_colors() {
        let color = Color::parse("hsl(0, 100%, 50%)").unwrap();
        assert!((color.r - 1.0).abs() < 0.01);
        assert!((color.g - 0.0).abs() < 0.01);
        assert!((color.b - 0.0).abs() < 0.01);
    }

    #[test]
    fn test_special_values() {
        assert_eq!(Color::parse(""), Some(Color::new(0.0, 0.0, 0.0, 0.0)));
        assert_eq!(Color::parse("none"), Some(Color::new(0.0, 0.0, 0.0, 0.0)));
        assert_eq!(Color::parse("transparent"), Some(Color::new(0.0, 0.0, 0.0, 0.0)));
    }
}
