use crate::css_parser::{ComputedStyle, CssStylesheet};
use crate::dom::{ElementData, Node, NodeType};
use crate::text_metrics::measure_text;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DisplayType {
    Block,
    Inline,
    InlineBlock,
    Flex,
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FlexDirection {
    Row,
    RowReverse,
    Column,
    ColumnReverse,
}

impl Default for FlexDirection {
    fn default() -> Self {
        FlexDirection::Row
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JustifyContent {
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

impl Default for JustifyContent {
    fn default() -> Self {
        JustifyContent::FlexStart
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AlignItems {
    FlexStart,
    FlexEnd,
    Center,
    Stretch,
    Baseline,
}

impl Default for AlignItems {
    fn default() -> Self {
        AlignItems::Stretch
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FlexWrap {
    Nowrap,
    Wrap,
    WrapReverse,
}

impl Default for FlexWrap {
    fn default() -> Self {
        FlexWrap::Nowrap
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Dimensions {
    pub width: f32,
    pub height: f32,
    pub padding: EdgeValues,
    pub border: EdgeValues,
    pub margin: EdgeValues,
    pub position: Position,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Position {
    pub top: Option<f32>,
    pub right: Option<f32>,
    pub bottom: Option<f32>,
    pub left: Option<f32>,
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
pub struct FlexItem {
    pub child_idx: usize,
    pub main_size: f32,
    pub cross_size: f32,
    pub main_margin: f32,
    pub cross_margin_before: f32,
    pub cross_margin_after: f32,
    pub flex_grow: f32,
    pub flex_shrink: f32,
    pub base_size: f32,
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
            
            self.layout_positioned_elements(&mut layout_root, &containing_block);
            return layout_root;
        }
        
        let body_box = Self::find_body_layout(&mut layout_root);
        if let Some(body) = body_box {
            self.layout_body(body, &containing_block);
        }
        
        self.layout_positioned_elements(&mut layout_root, &containing_block);
        layout_root
    }
    
    fn layout_positioned_elements(&self, root: &mut LayoutBox, viewport: &Rect) {
        let mut positioned_elements: Vec<Vec<usize>> = Vec::new();
        self.collect_positioned_elements(root, &mut positioned_elements, Vec::new());
        
        for path in positioned_elements {
            let containing_block = self.find_positioned_containing_block(root, &path);
            self.layout_positioned_child(root, &path, &containing_block, viewport);
        }
    }
    
    fn collect_positioned_elements<'a>(
        &self,
        layout_box: &mut LayoutBox,
        result: &mut Vec<Vec<usize>>,
        current_path: Vec<usize>,
    ) {
        for (i, child) in layout_box.children.iter_mut().enumerate() {
            if Self::is_text_only(child) {
                continue;
            }
            
            let child_position = self.get_position_type(&child.style);
            if child_position == PositionType::Absolute || child_position == PositionType::Fixed {
                let mut path = current_path.clone();
                path.push(i);
                result.push(path);
            }
            
            let mut child_path = current_path.clone();
            child_path.push(i);
            self.collect_positioned_elements(child, result, child_path);
        }
    }
    
    fn find_positioned_containing_block(&self, root: &LayoutBox, path: &[usize]) -> Rect {
        let mut current = root;
        let mut containing_block = root.content_rect;
        
        for &idx in path {
            let current_position = self.get_position_type(&current.style);
            if current_position == PositionType::Relative 
                || current_position == PositionType::Absolute 
                || current_position == PositionType::Fixed {
                containing_block = current.content_rect;
            }
            
            if idx < current.children.len() {
                current = &current.children[idx];
            }
        }
        
        containing_block
    }
    
    fn layout_positioned_child(
        &self,
        root: &mut LayoutBox,
        path: &[usize],
        containing_block: &Rect,
        viewport: &Rect,
    ) {
        if path.is_empty() {
            return;
        }
        
        let mut current = root;
        for &idx in &path[..path.len() - 1] {
            if idx < current.children.len() {
                current = &mut current.children[idx];
            } else {
                return;
            }
        }
        
        let last_idx = path[path.len() - 1];
        if last_idx >= current.children.len() {
            return;
        }
        
        let child = &mut current.children[last_idx];
        let position_type = self.get_position_type(&child.style);
        
        let actual_containing_block = if position_type == PositionType::Fixed {
            *viewport
        } else {
            *containing_block
        };
        
        self.layout_absolute(child, &actual_containing_block);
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
            
            let child_position = self.get_position_type(&child.style);
            if child_position == PositionType::Absolute || child_position == PositionType::Fixed {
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
                + child.dimensions.margin.vertical();
            total_height += child.content_rect.height
                + child.dimensions.margin.vertical();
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

                Self::apply_default_styles(&element.tag_name, &mut style);

                for rule in stylesheet.find_matching_rules(element) {
                    style.merge(&rule.declarations);
                }

                let display = self.get_display_type(&style);

                let box_type = match display {
                    DisplayType::Block | DisplayType::Flex => BoxType::BlockNode(element.clone()),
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
                    let font_size = 16.0;
                    let metrics = measure_text(text, font_size);
                    layout_box.content_rect = Rect::new(0.0, 0.0, metrics.width, metrics.height);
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

    fn apply_default_styles(tag_name: &str, style: &mut ComputedStyle) {
        let tag_lower = tag_name.to_lowercase();
        
        match tag_lower.as_str() {
            "span" | "a" | "em" | "strong" | "b" | "i" | "u" | "small" | "big" | "sub" | "sup" => {
                style.insert("display".to_string(), "inline".to_string());
            }
            "div" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "li" | "table" | "form" | "header" | "footer" | "section" | "article" | "nav" | "aside" | "main" => {
                style.insert("display".to_string(), "block".to_string());
            }
            _ => {}
        }
    }

    fn get_display_type(&self, style: &ComputedStyle) -> DisplayType {
        match style.get("display") {
            Some(value) => match value.as_str() {
                "block" => DisplayType::Block,
                "inline" => DisplayType::Inline,
                "inline-block" => DisplayType::InlineBlock,
                "flex" => DisplayType::Flex,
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
        dimensions.border = self.parse_border(style);
        dimensions.position = self.parse_position(style);

        dimensions
    }

    fn parse_border(&self, style: &ComputedStyle) -> EdgeValues {
        let mut edges = self.parse_edge_values(style, "border-width");
        
        if let Some(value) = style.get("border") {
            let parts: Vec<&str> = value.split_whitespace().collect();
            if !parts.is_empty() {
                let width = self.parse_length(parts[0]);
                if edges.top == 0.0 && edges.right == 0.0 && edges.bottom == 0.0 && edges.left == 0.0 {
                    edges = EdgeValues::all(width);
                }
            }
        }
        
        edges
    }

    fn parse_position(&self, style: &ComputedStyle) -> Position {
        let mut position = Position::default();

        if let Some(top) = style.get("top") {
            position.top = Some(self.parse_length(top));
        }
        if let Some(right) = style.get("right") {
            position.right = Some(self.parse_length(right));
        }
        if let Some(bottom) = style.get("bottom") {
            position.bottom = Some(self.parse_length(bottom));
        }
        if let Some(left) = style.get("left") {
            position.left = Some(self.parse_length(left));
        }

        position
    }

    fn get_position_type(&self, style: &ComputedStyle) -> PositionType {
        match style.get("position") {
            Some(value) => match value.as_str() {
                "static" => PositionType::Static,
                "relative" => PositionType::Relative,
                "absolute" => PositionType::Absolute,
                "fixed" => PositionType::Fixed,
                _ => PositionType::Static,
            },
            None => PositionType::Static,
        }
    }

    fn parse_edge_values(&self, style: &ComputedStyle, property: &str) -> EdgeValues {
        let mut edges = EdgeValues::default();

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

        edges
    }

    fn get_box_sizing(&self, style: &ComputedStyle) -> BoxSizing {
        match style.get("box-sizing") {
            Some(value) => match value.as_str() {
                "content-box" => BoxSizing::ContentBox,
                "border-box" => BoxSizing::BorderBox,
                _ => BoxSizing::ContentBox,
            },
            None => BoxSizing::ContentBox,
        }
    }

    fn get_font_size(&self, style: &ComputedStyle) -> f32 {
        match style.get("font-size") {
            Some(value) => self.parse_length(value),
            None => 16.0,
        }
    }

    fn get_line_height(&self, style: &ComputedStyle, font_size: f32) -> f32 {
        match style.get("line-height") {
            Some(value) => {
                if value.ends_with("px") {
                    self.parse_length(value)
                } else if value == "normal" {
                    font_size * 1.2
                } else if let Ok(ratio) = value.parse::<f32>() {
                    font_size * ratio
                } else {
                    font_size * 1.2
                }
            }
            None => font_size * 1.2,
        }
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
        let position_type = self.get_position_type(&layout_box.style);
        let display = self.get_display_type(&layout_box.style);
        
        if position_type == PositionType::Absolute || position_type == PositionType::Fixed {
            self.layout_absolute(layout_box, containing_block);
            return;
        }
        
        if display == DisplayType::Flex {
            self.layout_flex(layout_box, containing_block);
            return;
        }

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

    fn layout_absolute(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let box_sizing = self.get_box_sizing(&layout_box.style);
        
        let outer_width = if layout_box.dimensions.width > 0.0 {
            layout_box.dimensions.width
        } else {
            containing_block.width
                - layout_box.dimensions.margin.horizontal()
        };

        let content_width = if layout_box.dimensions.width > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.width
                    - layout_box.dimensions.padding.horizontal()
                    - layout_box.dimensions.border.horizontal()
            } else {
                layout_box.dimensions.width
            }
        } else {
            outer_width
                - layout_box.dimensions.padding.horizontal()
                - layout_box.dimensions.border.horizontal()
        };

        let outer_height = if layout_box.dimensions.height > 0.0 {
            layout_box.dimensions.height
        } else {
            containing_block.height
                - layout_box.dimensions.margin.vertical()
        };

        let content_height = if layout_box.dimensions.height > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.height
                    - layout_box.dimensions.padding.vertical()
                    - layout_box.dimensions.border.vertical()
            } else {
                layout_box.dimensions.height
            }
        } else {
            outer_height
                - layout_box.dimensions.padding.vertical()
                - layout_box.dimensions.border.vertical()
        };

        let mut x = containing_block.x + layout_box.dimensions.margin.left;
        let mut y = containing_block.y + layout_box.dimensions.margin.top;

        if let Some(left) = layout_box.dimensions.position.left {
            x = containing_block.x + left + layout_box.dimensions.margin.left;
        } else if let Some(right) = layout_box.dimensions.position.right {
            x = containing_block.x + containing_block.width - right - outer_width;
        }

        if let Some(top) = layout_box.dimensions.position.top {
            y = containing_block.y + top + layout_box.dimensions.margin.top;
        } else if let Some(bottom) = layout_box.dimensions.position.bottom {
            y = containing_block.y + containing_block.height - bottom - outer_height;
        }

        let child_containing_block = Rect::new(
            x + layout_box.dimensions.padding.left + layout_box.dimensions.border.left,
            y + layout_box.dimensions.padding.top + layout_box.dimensions.border.top,
            content_width,
            content_height,
        );

        for child in &mut layout_box.children {
            if Self::is_text_only(child) {
                continue;
            }
            self.layout_box(child, &child_containing_block);
        }

        layout_box.content_rect = Rect::new(x, y, outer_width, outer_height);
    }

    fn layout_block(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let position_type = self.get_position_type(&layout_box.style);
        let box_sizing = self.get_box_sizing(&layout_box.style);
        
        let content_width = if layout_box.dimensions.width > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.width
                    - layout_box.dimensions.padding.horizontal()
                    - layout_box.dimensions.border.horizontal()
            } else {
                layout_box.dimensions.width
            }
        } else {
            containing_block.width
                - layout_box.dimensions.margin.horizontal()
                - layout_box.dimensions.padding.horizontal()
                - layout_box.dimensions.border.horizontal()
        };

        let outer_width = content_width
            + layout_box.dimensions.padding.horizontal()
            + layout_box.dimensions.border.horizontal();

        let start_y = containing_block.y + layout_box.dimensions.margin.top;
        let mut y = start_y + layout_box.dimensions.padding.top + layout_box.dimensions.border.top;

        for child in &mut layout_box.children {
            if Self::is_text_only(child) {
                continue;
            }
            
            let child_position = self.get_position_type(&child.style);
            if child_position == PositionType::Absolute || child_position == PositionType::Fixed {
                continue;
            }
            
            let child_containing_block = Rect::new(
                containing_block.x + layout_box.dimensions.margin.left
                    + layout_box.dimensions.padding.left
                    + layout_box.dimensions.border.left,
                y,
                content_width,
                containing_block.height,
            );

            self.layout_box(child, &child_containing_block);

            y += child.content_rect.height
                + child.dimensions.margin.vertical();
        }

        let content_height = if layout_box.dimensions.height > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.height
                    - layout_box.dimensions.padding.vertical()
                    - layout_box.dimensions.border.vertical()
            } else {
                layout_box.dimensions.height
            }
        } else {
            let children_height = y - start_y;
            if children_height > 0.0 {
                children_height
            } else {
                0.0
            }
        };

        let outer_height = content_height
            + layout_box.dimensions.padding.vertical()
            + layout_box.dimensions.border.vertical();

        let mut x = containing_block.x;
        let mut final_y = start_y;

        if position_type == PositionType::Relative {
            if let Some(left) = layout_box.dimensions.position.left {
                x += left;
            } else if let Some(right) = layout_box.dimensions.position.right {
                x -= right;
            }
            if let Some(top) = layout_box.dimensions.position.top {
                final_y += top;
            } else if let Some(bottom) = layout_box.dimensions.position.bottom {
                final_y -= bottom;
            }
        }

        layout_box.content_rect = Rect::new(
            x,
            final_y,
            outer_width,
            outer_height,
        );
    }

    fn layout_inline(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let font_size = self.get_font_size(&layout_box.style);
        let line_height_value = self.get_line_height(&layout_box.style, font_size);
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

            line_height = line_height.max(child.content_rect.height).max(line_height_value);
            x += child.content_rect.width;
            max_width = max_width.max(x - containing_block.x);
        }

        let final_width = if max_width > 0.0 { max_width } else { 0.0 };
        let final_height = if line_height > 0.0 { line_height } else { line_height_value };

        layout_box.content_rect = Rect::new(
            containing_block.x,
            containing_block.y,
            final_width,
            final_height,
        );
    }

    fn layout_flex(&self, layout_box: &mut LayoutBox, containing_block: &Rect) {
        let flex_direction = self.get_flex_direction(&layout_box.style);
        let flex_wrap = self.get_flex_wrap(&layout_box.style);
        let justify_content = self.get_justify_content(&layout_box.style);
        let align_items = self.get_align_items(&layout_box.style);
        let box_sizing = self.get_box_sizing(&layout_box.style);

        let is_row = matches!(flex_direction, FlexDirection::Row | FlexDirection::RowReverse);
        let is_reverse = matches!(flex_direction, FlexDirection::RowReverse | FlexDirection::ColumnReverse);
        let is_wrap = matches!(flex_wrap, FlexWrap::Wrap | FlexWrap::WrapReverse);
        let is_wrap_reverse = matches!(flex_wrap, FlexWrap::WrapReverse);

        let container_width = if layout_box.dimensions.width > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.width
                    - layout_box.dimensions.padding.horizontal()
                    - layout_box.dimensions.border.horizontal()
            } else {
                layout_box.dimensions.width
            }
        } else {
            containing_block.width
        };
        let container_height = if layout_box.dimensions.height > 0.0 {
            if box_sizing == BoxSizing::BorderBox {
                layout_box.dimensions.height
                    - layout_box.dimensions.padding.vertical()
                    - layout_box.dimensions.border.vertical()
            } else {
                layout_box.dimensions.height
            }
        } else {
            containing_block.height
        };

        let content_start_x = containing_block.x
            + layout_box.dimensions.padding.left
            + layout_box.dimensions.border.left;
        let content_start_y = containing_block.y
            + layout_box.dimensions.padding.top
            + layout_box.dimensions.border.top;

        let container_main_size = if is_row { container_width } else { container_height };

        let non_text_children: Vec<usize> = layout_box.children.iter()
            .enumerate()
            .filter(|(_, c)| {
                if Self::is_text_only(c) {
                    return false;
                }
                let child_position = self.get_position_type(&c.style);
                child_position != PositionType::Absolute && child_position != PositionType::Fixed
            })
            .map(|(i, _)| i)
            .collect();

        let mut all_items: Vec<FlexItem> = Vec::new();
        for &i in &non_text_children {
            let child = &layout_box.children[i];
            let (main_size, cross_size, main_margin, cross_margin_before, cross_margin_after) = if is_row {
                let w = if child.dimensions.width > 0.0 {
                    child.dimensions.width
                } else {
                    child.content_rect.width
                };
                let h = if child.dimensions.height > 0.0 {
                    child.dimensions.height
                } else {
                    child.content_rect.height
                };
                (w, h, child.dimensions.margin.horizontal(), child.dimensions.margin.top, child.dimensions.margin.bottom)
            } else {
                let w = if child.dimensions.width > 0.0 {
                    child.dimensions.width
                } else {
                    child.content_rect.width
                };
                let h = if child.dimensions.height > 0.0 {
                    child.dimensions.height
                } else {
                    child.content_rect.height
                };
                let mm = child.dimensions.margin.vertical();
                (h, w, mm, child.dimensions.margin.left, child.dimensions.margin.right)
            };
            let flex_grow = self.get_flex_grow(&child.style);
            let flex_shrink = self.get_flex_shrink(&child.style);
            let base_size = main_size;
            all_items.push(FlexItem {
                child_idx: i,
                main_size,
                cross_size,
                main_margin,
                cross_margin_before,
                cross_margin_after,
                flex_grow,
                flex_shrink,
                base_size,
            });
        }

        if all_items.is_empty() {
            let outer_width = container_width
                + layout_box.dimensions.padding.horizontal()
                + layout_box.dimensions.border.horizontal();
            let outer_height = container_height
                + layout_box.dimensions.padding.vertical()
                + layout_box.dimensions.border.vertical();
            layout_box.content_rect = Rect::new(
                containing_block.x,
                containing_block.y,
                outer_width,
                outer_height,
            );
            return;
        }

        let mut lines: Vec<Vec<usize>> = Vec::new();
        if is_wrap {
            let mut current_line: Vec<usize> = Vec::new();
            let mut current_line_size = 0.0_f32;
            
            for (i, item) in all_items.iter().enumerate() {
                let item_total_size = item.main_size + item.main_margin;
                if !current_line.is_empty() && current_line_size + item_total_size > container_main_size {
                    lines.push(current_line);
                    current_line = Vec::new();
                    current_line_size = 0.0;
                }
                current_line.push(i);
                current_line_size += item_total_size;
            }
            if !current_line.is_empty() {
                lines.push(current_line);
            }
        } else {
            lines.push((0..all_items.len()).collect());
        }

        if is_wrap_reverse {
            lines.reverse();
        }

        let mut max_cross_in_lines: Vec<f32> = Vec::new();
        for line in &lines {
            let max_cross = line.iter()
                .map(|&i| all_items[i].cross_size + all_items[i].cross_margin_before + all_items[i].cross_margin_after)
                .fold(0.0_f32, f32::max);
            max_cross_in_lines.push(max_cross);
        }

        let total_cross_size: f32 = max_cross_in_lines.iter().sum();
        let cross_free_space = if is_row { container_height } else { container_width } - total_cross_size;
        let mut current_cross_offset = if is_wrap_reverse {
            cross_free_space
        } else {
            0.0
        };

        for (line_idx, line) in lines.iter().enumerate() {
            let line_total_base: f32 = line.iter()
                .map(|&i| all_items[i].base_size + all_items[i].main_margin)
                .sum();
            let line_free_space = container_main_size - line_total_base;
            
            let total_grow: f32 = line.iter().map(|&i| all_items[i].flex_grow).sum();
            let total_shrink: f32 = line.iter()
                .map(|&i| all_items[i].flex_shrink * all_items[i].base_size)
                .sum();
            
            for &i in line {
                if line_free_space > 0.0 && total_grow > 0.0 {
                    let extra = (line_free_space * all_items[i].flex_grow) / total_grow;
                    all_items[i].main_size = all_items[i].base_size + extra;
                } else if line_free_space < 0.0 && total_shrink > 0.0 {
                    let shrink_factor = (all_items[i].flex_shrink * all_items[i].base_size) / total_shrink;
                    let shrink_amount = (-line_free_space) * shrink_factor;
                    all_items[i].main_size = (all_items[i].base_size - shrink_amount).max(0.0);
                }
            }
            
            let line_max_cross = max_cross_in_lines[line_idx];
            let line_total_main: f32 = line.iter()
                .map(|&i| all_items[i].main_size + all_items[i].main_margin)
                .sum();
            let line_free_space_after = container_main_size - line_total_main;
            let container_cross_size = if is_row { container_height } else { container_width };

            let line_items: Vec<&FlexItem> = line.iter().map(|&i| &all_items[i]).collect();
            let (main_offsets, cross_offset_in_line) = Self::calculate_flex_positions_for_line(
                &line_items,
                line_free_space_after,
                line_max_cross,
                container_cross_size,
                justify_content,
                align_items,
                is_row,
                is_reverse,
            );

            for (item_idx, &i) in line.iter().enumerate() {
                let item = &all_items[i];
                let child = &mut layout_box.children[item.child_idx];
                
                let child_x = if is_row {
                    content_start_x + main_offsets[item_idx] + child.dimensions.margin.left
                } else {
                    content_start_x + current_cross_offset + cross_offset_in_line + item.cross_margin_before
                };
                let child_y = if is_row {
                    content_start_y + current_cross_offset + cross_offset_in_line + item.cross_margin_before
                } else {
                    content_start_y + main_offsets[item_idx] + child.dimensions.margin.top
                };

                let child_containing_block = Rect::new(
                    child_x,
                    child_y,
                    container_width,
                    container_height,
                );
                self.layout_box(child, &child_containing_block);
                
                child.content_rect.x = child_x;
                child.content_rect.y = child_y;
                
                if is_row {
                    child.content_rect.width = item.main_size;
                } else {
                    child.content_rect.height = item.main_size;
                }
                
                let child_position = self.get_position_type(&child.style);
                if child_position == PositionType::Relative {
                    if let Some(top) = child.dimensions.position.top {
                        child.content_rect.y += top;
                    } else if let Some(bottom) = child.dimensions.position.bottom {
                        child.content_rect.y -= bottom;
                    }
                    if let Some(left) = child.dimensions.position.left {
                        child.content_rect.x += left;
                    } else if let Some(right) = child.dimensions.position.right {
                        child.content_rect.x -= right;
                    }
                }
                
                if matches!(align_items, AlignItems::Stretch) {
                    if is_row && child.content_rect.height == 0.0 {
                        child.content_rect.height = line_max_cross;
                    } else if !is_row && child.content_rect.width == 0.0 {
                        child.content_rect.width = line_max_cross;
                    }
                }
            }

            if is_wrap_reverse {
                current_cross_offset -= line_max_cross;
            } else {
                current_cross_offset += line_max_cross;
            }
        }

        let outer_width = container_width
            + layout_box.dimensions.padding.horizontal()
            + layout_box.dimensions.border.horizontal();
        let outer_height = container_height
            + layout_box.dimensions.padding.vertical()
            + layout_box.dimensions.border.vertical();

        layout_box.content_rect = Rect::new(
            containing_block.x,
            containing_block.y,
            outer_width,
            outer_height,
        );
    }

    fn calculate_flex_positions_for_line(
        items: &[&FlexItem],
        free_space: f32,
        line_cross_size: f32,
        container_cross_size: f32,
        justify_content: JustifyContent,
        align_items: AlignItems,
        is_row: bool,
        is_reverse: bool,
    ) -> (Vec<f32>, f32) {
        let n = items.len();
        let mut main_offsets = Vec::with_capacity(n);

        let start_offset = match justify_content {
            JustifyContent::FlexStart => 0.0,
            JustifyContent::FlexEnd => free_space,
            JustifyContent::Center => free_space / 2.0,
            JustifyContent::SpaceBetween if n > 1 => 0.0,
            JustifyContent::SpaceAround if n > 0 => free_space / (n as f32 * 2.0),
            JustifyContent::SpaceEvenly if n > 0 => free_space / ((n + 1) as f32),
            _ => 0.0,
        };

        let gap = match justify_content {
            JustifyContent::SpaceBetween if n > 1 => free_space / ((n - 1) as f32),
            JustifyContent::SpaceAround if n > 0 => free_space / (n as f32),
            JustifyContent::SpaceEvenly if n > 0 => free_space / ((n + 1) as f32),
            _ => 0.0,
        };

        let mut current_offset = start_offset;
        for (_i, item) in items.iter().enumerate() {
            main_offsets.push(current_offset);
            
            current_offset += item.main_size + item.main_margin + gap;
        }

        if is_reverse {
            let total_main: f32 = items.iter().map(|item| item.main_size + item.main_margin).sum();
            let old_offsets = main_offsets.clone();
            for (i, offset) in main_offsets.iter_mut().enumerate() {
                *offset = total_main - old_offsets[i] - items[i].main_size - items[i].main_margin;
            }
        }

        let max_cross_size = items.iter().map(|item| item.cross_size).fold(0.0_f32, f32::max);
        let cross_offset = match align_items {
            AlignItems::FlexStart => 0.0,
            AlignItems::FlexEnd => container_cross_size - max_cross_size,
            AlignItems::Center => (container_cross_size - max_cross_size) / 2.0,
            AlignItems::Stretch | AlignItems::Baseline => 0.0,
        };

        (main_offsets, cross_offset)
    }

    fn get_flex_direction(&self, style: &ComputedStyle) -> FlexDirection {
        match style.get("flex-direction") {
            Some(value) => match value.as_str() {
                "row" => FlexDirection::Row,
                "row-reverse" => FlexDirection::RowReverse,
                "column" => FlexDirection::Column,
                "column-reverse" => FlexDirection::ColumnReverse,
                _ => FlexDirection::Row,
            },
            None => FlexDirection::Row,
        }
    }

    fn get_flex_wrap(&self, style: &ComputedStyle) -> FlexWrap {
        match style.get("flex-wrap") {
            Some(value) => match value.as_str() {
                "nowrap" => FlexWrap::Nowrap,
                "wrap" => FlexWrap::Wrap,
                "wrap-reverse" => FlexWrap::WrapReverse,
                _ => FlexWrap::Nowrap,
            },
            None => FlexWrap::Nowrap,
        }
    }

    fn get_flex_grow(&self, style: &ComputedStyle) -> f32 {
        match style.get("flex-grow") {
            Some(value) => value.parse().unwrap_or(0.0),
            None => 0.0,
        }
    }

    fn get_flex_shrink(&self, style: &ComputedStyle) -> f32 {
        match style.get("flex-shrink") {
            Some(value) => value.parse().unwrap_or(1.0),
            None => 1.0,
        }
    }

    fn get_justify_content(&self, style: &ComputedStyle) -> JustifyContent {
        match style.get("justify-content") {
            Some(value) => match value.as_str() {
                "flex-start" => JustifyContent::FlexStart,
                "flex-end" => JustifyContent::FlexEnd,
                "center" => JustifyContent::Center,
                "space-between" => JustifyContent::SpaceBetween,
                "space-around" => JustifyContent::SpaceAround,
                "space-evenly" => JustifyContent::SpaceEvenly,
                _ => JustifyContent::FlexStart,
            },
            None => JustifyContent::FlexStart,
        }
    }

    fn get_align_items(&self, style: &ComputedStyle) -> AlignItems {
        match style.get("align-items") {
            Some(value) => match value.as_str() {
                "flex-start" => AlignItems::FlexStart,
                "flex-end" => AlignItems::FlexEnd,
                "center" => AlignItems::Center,
                "stretch" => AlignItems::Stretch,
                "baseline" => AlignItems::Baseline,
                _ => AlignItems::Stretch,
            },
            None => AlignItems::Stretch,
        }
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
