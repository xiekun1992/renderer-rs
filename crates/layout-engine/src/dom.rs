use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum NodeType {
    Document,
    Element(ElementData),
    Text(String),
    Comment(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ElementData {
    pub tag_name: String,
    pub attributes: HashMap<String, String>,
    pub parent: Option<std::sync::Arc<ElementData>>,
    pub previous_sibling_element: Option<std::sync::Arc<ElementData>>,
    pub previous_siblings: Vec<std::sync::Arc<ElementData>>,
}

impl ElementData {
    pub fn new(tag_name: String, attributes: HashMap<String, String>) -> Self {
        Self {
            tag_name,
            attributes,
            parent: None,
            previous_sibling_element: None,
            previous_siblings: Vec::new(),
        }
    }

    pub fn get_attribute(&self, name: &str) -> Option<&String> {
        self.attributes.get(name)
    }

    pub fn id(&self) -> Option<&String> {
        self.get_attribute("id")
    }

    pub fn classes(&self) -> Vec<&str> {
        match self.get_attribute("class") {
            Some(class_list) => class_list.split_whitespace().collect(),
            None => Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Node {
    pub node_type: NodeType,
    pub children: Vec<Node>,
}

impl Node {
    pub fn new(node_type: NodeType) -> Self {
        Self {
            node_type,
            children: Vec::new(),
        }
    }

    pub fn element(tag_name: String, attributes: HashMap<String, String>) -> Self {
        Self::new(NodeType::Element(ElementData::new(tag_name, attributes)))
    }

    pub fn text(content: String) -> Self {
        Self::new(NodeType::Text(content))
    }

    pub fn document() -> Self {
        Self::new(NodeType::Document)
    }

    pub fn add_child(&mut self, child: Node) {
        self.children.push(child);
    }

    pub fn is_element(&self) -> bool {
        matches!(self.node_type, NodeType::Element(_))
    }

    pub fn is_text(&self) -> bool {
        matches!(self.node_type, NodeType::Text(_))
    }

    pub fn as_element(&self) -> Option<&ElementData> {
        match &self.node_type {
            NodeType::Element(data) => Some(data),
            _ => None,
        }
    }

    pub fn text_content(&self) -> String {
        match &self.node_type {
            NodeType::Text(text) => text.clone(),
            NodeType::Element(_) => {
                self.children.iter().map(|c| c.text_content()).collect()
            }
            _ => String::new(),
        }
    }
}

pub type Document = Node;
