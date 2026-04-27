use crate::layout::{LayoutBox, Rect};

pub struct Renderer {
    width: usize,
    height: usize,
    buffer: Vec<Vec<char>>,
}

impl Renderer {
    pub fn new(width: usize, height: usize) -> Self {
        let buffer = vec![vec![' '; width]; height];
        Self { width, height, buffer }
    }

    pub fn render(&mut self, layout_box: &LayoutBox) {
        self.render_box(layout_box);
    }

    fn render_box(&mut self, layout_box: &LayoutBox) {
        let rect = &layout_box.content_rect;

        let x1 = (rect.x as usize).min(self.width);
        let y1 = (rect.y as usize).min(self.height);
        let x2 = ((rect.x + rect.width) as usize).min(self.width);
        let y2 = ((rect.y + rect.height) as usize).min(self.height);

        for y in y1..y2 {
            for x in x1..x2 {
                if y < self.height && x < self.width {
                    let is_border = y == y1 || y == y2 - 1 || x == x1 || x == x2 - 1;
                    self.buffer[y][x] = if is_border { '+' } else { '#' };
                }
            }
        }

        for child in &layout_box.children {
            self.render_box(child);
        }
    }

    pub fn to_string(&self) -> String {
        self.buffer
            .iter()
            .map(|row| row.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn print(&self) {
        println!("{}", self.to_string());
    }
}

pub struct TextRenderer;

impl TextRenderer {
    pub fn render(layout_box: &LayoutBox, indent: usize) {
        let prefix = "  ".repeat(indent);

        let (type_str, content) = match &layout_box.box_type {
            crate::layout::BoxType::BlockNode(elem) => {
                (format!("Block({})", elem.tag_name), None)
            }
            crate::layout::BoxType::InlineNode(elem) => {
                (format!("Inline({})", elem.tag_name), None)
            }
            crate::layout::BoxType::AnonymousBlock => {
                ("Text".to_string(), None)
            }
        };

        let rect = &layout_box.content_rect;
        let style_str = if !layout_box.style.properties.is_empty() {
            let props: Vec<String> = layout_box
                .style
                .properties
                .iter()
                .map(|(k, v)| format!("{}: {}", k, v))
                .collect();
            format!(" [{}]", props.join("; "))
        } else {
            String::new()
        };

        println!(
            "{}{}: ({:.0}, {:.0}) {:.0}x{:.0}{}",
            prefix, type_str, rect.x, rect.y, rect.width, rect.height, style_str
        );

        for child in &layout_box.children {
            Self::render(child, indent + 1);
        }
    }
}

pub struct HtmlRenderer;

impl HtmlRenderer {
    pub fn render(layout_box: &LayoutBox) -> String {
        Self::render_box(layout_box, 0)
    }

    fn render_box(layout_box: &LayoutBox, depth: usize) -> String {
        let indent = "  ".repeat(depth);
        let mut result = String::new();

        match &layout_box.box_type {
            crate::layout::BoxType::BlockNode(elem) => {
                result.push_str(&format!("{}<{}", indent, elem.tag_name));

                for (key, value) in &elem.attributes {
                    result.push_str(&format!(" {}=\"{}\"", key, value));
                }

                let style_attrs: Vec<String> = layout_box
                    .style
                    .properties
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k, v))
                    .collect();

                if !style_attrs.is_empty() {
                    result.push_str(&format!(" style=\"{}\"", style_attrs.join("; ")));
                }

                if layout_box.children.is_empty() {
                    result.push_str(" />\n");
                } else {
                    result.push_str(">\n");

                    for child in &layout_box.children {
                        result.push_str(&Self::render_box(child, depth + 1));
                    }

                    result.push_str(&format!("{}</{}>\n", indent, elem.tag_name));
                }
            }
            crate::layout::BoxType::InlineNode(elem) => {
                result.push_str(&format!("{}<{}", indent, elem.tag_name));

                for (key, value) in &elem.attributes {
                    result.push_str(&format!(" {}=\"{}\"", key, value));
                }

                if layout_box.children.is_empty() {
                    result.push_str(" />\n");
                } else {
                    result.push_str(">\n");

                    for child in &layout_box.children {
                        result.push_str(&Self::render_box(child, depth + 1));
                    }

                    result.push_str(&format!("{}</{}>\n", indent, elem.tag_name));
                }
            }
            crate::layout::BoxType::AnonymousBlock => {
                result.push_str(&format!("{}[Anonymous]\n", indent));
            }
        }

        result
    }
}
