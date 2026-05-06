use cssparser::{Parser, ParserInput};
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

        let mut current_selectors: Vec<String> = Vec::new();
        let mut current_declarations: HashMap<String, String> = HashMap::new();
        let mut in_rule = false;

        while let Ok(token) = parser.next_including_whitespace_and_comments() {
            match token {
                cssparser::Token::Ident(ident) => {
                    if !in_rule {
                        current_selectors.push(ident.to_string());
                    }
                }
                cssparser::Token::Colon => {
                    // Start of declaration value
                }
                cssparser::Token::Semicolon => {
                    // End of declaration
                }
                cssparser::Token::CurlyBracketBlock => {
                    if !in_rule && !current_selectors.is_empty() {
                        in_rule = true;
                        current_declarations.clear();
                    }
                }
                cssparser::Token::CloseCurlyBracket => {
                    if in_rule {
                        in_rule = false;
                        if !current_selectors.is_empty() && !current_declarations.is_empty() {
                            stylesheet.rules.push(CssRule {
                                selectors: current_selectors.clone(),
                                declarations: current_declarations.clone(),
                            });
                        }
                        current_selectors.clear();
                        current_declarations.clear();
                    }
                }
                _ => {}
            }
        }

        let mut result = Self::new();
        let mut current_pos = 0;
        let css_chars: Vec<char> = css.chars().collect();

        while current_pos < css_chars.len() {
            if let Some(rule_start) = Self::find_rule_start(&css_chars, current_pos) {
                if let Some(rule_end) = Self::find_rule_end(&css_chars, rule_start) {
                    let selector_text: String = css_chars[current_pos..rule_start]
                        .iter()
                        .collect();
                    let selectors: Vec<String> = selector_text
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();

                    let body: String = css_chars[rule_start + 1..rule_end]
                        .iter()
                        .collect();
                    let declarations = Self::parse_declarations(&body);

                    if !selectors.is_empty() && !declarations.is_empty() {
                        result.rules.push(CssRule {
                            selectors,
                            declarations,
                        });
                    }

                    current_pos = rule_end + 1;
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        result
    }

    fn find_rule_start(chars: &[char], start: usize) -> Option<usize> {
        for i in start..chars.len() {
            if chars[i] == '{' {
                return Some(i);
            }
        }
        None
    }

    fn find_rule_end(chars: &[char], start: usize) -> Option<usize> {
        let mut depth = 0;
        for i in start..chars.len() {
            if chars[i] == '{' {
                depth += 1;
            } else if chars[i] == '}' {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
        }
        None
    }

    fn parse_declarations(body: &str) -> HashMap<String, String> {
        let mut declarations = HashMap::new();

        for declaration in body.split(';') {
            let declaration = declaration.trim();
            if declaration.is_empty() {
                continue;
            }

            if let Some(colon_pos) = declaration.find(':') {
                let property = declaration[..colon_pos].trim().to_string();
                let value = declaration[colon_pos + 1..].trim().to_string();

                if !property.is_empty() && !value.is_empty() {
                    declarations.insert(property, value);
                }
            }
        }

        declarations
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

        if selector == "*" {
            return true;
        }

        if selector.contains('>') {
            let parts: Vec<&str> = selector.split('>').collect();
            if parts.len() >= 2 {
                let parent_selector = parts[0].trim();
                let child_selector = parts[1].trim();

                if !self.simple_selector_matches(child_selector, element) {
                    return false;
                }

                if let Some(parent) = &element.parent {
                    return self.simple_selector_matches(parent_selector, parent);
                }
                return false;
            }
        }

        if selector.contains('+') {
            let parts: Vec<&str> = selector.split('+').collect();
            if parts.len() >= 2 {
                let sibling_selector = parts[0].trim();
                let target_selector = parts[1].trim();

                if !self.simple_selector_matches(target_selector, element) {
                    return false;
                }

                if let Some(prev_sibling) = &element.previous_sibling_element {
                    return self.simple_selector_matches(sibling_selector, prev_sibling);
                }
                return false;
            }
        }

        if selector.contains('~') {
            let parts: Vec<&str> = selector.split('~').collect();
            if parts.len() >= 2 {
                let sibling_selector = parts[0].trim();
                let target_selector = parts[1].trim();

                if !self.simple_selector_matches(target_selector, element) {
                    return false;
                }

                for sibling in &element.previous_siblings {
                    if self.simple_selector_matches(sibling_selector, sibling) {
                        return true;
                    }
                }
                return false;
            }
        }

        if selector.contains('[') && selector.contains(']') {
            if let Some(attr_start) = selector.find('[') {
                if let Some(attr_end) = selector.find(']') {
                    let base_selector = selector[..attr_start].trim();
                    let attr_selector = &selector[attr_start + 1..attr_end];

                    if !base_selector.is_empty() && !self.simple_selector_matches(base_selector, element) {
                        return false;
                    }

                    return self.attribute_selector_matches(attr_selector, element);
                }
            }
        }

        if selector.starts_with(":not(") && selector.ends_with(')') {
            let inner_selector = &selector[5..selector.len() - 1];
            return !self.selector_matches(inner_selector, element);
        }

        if selector.contains(' ') {
            let parts: Vec<&str> = selector.split_whitespace().collect();
            if parts.len() >= 2 {
                let last_part = parts.last().unwrap();
                if !self.simple_selector_matches(last_part, element) {
                    return false;
                }
                return true;
            }
        }

        self.simple_selector_matches(selector, element)
    }

    fn simple_selector_matches(&self, selector: &str, element: &crate::dom::ElementData) -> bool {
        let selector = selector.trim();

        if selector == "*" {
            return true;
        }

        if let Some(id) = selector.strip_prefix('#') {
            return element.id().map(|e| e == id).unwrap_or(false);
        }

        if let Some(class) = selector.strip_prefix('.') {
            return element.classes().contains(&class);
        }

        if selector.to_lowercase() == element.tag_name.to_lowercase() {
            return true;
        }

        if selector.contains('.') {
            let parts: Vec<&str> = selector.split('.').collect();
            if parts.len() == 2 {
                let tag = parts[0];
                let class = parts[1];
                return element.tag_name.to_lowercase() == tag.to_lowercase()
                    && element.classes().contains(&class);
            }
        }

        if selector.contains('#') {
            let parts: Vec<&str> = selector.split('#').collect();
            if parts.len() == 2 {
                let tag = parts[0];
                let id = parts[1];
                return element.tag_name.to_lowercase() == tag.to_lowercase()
                    && element.id().map(|e| e == id).unwrap_or(false);
            }
        }

        false
    }

    fn attribute_selector_matches(&self, attr_selector: &str, element: &crate::dom::ElementData) -> bool {
        let attr_selector = attr_selector.trim();

        if attr_selector.contains('=') {
            if let Some(eq_pos) = attr_selector.find('=') {
                let attr_name = attr_selector[..eq_pos].trim();
                let mut attr_value = attr_selector[eq_pos + 1..].trim();

                let _exact_match = !attr_value.starts_with('~')
                    && !attr_value.starts_with('^')
                    && !attr_value.starts_with('$')
                    && !attr_value.starts_with('*');

                if attr_value.starts_with('~') || attr_value.starts_with('^')
                    || attr_value.starts_with('$') || attr_value.starts_with('*') {
                    let operator = &attr_value[..1];
                    attr_value = &attr_value[1..];

                    if let Some(value) = element.attributes.get(attr_name) {
                        match operator {
                            "~" => {
                                return value.split_whitespace().any(|v| v == attr_value);
                            }
                            "^" => {
                                return value.starts_with(attr_value);
                            }
                            "$" => {
                                return value.ends_with(attr_value);
                            }
                            "*" => {
                                return value.contains(attr_value);
                            }
                            _ => {}
                        }
                    }
                } else {
                    if let Some(value) = element.attributes.get(attr_name) {
                        return value == attr_value;
                    }
                }

                return false;
            }
        } else {
            return element.attributes.contains_key(attr_selector);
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
            self.properties.insert(key.clone(), value.clone());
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
