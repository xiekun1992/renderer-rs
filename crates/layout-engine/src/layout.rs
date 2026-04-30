use crate::css_parser::{ComputedStyle, CssStylesheet};
use crate::dom::{ElementData, Node, NodeType};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DisplayType {
    Block,
    Inline,
    InlineBlock,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PositionType {
    Static,
    Relative,
    Absolute,
    Fixed,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BoxSizing {
    ContentBox,
    BorderBox,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Dimensions {
    pub width: f32,
    pub height: f32,
    pub padding: EdgeValues,
    pub border: EdgeValues,
    pub margin: EdgeValues,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EdgeValues {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl EdgeValues {
    pub fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self { top, right, bottom, left }
    }

    pub fn all(value: f32) -> Self {
        Self::new(value, value, value, value)
    }

    pub fn horizontal(&self) -> f32 {
        self.left + self.right
    }

    pub fn vertical(&self) -> f32 {
        self.top + self.bottom
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x
            && x <= self.x + self.width
            && y >= self.y
            && y <= self.y + self.height
    }
}

#[derive(Debug, Clone)]
pub struct LayoutBox {
    pub box_type: BoxType,
    pub dimensions: Dimensions,
    pub content_rect: Rect,
    pub children: Vec<LayoutBox>,
    pub style: ComputedStyle,
}

#[derive(Debug, Clone)]
pub enum BoxType {
    BlockNode(ElementData),
    InlineNode(ElementData),
    AnonymousBlock,
}

impl LayoutBox {
    pub fn new(box_type: BoxType, style: ComputedStyle) -> Self {
        Self {
            box_type,
            dimensions: Dimensions::default(),
            content_rect: Rect::new(0.0, 0.0, 0.0, 0.0),
            children: Vec::new(),
            style,
        }
    }

    pub fn get_element(&self) -> Option<&ElementData> {
        match &self.box_type {
            BoxType::BlockNode(elem) | BoxType::InlineNode(elem) => Some(elem),
            BoxType::AnonymousBlock => None,
        }
    }
}

pub struct LayoutEngine {
    viewport_width: f32,
    viewport_height: f32,
}

impl LayoutEngine {
    pub fn new(viewport_width: f32, viewport_height: f32) -> Self {
        Self {
            viewport_width,
            viewport_height,
        }
    }

    pub fn layout(&self, root: &Node, stylesheet: &CssStylesheet) -> LayoutBox {
        let containing_block = Rect::new(
            0.0,
            0.0,
            self.viewport_width,
            self.viewport_height,
        );

        let mut layout_root = self.build_layout_tree(root, stylesheet);
        
        let html_box = Self::find_html_layout(&mut layout_root);
        if let Some(html) = html_box {
            html.content_rect = Rect::new(0.0, 0.0, self.viewport_width, self.viewport_height);
            
            let body_box = Self::find_body_layout_in(html);
            if let Some(body) = body_box {
                self.layout_body(body, &containing_block);
            }
            return layout_root;
        }
        
        let body_box = Self::find_body_layout(&mut layout_root);
        if let Some(body) = body_box {
            self.layout_body(body, &containing_block);
            return layout_root;
        }
        
        self.layout_box(&mut layout_root, &containing_block);
        layout_root
    }
    
    fn find_html_layout(layout_box: &mut LayoutBox) -> Option<&mut LayoutBox> {
        match &layout_box.box_type {
            BoxType::BlockNode(elem) | BoxType::InlineNode(elem) => {
                if elem.tag_name.eq_ignore_ascii_case("html") {
                    return Some(layout_box);
                }
            }
            _ => {}
        }
        
        for child in &mut layout_box.children {
            if let Some(found) = Self::find_html_layout(child) {
                return Some(found);
            }
        }
        
        None
    }
    
    fn find_body_layout_in(layout_box: &mut LayoutBox) -> Option<&mut LayoutBox> {
        match &layout_box.box_type {
            BoxType::BlockNode(elem) | BoxType::InlineNode(elem) => {
                if elem.tag_name.eq_ignore_ascii_case("body") {
                    return Some(layout_box);
                }
            }
            _ => {}
        }
        
        for child in &mut layout_box.children {
            if let Some(found) = Self::find_body_layout_in(child) {
                return Some(found);
            }
        }
        
        None
    }
    
    fn find_body_layout(layout_box: &mut LayoutBox) -> Option<&mut LayoutBox> {
        match &layout_box.box_type {
            BoxType::BlockNode(elem) | BoxType::InlineNode(elem) => {
                if elem.tag_name.eq_ignore_ascii_case("body") {
                    return Some(layout_box);
                }
            }
            _ => {}
        }
        
        for child in &mut layout_box.children {
            if let Some(found) = Self::find_body_layout(child) {
                return Some(found);
            }
        }
        
        None
    }
    
    fn layout_body(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let width = containing_block.width;
        
        layout_box.content_rect.x = containing_block.x;
        layout_box.content_rect.y = containing_block.y;
        layout_box.content_rect.width = width;
        
        let content_x = containing_block.x + layout_box.dimensions.padding.left;
        let content_width = width - layout_box.dimensions.padding.horizontal();
        
        let mut y = containing_block.y;
        let mut total_height = 0.0_f32;

        for child in &mut layout_box.children {
            if Self::is_text_only(child) {
                continue;
            }
            
            let child_containing_block = Rect::new(
                content_x,
                y + layout_box.dimensions.padding.top,
                content_width,
                containing_block.height,
            );

            self.layout_box(child, &child_containing_block);

            y += child.content_rect.height
                + child.dimensions.margin.vertical()
                + child.dimensions.padding.vertical()
                + child.dimensions.border.vertical();
            total_height += child.content_rect.height
                + child.dimensions.margin.vertical()
                + child.dimensions.padding.vertical()
                + child.dimensions.border.vertical();
        }

        let height = if layout_box.dimensions.height > 0.0 {
            layout_box.dimensions.height
        } else {
            total_height + layout_box.dimensions.padding.vertical()
        };

        layout_box.content_rect.height = height;
    }
    
    fn is_text_only(layout_box: &LayoutBox) -> bool {
        matches!(layout_box.box_type, BoxType::AnonymousBlock) 
            && layout_box.content_rect.width == 0.0 
            && layout_box.content_rect.height == 0.0
    }

    fn build_layout_tree(&self, node: &Node, stylesheet: &CssStylesheet) -> LayoutBox {
        match &node.node_type {
            NodeType::Document => {
                let mut layout_box = LayoutBox::new(
                    BoxType::AnonymousBlock,
                    ComputedStyle::new(),
                );

                for child in &node.children {
                    let child_box = self.build_layout_tree(child, stylesheet);
                    layout_box.children.push(child_box);
                }

                layout_box
            }
            NodeType::Element(element) => {
                let mut style = ComputedStyle::new();

                for rule in stylesheet.find_matching_rules(element) {
                    style.merge(&rule.declarations);
                }

                let display = self.get_display_type(&style);

                let box_type = match display {
                    DisplayType::Block => BoxType::BlockNode(element.clone()),
                    DisplayType::Inline | DisplayType::InlineBlock => BoxType::InlineNode(element.clone()),
                    DisplayType::None => {
                        return LayoutBox::new(BoxType::BlockNode(element.clone()), style);
                    }
                };

                let mut layout_box = LayoutBox::new(box_type, style);
                layout_box.dimensions = self.parse_dimensions(&layout_box.style);

                for child in &node.children {
                    let child_box = self.build_layout_tree(child, stylesheet);
                    layout_box.children.push(child_box);
                }

                layout_box
            }
            NodeType::Text(text) => {
                let style = ComputedStyle::new();
                let mut layout_box = LayoutBox::new(BoxType::AnonymousBlock, style);

                if !text.trim().is_empty() {
                    let text_width = text.len() as f32 * 8.0;
                    let text_height = 16.0;
                    layout_box.content_rect = Rect::new(0.0, 0.0, text_width, text_height);
                }

                layout_box
            }
            _ => {
                let mut layout_box = LayoutBox::new(
                    BoxType::AnonymousBlock,
                    ComputedStyle::new(),
                );

                for child in &node.children {
                    let child_box = self.build_layout_tree(child, stylesheet);
                    layout_box.children.push(child_box);
                }

                layout_box
            }
        }
    }

    fn get_display_type(&self, style: &ComputedStyle) -> DisplayType {
        match style.get("display") {
            Some(value) => match value.as_str() {
                "block" => DisplayType::Block,
                "inline" => DisplayType::Inline,
                "inline-block" => DisplayType::InlineBlock,
                "none" => DisplayType::None,
                _ => DisplayType::Block,
            },
            None => DisplayType::Block,
        }
    }

    fn parse_dimensions(&self, style: &ComputedStyle) -> Dimensions {
        let mut dimensions = Dimensions::default();

        if let Some(width) = style.get("width") {
            dimensions.width = self.parse_length(width);
        }

        if let Some(height) = style.get("height") {
            dimensions.height = self.parse_length(height);
        }

        dimensions.margin = self.parse_edge_values(style, "margin");
        dimensions.padding = self.parse_edge_values(style, "padding");
        dimensions.border = self.parse_edge_values(style, "border-width");

        dimensions
    }

    fn parse_edge_values(&self, style: &ComputedStyle, property: &str) -> EdgeValues {
        let mut edges = EdgeValues::default();

        if let Some(value) = style.get(&format!("{}-top", property)) {
            edges.top = self.parse_length(value);
        }
        if let Some(value) = style.get(&format!("{}-right", property)) {
            edges.right = self.parse_length(value);
        }
        if let Some(value) = style.get(&format!("{}-bottom", property)) {
            edges.bottom = self.parse_length(value);
        }
        if let Some(value) = style.get(&format!("{}-left", property)) {
            edges.left = self.parse_length(value);
        }

        if let Some(value) = style.get(property) {
            let parts: Vec<&str> = value.split_whitespace().collect();
            match parts.len() {
                1 => {
                    let v = self.parse_length(parts[0]);
                    edges = EdgeValues::all(v);
                }
                2 => {
                    let v1 = self.parse_length(parts[0]);
                    let v2 = self.parse_length(parts[1]);
                    edges = EdgeValues::new(v1, v2, v1, v2);
                }
                4 => {
                    edges = EdgeValues::new(
                        self.parse_length(parts[0]),
                        self.parse_length(parts[1]),
                        self.parse_length(parts[2]),
                        self.parse_length(parts[3]),
                    );
                }
                _ => {}
            }
        }

        edges
    }

    fn parse_length(&self, value: &str) -> f32 {
        let value = value.trim();

        if value == "auto" {
            return 0.0;
        }

        if value.ends_with("px") {
            return value.trim_end_matches("px").parse().unwrap_or(0.0);
        }

        if value.ends_with('%') {
            let percent: f32 = value.trim_end_matches('%').parse().unwrap_or(0.0);
            return percent / 100.0 * self.viewport_width;
        }

        if value.ends_with("em") {
            let em: f32 = value.trim_end_matches("em").parse().unwrap_or(1.0);
            return em * 16.0;
        }

        if value.ends_with("rem") {
            let rem: f32 = value.trim_end_matches("rem").parse().unwrap_or(1.0);
            return rem * 16.0;
        }

        value.parse().unwrap_or(0.0)
    }

    fn layout_box(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        match layout_box.box_type {
            BoxType::BlockNode(_) => {
                self.layout_block(layout_box, containing_block);
            }
            BoxType::InlineNode(_) => {
                self.layout_inline(layout_box, containing_block);
            }
            BoxType::AnonymousBlock => {
                self.layout_anonymous(layout_box, containing_block);
            }
        }
    }

    fn layout_block(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let width = if layout_box.dimensions.width > 0.0 {
            layout_box.dimensions.width
        } else {
            containing_block.width
                - layout_box.dimensions.margin.horizontal()
                - layout_box.dimensions.padding.horizontal()
                - layout_box.dimensions.border.horizontal()
        };

        let start_y = containing_block.y + layout_box.dimensions.margin.top;
        let mut y = start_y;

        for child in &mut layout_box.children {
            if Self::is_text_only(child) {
                continue;
            }
            
            let child_containing_block = Rect::new(
                containing_block.x + layout_box.dimensions.margin.left
                    + layout_box.dimensions.padding.left
                    + layout_box.dimensions.border.left,
                y,
                width,
                containing_block.height,
            );

            self.layout_box(child, &child_containing_block);

            y += child.content_rect.height
                + child.dimensions.margin.vertical()
                + child.dimensions.padding.vertical()
                + child.dimensions.border.vertical();
        }

        let height = if layout_box.dimensions.height > 0.0 {
            layout_box.dimensions.height
        } else {
            y - start_y
        };

        layout_box.content_rect = Rect::new(
            containing_block.x,
            start_y,
            width,
            height,
        );
    }

    fn layout_inline(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let mut x = containing_block.x;
        let mut y = containing_block.y;
        let mut line_height = 0.0_f32;
        let mut max_width = 0.0_f32;

        for child in &mut layout_box.children {
            let child_containing_block = Rect::new(x, y, containing_block.width, containing_block.height);
            self.layout_box(child, &child_containing_block);

            if x + child.content_rect.width > containing_block.x + containing_block.width {
                x = containing_block.x;
                y += line_height;
                line_height = 0.0;
            }

            child.content_rect.x = x;
            child.content_rect.y = y;

            line_height = line_height.max(child.content_rect.height);
            x += child.content_rect.width;
            max_width = max_width.max(x - containing_block.x);
        }

        layout_box.content_rect = Rect::new(
            containing_block.x,
            containing_block.y,
            max_width,
            y + line_height - containing_block.y,
        );
    }

    fn layout_anonymous(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let mut y = containing_block.y;
        let mut max_width = 0.0_f32;
        let mut total_height = 0.0_f32;

        for child in &mut layout_box.children {
            let child_containing_block = Rect::new(
                containing_block.x,
                y,
                containing_block.width,
                containing_block.height,
            );
            
            self.layout_box(child, &child_containing_block);
            
            max_width = max_width.max(child.content_rect.width);
            total_height += child.content_rect.height;
            y = child.content_rect.y + child.content_rect.height;
        }

        if layout_box.content_rect.width == 0.0 {
            layout_box.content_rect.width = if max_width > 0.0 { max_width } else { containing_block.width };
        }
        if layout_box.content_rect.height == 0.0 {
            layout_box.content_rect.height = if total_height > 0.0 { total_height } else { 16.0 };
        }
        
        layout_box.content_rect.x = containing_block.x;
        layout_box.content_rect.y = containing_block.y;
    }
}

pub fn print_layout_box(layout_box: &LayoutBox, indent: usize) {
    let prefix = "  ".repeat(indent);

    let type_str = match &layout_box.box_type {
        BoxType::BlockNode(elem) => format!("Block({})", elem.tag_name),
        BoxType::InlineNode(elem) => format!("Inline({})", elem.tag_name),
        BoxType::AnonymousBlock => "Anonymous".to_string(),
    };

    let rect = &layout_box.content_rect;
    println!(
        "{}{}: x={:.1}, y={:.1}, w={:.1}, h={:.1}",
        prefix, type_str, rect.x, rect.y, rect.width, rect.height
    );

    for child in &layout_box.children {
        print_layout_box(child, indent + 1);
    }
}
