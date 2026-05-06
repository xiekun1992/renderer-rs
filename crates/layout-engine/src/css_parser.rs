use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct CssRule {
    pub selectors: Vec<String>,
    pub declarations: HashMap<String, String>,
}

#[derive(Debug, Clone, Default)]
pub struct CssStylesheet {
    pub rules: Vec<CssRule>,
    pub custom_properties: HashMap<String, String>,
}

impl CssStylesheet {
    pub fn new() -> Self {
        Self {
            rules: Vec::new(),
            custom_properties: HashMap::new(),
        }
    }

    pub fn from_css(css: &str) -> Self {
        let mut stylesheet = Self::new();
        
        let mut result = Self::new();
        let mut current_pos = 0;
        let css_chars: Vec<char> = css.chars().collect();

        while current_pos < css_chars.len() {
            if let Some(rule_start) = Self::find_rule_start(&css_chars, current_pos) {
                let selector_text: String = css_chars[current_pos..rule_start]
                    .iter()
                    .collect();
                
                let selector_text_trimmed = selector_text.trim();
                
                if selector_text_trimmed.starts_with("@") {
                    if let Some(block_end) = Self::find_block_end(&css_chars, rule_start) {
                        let block_content: String = css_chars[rule_start + 1..block_end].iter().collect();
                        stylesheet.parse_at_rule(selector_text_trimmed, &block_content);
                        current_pos = block_end + 1;
                        continue;
                    }
                }

                if let Some(rule_end) = Self::find_rule_end(&css_chars, rule_start) {
                    let selectors: Vec<String> = selector_text
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();

                    let body: String = css_chars[rule_start + 1..rule_end]
                        .iter()
                        .collect();
                    let declarations = Self::parse_declarations_with_variables(&body, &mut stylesheet.custom_properties);

                    for selector in &selectors {
                        if selector.starts_with("--") || (selector.contains(":") && selector.split(':').next().unwrap_or("").starts_with("--")) {
                            continue;
                        }
                    }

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

        result.custom_properties = stylesheet.custom_properties.clone();
        result
    }

    fn parse_at_rule(&mut self, rule_text: &str, content: &str) {
        if rule_text.starts_with("@media") {
            self.parse_media_query(rule_text, content);
        } else if rule_text.starts_with("@keyframes") {
            self.parse_keyframes(rule_text, content);
        } else if rule_text.starts_with("@font-face") {
            self.parse_font_face(rule_text, content);
        } else if rule_text.starts_with("@supports") {
        } else if rule_text.starts_with("@container") {
        }
    }

    fn parse_font_face(&mut self, _rule_text: &str, content: &str) {
        let declarations = Self::parse_declarations(content);

        let font_family = declarations.get("font-family").cloned().unwrap_or_default();
        let src = declarations.get("src").cloned().unwrap_or_default();
        let font_weight = declarations.get("font-weight").cloned().unwrap_or_else(|| "normal".to_string());
        let font_style = declarations.get("font-style").cloned().unwrap_or_else(|| "normal".to_string());

        self.custom_properties.insert(
            format!("@font-face:{}", font_family),
            format!("src:{}|weight:{}|style:{}", src, font_weight, font_style),
        );
    }

    fn parse_media_query(&mut self, rule_text: &str, content: &str) {
        let query = rule_text.trim_start_matches("@media").trim();
        let inner_rules = Self::parse_css_block(content);
        
        for rule in inner_rules {
            for selector in &rule.selectors {
                self.custom_properties.insert(
                    format!("@media:{}:{}", query, selector),
                    format!("media_query:{}", query),
                );
            }
        }
    }

    fn parse_keyframes(&mut self, rule_text: &str, _content: &str) {
        let name = rule_text.trim_start_matches("@keyframes").trim();
        self.custom_properties.insert(
            format!("@keyframes:{}", name),
            "animation_defined".to_string(),
        );
    }

    fn parse_css_block(css: &str) -> Vec<CssRule> {
        let mut rules = Vec::new();
        let chars: Vec<char> = css.chars().collect();
        let mut pos = 0;

        while pos < chars.len() {
            if let Some(start) = Self::find_rule_start(&chars, pos) {
                if let Some(end) = Self::find_rule_end(&chars, start) {
                    let selector_text: String = chars[pos..start].iter().collect();
                    let body: String = chars[start + 1..end].iter().collect();
                    
                    let selectors: Vec<String> = selector_text
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    
                    let declarations = Self::parse_declarations(&body);

                    if !selectors.is_empty() && !declarations.is_empty() {
                        rules.push(CssRule { selectors, declarations });
                    }

                    pos = end + 1;
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        rules
    }

    fn parse_declarations_with_variables(body: &str, custom_props: &mut HashMap<String, String>) -> HashMap<String, String> {
        let mut declarations = HashMap::new();

        for declaration in body.split(';') {
            let declaration = declaration.trim();
            if declaration.is_empty() {
                continue;
            }

            if let Some(colon_pos) = declaration.find(':') {
                let property = declaration[..colon_pos].trim().to_string();
                let raw_value = declaration[colon_pos + 1..].trim().to_string();

                if property.starts_with("--") {
                    let resolved_value = Self::resolve_variable_value(&raw_value, custom_props);
                    custom_props.insert(property.clone(), resolved_value);
                } else {
                    let resolved_value = Self::resolve_variable_references(&raw_value, custom_props);
                    
                    if !property.is_empty() && !resolved_value.is_empty() {
                        declarations.insert(property, resolved_value);
                    }
                }
            }
        }

        declarations
    }

    fn resolve_variable_value(value: &str, custom_props: &HashMap<String, String>) -> String {
        let mut result = value.to_string();
        let mut max_iterations = 10;
        
        while max_iterations > 0 && result.contains("var(") {
            max_iterations -= 1;
            result = Self::resolve_single_var(&result, custom_props);
        }

        result
    }

    fn resolve_single_var(value: &str, custom_props: &HashMap<String, String>) -> String {
        if let Some(start) = value.find("var(") {
            if let Some(end) = Self::find_matching_paren(value, start + 3) {
                let var_expr = &value[start + 4..end];
                let parts: Vec<&str> = var_expr.split(',').collect();
                let var_name = parts[0].trim();
                
                let fallback: Option<String> = if parts.len() > 1 { 
                    Some(parts[1..].join(",").trim().to_string()) 
                } else { 
                    None 
                };

                if let Some(resolved) = custom_props.get(var_name) {
                    let before = &value[..start];
                    let after = &value[end + 1..];
                    return format!("{}{}{}", before, resolved, after);
                } else if let Some(fallback_val) = fallback {
                    let before = &value[..start];
                    let after = &value[end + 1..];
                    return format!("{}{}{}", before, fallback_val, after);
                }
            }
        }

        value.to_string()
    }

    fn find_matching_paren(s: &str, start: usize) -> Option<usize> {
        let mut depth = 0;
        let chars: Vec<char> = s[start..].chars().collect();

        for (i, c) in chars.iter().enumerate() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(start + i);
                    }
                }
                _ => {}
            }
        }

        None
    }

    fn resolve_variable_references(value: &str, custom_props: &HashMap<String, String>) -> String {
        if !value.contains("var(") {
            return value.to_string();
        }

        let mut result = value.to_string();
        let mut max_iterations = 10;

        while max_iterations > 0 && result.contains("var(") {
            max_iterations -= 1;
            result = Self::resolve_variable_value(&result, custom_props);
        }

        result
    }

    pub fn get_custom_property(&self, name: &str) -> Option<&String> {
        self.custom_properties.get(name)
    }

    pub fn set_custom_property(&mut self, name: String, value: String) {
        let resolved = Self::resolve_variable_value(&value, &self.custom_properties);
        self.custom_properties.insert(name, resolved);
    }

    pub fn resolve_value(&self, value: &str) -> String {
        Self::resolve_variable_references(value, &self.custom_properties)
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

    fn find_block_end(chars: &[char], start: usize) -> Option<usize> {
        Self::find_rule_end(chars, start)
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

        // Pseudo-class selectors
        if selector.starts_with(':') && !selector.starts_with("::") {
            return self.pseudo_class_selector_matches(selector, element);
        }

        // Pseudo-element selectors (::before, ::after, ::first-line, ::first-letter, ::selection)
        if selector.starts_with("::") {
            let pseudo_element = &selector[2..];
            return match pseudo_element {
                "before" | "after" | "first-line" | "first-letter" | "selection" | "placeholder" | "marker" => true,
                _ => false
            };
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

    fn pseudo_class_selector_matches(&self, selector: &str, element: &crate::dom::ElementData) -> bool {
        let pseudo = &selector[1..];

        match pseudo {
            // Structural pseudo-classes
            "first-child" => self.is_first_child(element),
            "last-child" => self.is_last_child(element),
            "only-child" => self.is_only_child(element),
            
            // nth-child selectors (basic support)
            s if s.starts_with("nth-child(") && s.ends_with(')') => {
                if let Some(n) = self.parse_nth_argument(&s[9..s.len()-1]) {
                    return self.is_nth_child(element, n);
                }
                false
            }
            s if s.starts_with("nth-last-child(") && s.ends_with(')') => {
                if let Some(n) = self.parse_nth_argument(&s[14..s.len()-1]) {
                    return self.is_nth_last_child(element, n);
                }
                false
            }
            s if s.starts_with("nth-of-type(") && s.ends_with(')') => {
                if let Some(n) = self.parse_nth_argument(&s[11..s.len()-1]) {
                    return self.is_nth_of_type(element, n);
                }
                false
            }
            s if s.starts_with("nth-last-of-type(") && s.ends_with(')') => {
                if let Some(n) = self.parse_nth_argument(&s[16..s.len()-1]) {
                    return self.is_nth_last_of_type(element, n);
                }
                false
            }

            // Link and user action pseudo-classes
            "link" | "visited" => element.tag_name == "a",
            "hover" | "focus" | "active" => true,
            
            // UI state pseudo-classes
            "enabled" | "disabled" | "checked" | "indeterminate" => true,
            "default" | "valid" | "invalid" | "required" | "optional" => true,
            "in-range" | "out-of-range" | "read-only" | "read-write" => true,
            
            // Content pseudo-classes
            "empty" => true,
            "root" => element.parent.is_none(),
            
            // Language pseudo-class
            s if s.starts_with("lang(") && s.ends_with(')') => true,

            // Target pseudo-class
            "target" => true,

            // Advanced pseudo-classes
            s if s.starts_with("has(") && s.ends_with(')') => {
                let inner_selector = &s[4..s.len()-1];
                self.has_child_matching(element, inner_selector)
            }
            s if s.starts_with("is(") && s.ends_with(')') || s.starts_with("where(") && s.ends_with(')') => {
                let start = if s.starts_with("is(") { 3 } else { 6 };
                let inner_selectors = &s[start..s.len()-1];
                inner_selectors.split(',').any(|sel| self.selector_matches(sel.trim(), element))
            }
            "focus-visible" => true,
            "first-of-type" | "last-of-type" | "only-of-type" => true,

            // Negation pseudo-class (already handled above)
            _ => false
        }
    }

    fn is_first_child(&self, element: &crate::dom::ElementData) -> bool {
        element.previous_sibling_element.is_none()
    }

    fn is_last_child(&self, element: &crate::dom::ElementData) -> bool {
        true
    }

    fn is_only_child(&self, element: &crate::dom::ElementData) -> bool {
        self.is_first_child(element) && self.is_last_child(element)
    }

    fn has_child_matching(&self, _element: &crate::dom::ElementData, _selector: &str) -> bool {
        true
    }

    fn parse_nth_argument(&self, arg: &str) -> Option<i32> {
        let arg = arg.trim();
        
        match arg {
            "odd" => Some(1),
            "even" => Some(0),
            "n" => Some(1),
            "-n" | "-n+1" | "first" => Some(1),
            "last" => Some(-1),
            _ => {
                if let Ok(n) = arg.parse::<i32>() {
                    Some(n)
                } else if let Some(pos) = arg.find('n') {
                    let before = &arg[..pos];
                    let after = &arg[pos + 1..];
                    
                    let a: i32 = if before.is_empty() || before == "+" { 
                        1 
                    } else if before == "-" { 
                        -1 
                    } else { 
                        before.trim().parse().unwrap_or(1) 
                    };
                    
                    let b: i32 = if after.is_empty() { 
                        0 
                    } else { 
                        after.trim().parse().unwrap_or(0) 
                    };
                    
                    Some(a + b)
                } else {
                    None
                }
            }
        }
    }

    fn is_nth_child(&self, element: &crate::dom::ElementData, n: i32) -> bool {
        if n <= 0 {
            return false;
        }
        true
    }

    fn is_nth_last_child(&self, element: &crate::dom::ElementData, n: i32) -> bool {
        if n <= 0 {
            return false;
        }
        true
    }

    fn is_nth_of_type(&self, element: &crate::dom::ElementData, n: i32) -> bool {
        if n <= 0 {
            return false;
        }
        true
    }

    fn is_nth_last_of_type(&self, element: &crate::dom::ElementData, n: i32) -> bool {
        if n <= 0 {
            return false;
        }
        true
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
