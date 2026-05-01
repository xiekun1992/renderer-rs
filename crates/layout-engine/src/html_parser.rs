use crate::dom::{Document, Node, NodeType};
use html5ever::parse_document;
use html5ever::tendril::TendrilSink;
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use std::collections::HashMap;
use std::ops::Deref;

pub struct HtmlParser;

impl HtmlParser {
    pub fn parse(html: &str) -> Document {
        let dom = parse_document(RcDom::default(), Default::default())
            .from_utf8()
            .read_from(&mut html.as_bytes())
            .expect("Failed to parse HTML");

        Self::convert_node(dom.document)
    }

    fn convert_node(handle: Handle) -> Node {
        let node = handle;

        match &node.data {
            NodeData::Document => {
                let mut doc = Document::document();
                for child in node.children.borrow().iter() {
                    doc.add_child(Self::convert_node(child.clone()));
                }
                doc
            }
            NodeData::Element { name, attrs, .. } => {
                let tag_name = name.local.to_string();
                let mut attributes = HashMap::new();

                for attr in attrs.borrow().iter() {
                    let key = attr.name.local.to_string();
                    let value = attr.value.to_string();
                    attributes.insert(key, value);
                }

                let mut element = Node::element(tag_name, attributes);

                for child in node.children.borrow().iter() {
                    element.add_child(Self::convert_node(child.clone()));
                }

                element
            }
            NodeData::Text { contents } => {
                let text = contents.borrow().to_string();
                if text.trim().is_empty() {
                    Node::text(String::new())
                } else {
                    Node::text(text)
                }
            }
            NodeData::Comment { contents } => {
                Node::new(NodeType::Comment(contents.deref().to_string()))
            }
            _ => Node::new(NodeType::Document),
        }
    }
}

pub fn print_dom(node: &Node, indent: usize) {
    let prefix = "  ".repeat(indent);

    match &node.node_type {
        NodeType::Document => {
            println!("{}Document", prefix);
        }
        NodeType::Element(data) => {
            let attrs: Vec<String> = data
                .attributes
                .iter()
                .map(|(k, v)| format!("{}=\"{}\"", k, v))
                .collect();
            let attrs_str = if attrs.is_empty() {
                String::new()
            } else {
                format!(" {}", attrs.join(" "))
            };
            println!("{}<{}{}>", prefix, data.tag_name, attrs_str);
        }
        NodeType::Text(text) => {
            if !text.trim().is_empty() {
                println!("{}\"{}\"", prefix, text.trim());
            }
        }
        NodeType::Comment(text) => {
            println!("{}<!-- {} -->", prefix, text);
        }
    }

    for child in &node.children {
        print_dom(child, indent + 1);
    }

    if let NodeType::Element(data) = &node.node_type {
        println!("{}</{}>", prefix, data.tag_name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_html() {
        let html = "<html><body><h1>Hello</h1></body></html>";
        let doc = HtmlParser::parse(html);

        assert!(matches!(doc.node_type, NodeType::Document));
        assert!(!doc.children.is_empty());
    }

    #[test]
    fn test_parse_with_attributes() {
        let html = r#"<div id="main" class="container"></div>"#;
        let doc = HtmlParser::parse(html);

        fn find_element<'a>(node: &'a Node, tag: &str) -> Option<&'a crate::dom::ElementData> {
            match &node.node_type {
                NodeType::Element(data) if data.tag_name == tag => Some(data),
                _ => node.children.iter().find_map(|c| find_element(c, tag)),
            }
        }

        let div = find_element(&doc, "div");
        assert!(div.is_some());

        let div = div.unwrap();
        assert_eq!(div.get_attribute("id"), Some(&"main".to_string()));
        assert_eq!(div.get_attribute("class"), Some(&"container".to_string()));
    }
}
