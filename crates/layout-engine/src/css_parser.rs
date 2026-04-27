use cssparser::{Parser, ParserInput, Rule, Stylesheet, ToCss};
use selectors::attr::AttrSelectorOperator;
use selectors::parser::{Selector, SelectorList, SelectorParseErrorKind};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct CssRule {
    pub selectors: Vec<String>,
    pub declarations: HashMap<String, String>,
}

#[derive(Debug, Clone, Default)]
pub struct CssStylesheet {
    pub rules: Vec<CssRule>,
}

impl CssStylesheet {
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    pub fn from_css(css: &str) -> Self {
        let mut stylesheet = Self::new();
        let mut input = ParserInput::new(css);
        let mut parser = Parser::new(&mut input);

        let css_stylesheet = Stylesheet::parse(
            &mut parser,
            cssparser::StyleSheetParserOptions::default(),
        );

        for rule in css_stylesheet.rules.0 {
            if let Rule::StyleRule(style_rule) = rule {
                let selectors: Vec<String> = style_rule
                    .selectors
                    .0
                    .iter()
                    .map(|s| s.to_css_string())
                    .collect();

                let mut declarations = HashMap::new();
                for declaration in style_rule.block.read_with(cssparser::ParserContext::default()).declarations() {
                    let property = declaration.property().to_string();
                    let value = declaration.value().to_css_string();
                    declarations.insert(property, value);
                }

                if !selectors.is_empty() && !declarations.is_empty() {
                    stylesheet.rules.push(CssRule {
                        selectors,
                        declarations,
                    });
                }
            }
        }

        stylesheet
    }

    pub fn find_matching_rules(&self, element: &crate::dom::ElementData) -> Vec<&CssRule> {
        self.rules
            .iter()
            .filter(|rule| self.matches_selector(rule, element))
            .collect()
    }

    fn matches_selector(&self, rule: &CssRule, element: &crate::dom::ElementData) -> bool {
        for selector in &rule.selectors {
            if self.selector_matches(selector, element) {
                return true;
            }
        }
        false
    }

    fn selector_matches(&self, selector: &str, element: &crate::dom::ElementData) -> bool {
        let selector = selector.trim();

        if selector.starts_with('#') {
            let id = &selector[1..];
            return element.id().map(|e| e == id).unwrap_or(false);
        }

        if selector.starts_with('.') {
            let class = &selector[1..];
            return element.classes().contains(&class);
        }

        if selector == element.tag_name.to_lowercase() {
            return true;
        }

        if selector.contains('.') {
            let parts: Vec<&str> = selector.split('.').collect();
            if parts.len() == 2 {
                let tag = parts[0];
                let class = parts[1];
                return element.tag_name.to_lowercase() == tag
                    && element.classes().contains(&class);
            }
        }

        if selector.contains('#') {
            let parts: Vec<&str> = selector.split('#').collect();
            if parts.len() == 2 {
                let tag = parts[0];
                let id = parts[1];
                return element.tag_name.to_lowercase() == tag
                    && element.id().map(|e| e == id).unwrap_or(false);
            }
        }

        false
    }
}

#[derive(Debug, Clone, Default)]
pub struct ComputedStyle {
    pub properties: HashMap<String, String>,
}

impl ComputedStyle {
    pub fn new() -> Self {
        Self {
            properties: HashMap::new(),
        }
    }

    pub fn get(&self, property: &str) -> Option<&String> {
        self.properties.get(property)
    }

    pub fn insert(&mut self, property: String, value: String) {
        self.properties.insert(property, value);
    }

    pub fn merge(&mut self, other: &HashMap<String, String>) {
        for (key, value) in other {
            self.properties.entry(key.clone()).or_insert_with(|| value.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_css() {
        let css = r#"
            body {
                background-color: white;
                margin: 0;
            }
        "#;

        let stylesheet = CssStylesheet::from_css(css);
        assert_eq!(stylesheet.rules.len(), 1);

        let rule = &stylesheet.rules[0];
        assert!(rule.selectors.contains(&"body".to_string()));
        assert_eq!(rule.declarations.get("background-color"), Some(&"white".to_string()));
    }

    #[test]
    fn test_parse_multiple_rules() {
        let css = r#"
            div {
                display: block;
            }
            .container {
                width: 100%;
            }
            #main {
                color: red;
            }
        "#;

        let stylesheet = CssStylesheet::from_css(css);
        assert_eq!(stylesheet.rules.len(), 3);
    }
}
