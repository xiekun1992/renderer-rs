use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct BoundingBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl BoundingBox {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    pub fn from_rect(rect: &crate::layout::Rect) -> Self {
        Self::new(rect.x, rect.y, rect.width, rect.height)
    }

    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    pub fn center_x(&self) -> f32 {
        self.x + self.width / 2.0
    }

    pub fn center_y(&self) -> f32 {
        self.y + self.height / 2.0
    }

    pub fn area(&self) -> f32 {
        self.width * self.height
    }

    pub fn contains(&self, other: &BoundingBox) -> bool {
        other.x >= self.x
            && other.y >= self.y
            && other.right() <= self.right()
            && other.bottom() <= self.bottom()
    }

    pub fn intersects(&self, other: &BoundingBox) -> bool {
        self.x < other.right()
            && self.right() > other.x
            && self.y < other.bottom()
            && self.bottom() > other.y
    }

    pub fn difference(&self, other: &BoundingBox) -> BoundingBoxDifference {
        BoundingBoxDifference {
            x_diff: (self.x - other.x).abs(),
            y_diff: (self.y - other.y).abs(),
            width_diff: (self.width - other.width).abs(),
            height_diff: (self.height - other.height).abs(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BoundingBoxDifference {
    pub x_diff: f32,
    pub y_diff: f32,
    pub width_diff: f32,
    pub height_diff: f32,
}

impl BoundingBoxDifference {
    pub fn max_diff(&self) -> f32 {
        self.x_diff.max(self.y_diff).max(self.width_diff).max(self.height_diff)
    }

    pub fn is_within_tolerance(&self, tolerance: f32) -> bool {
        self.x_diff <= tolerance
            && self.y_diff <= tolerance
            && self.width_diff <= tolerance
            && self.height_diff <= tolerance
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementLayout {
    pub tag_name: String,
    pub id: Option<String>,
    pub classes: Vec<String>,
    pub bounding_box: BoundingBox,
    pub children: Vec<ElementLayout>,
}

impl ElementLayout {
    pub fn new(
        tag_name: String,
        id: Option<String>,
        classes: Vec<String>,
        bounding_box: BoundingBox,
    ) -> Self {
        Self {
            tag_name,
            id,
            classes,
            bounding_box,
            children: Vec::new(),
        }
    }

    pub fn from_layout_box(layout_box: &crate::layout::LayoutBox) -> Self {
        let tag_name = match &layout_box.box_type {
            crate::layout::BoxType::BlockNode(elem) 
            | crate::layout::BoxType::InlineNode(elem) => elem.tag_name.clone(),
            crate::layout::BoxType::AnonymousBlock { .. } => "text".to_string(),
        };

        let id = match &layout_box.box_type {
            crate::layout::BoxType::BlockNode(elem) 
            | crate::layout::BoxType::InlineNode(elem) => elem.id().cloned(),
            _ => None,
        };

        let classes = match &layout_box.box_type {
            crate::layout::BoxType::BlockNode(elem) 
            | crate::layout::BoxType::InlineNode(elem) => {
                elem.classes().into_iter().map(|s| s.to_string()).collect()
            }
            _ => Vec::new(),
        };

        let transformed_rect = layout_box.dimensions.transform.apply_to_rect(&layout_box.content_rect);
        let bounding_box = BoundingBox::new(
            transformed_rect.x,
            transformed_rect.y,
            layout_box.content_rect.width,
            layout_box.content_rect.height,
        );

        let children: Vec<ElementLayout> = layout_box
            .children
            .iter()
            .map(Self::from_layout_box)
            .collect();

        Self {
            tag_name,
            id,
            classes,
            bounding_box,
            children,
        }
    }

    pub fn find_by_tag(&self, tag: &str) -> Vec<&ElementLayout> {
        let mut result = Vec::new();
        self.find_by_tag_recursive(tag, &mut result);
        result
    }

    fn find_by_tag_recursive<'a>(&'a self, tag: &str, result: &mut Vec<&'a ElementLayout>) {
        if self.tag_name.eq_ignore_ascii_case(tag) {
            result.push(self);
        }
        for child in &self.children {
            child.find_by_tag_recursive(tag, result);
        }
    }

    pub fn find_by_id(&self, id: &str) -> Option<&ElementLayout> {
        if self.id.as_deref() == Some(id) {
            return Some(self);
        }
        self.children.iter().find_map(|c| c.find_by_id(id))
    }

    pub fn find_by_class(&self, class: &str) -> Vec<&ElementLayout> {
        let mut result = Vec::new();
        self.find_by_class_recursive(class, &mut result);
        result
    }

    fn find_by_class_recursive<'a>(&'a self, class: &str, result: &mut Vec<&'a ElementLayout>) {
        if self.classes.iter().any(|c| c == class) {
            result.push(self);
        }
        for child in &self.children {
            child.find_by_class_recursive(class, result);
        }
    }
}

#[derive(Debug)]
pub struct LayoutComparison {
    pub matches: bool,
    pub differences: Vec<LayoutDifference>,
}

#[derive(Debug)]
pub struct LayoutDifference {
    pub selector: String,
    pub expected: BoundingBox,
    pub actual: BoundingBox,
    pub difference: BoundingBoxDifference,
}

impl LayoutComparison {
    pub fn compare(
        expected: &ElementLayout,
        actual: &ElementLayout,
        tolerance: f32,
    ) -> Self {
        let mut differences = Vec::new();
        Self::compare_recursive(expected, actual, tolerance, &mut differences, String::new());

        LayoutComparison {
            matches: differences.is_empty(),
            differences,
        }
    }

    fn compare_recursive(
        expected: &ElementLayout,
        actual: &ElementLayout,
        tolerance: f32,
        differences: &mut Vec<LayoutDifference>,
        path: String,
    ) {
        let selector = if let Some(id) = &expected.id {
            format!("{}#{}", expected.tag_name, id)
        } else if !expected.classes.is_empty() {
            format!("{}.{}", expected.tag_name, expected.classes.join("."))
        } else {
            expected.tag_name.clone()
        };

        let current_path = if path.is_empty() {
            selector.clone()
        } else {
            format!("{} > {}", path, selector)
        };

        let diff = expected.bounding_box.difference(&actual.bounding_box);
        if !diff.is_within_tolerance(tolerance) {
            differences.push(LayoutDifference {
                selector: current_path.clone(),
                expected: expected.bounding_box,
                actual: actual.bounding_box,
                difference: diff,
            });
        }

        for (i, expected_child) in expected.children.iter().enumerate() {
            if i < actual.children.len() {
                Self::compare_recursive(
                    expected_child,
                    &actual.children[i],
                    tolerance,
                    differences,
                    current_path.clone(),
                );
            }
        }
    }
}

pub fn print_element_layout(layout: &ElementLayout, indent: usize) {
    print_element_layout_internal(layout, indent, true);
}

fn print_element_layout_internal(layout: &ElementLayout, indent: usize, is_root: bool) {
    let has_valid_bbox = layout.bounding_box.width > 0.0 || layout.bounding_box.height > 0.0;
    
    if !is_root && !has_valid_bbox {
        return;
    }
    
    let prefix = "  ".repeat(indent);
    let id_str = layout
        .id
        .as_ref()
        .map(|id| format!("#{}", id))
        .unwrap_or_default();
    let class_str = if layout.classes.is_empty() {
        String::new()
    } else {
        format!(".{}", layout.classes.join("."))
    };

    let bb = &layout.bounding_box;
    println!(
        "{}{}{}{}: ({:.1}, {:.1}) {:.1}x{:.1}",
        prefix, layout.tag_name, id_str, class_str, bb.x, bb.y, bb.width, bb.height
    );

    for child in &layout.children {
        print_element_layout_internal(child, indent + 1, false);
    }
}
