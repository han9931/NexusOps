use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;

/// Simple Jinja2-style template engine.
/// Supports:
///   - {{ variable }} variable substitution
///   - {{ obj.key }} nested access via dot notation
///   - {% if condition %} ... {% endif %} conditionals
///   - {% for item in list %} ... {% endfor %} loops
pub struct TemplateEngine;

impl TemplateEngine {
    pub fn new() -> Self {
        Self
    }

    /// Render a template string with the given variable context.
    pub fn render(&self, template: &str, vars: &HashMap<String, Value>) -> Result<String, String> {
        let mut output = template.to_string();

        // Process for loops first (they may contain inner tags)
        output = self.process_for_loops(&output, vars)?;

        // Process if blocks
        output = self.process_if_blocks(&output, vars)?;

        // Process variable substitutions
        output = self.process_variables(&output, vars)?;

        Ok(output)
    }

    fn process_variables(
        &self,
        template: &str,
        vars: &HashMap<String, Value>,
    ) -> Result<String, String> {
        let re = Regex::new(r"\{\{\s*([^}]+)\s*\}\}").unwrap();
        let mut result = template.to_string();
        let mut errors = Vec::new();

        // Collect all replacements
        let mut replacements: Vec<(usize, usize, String)> = Vec::new();

        for cap in re.captures_iter(template) {
            let full_match = cap.get(0).unwrap();
            let var_expr = cap.get(1).unwrap().as_str().trim();

            let value = self.resolve_variable(var_expr, vars);
            match value {
                Ok(v) => {
                    replacements.push((full_match.start(), full_match.end(), v));
                }
                Err(e) => {
                    errors.push(e);
                }
            }
        }

        if !errors.is_empty() {
            return Err(errors.join("; "));
        }

        // Apply replacements in reverse order to preserve indices
        replacements.sort_by(|a, b| b.0.cmp(&a.0));
        let mut chars: Vec<char> = result.chars().collect();
        for (start, end, replacement) in &replacements {
            let replacement_chars: Vec<char> = replacement.chars().collect();
            chars.splice(*start..*end, replacement_chars);
        }
        result = chars.into_iter().collect();

        Ok(result)
    }

    fn resolve_variable(
        &self,
        expr: &str,
        vars: &HashMap<String, Value>,
    ) -> Result<String, String> {
        let parts: Vec<&str> = expr.split('.').collect();
        let root = parts[0];

        let mut current = vars
            .get(root)
            .ok_or_else(|| format!("Variable '{}' not found", root))?;

        for part in &parts[1..] {
            current = current
                .get(*part)
                .ok_or_else(|| format!("Cannot access '{}' in '{}'", part, expr))?;
        }

        match current {
            Value::String(s) => Ok(s.clone()),
            Value::Number(n) => Ok(n.to_string()),
            Value::Bool(b) => Ok(b.to_string()),
            Value::Null => Ok("".to_string()),
            other => Ok(serde_json::to_string(other).unwrap_or_default()),
        }
    }

    fn process_if_blocks(
        &self,
        template: &str,
        vars: &HashMap<String, Value>,
    ) -> Result<String, String> {
        let if_re = Regex::new(
            r"(?s)\{%\s*if\s+([^%]+)\s*%\}(.*?)\{%\s*endif\s*%\}",
        )
        .unwrap();
        let mut result = template.to_string();

        loop {
            let mut made_change = false;
            let new_result = if_re
                .replace_all(&result, |caps: &regex::Captures| {
                    let condition = caps.get(1).unwrap().as_str().trim();
                    let body = caps.get(2).unwrap().as_str();
                    made_change = true;

                    // Check for {% else %} within body
                    if let Some(else_pos) = body.find("{% else %}") {
                        let if_body = &body[..else_pos];
                        let else_body = &body[else_pos + "{% else %}".len()..];
                        match self.evaluate_condition(condition, vars) {
                            Ok(true) => if_body.to_string(),
                            Ok(false) => else_body.to_string(),
                            Err(_) => format!("<!-- ERROR: invalid condition '{}' -->", condition),
                        }
                    } else {
                        match self.evaluate_condition(condition, vars) {
                            Ok(true) => body.to_string(),
                            Ok(false) => String::new(),
                            Err(_) => format!("<!-- ERROR: invalid condition '{}' -->", condition),
                        }
                    }
                })
                .to_string();

            result = new_result;
            if !made_change || !if_re.is_match(&result) {
                break;
            }
        }

        Ok(result)
    }

    fn evaluate_condition(
        &self,
        condition: &str,
        vars: &HashMap<String, Value>,
    ) -> Result<bool, String> {
        // Support: var_name (truthy check), var == val, var != val
        let eq_re = Regex::new(r"^(\S+)\s*==\s*(\S+)$").unwrap();
        let neq_re = Regex::new(r"^(\S+)\s*!=\s*(\S+)$").unwrap();

        if let Some(caps) = eq_re.captures(condition) {
            let left = self.resolve_variable(caps.get(1).unwrap().as_str(), vars)?;
            let right = caps.get(2).unwrap().as_str().trim_matches('"').trim_matches('\'');
            return Ok(left == right);
        }

        if let Some(caps) = neq_re.captures(condition) {
            let left = self.resolve_variable(caps.get(1).unwrap().as_str(), vars)?;
            let right = caps.get(2).unwrap().as_str().trim_matches('"').trim_matches('\'');
            return Ok(left != right);
        }

        // Truthy check
        let val = self.resolve_variable(condition, vars)?;
        Ok(!val.is_empty() && val != "false" && val != "0" && val != "null")
    }

    fn process_for_loops(
        &self,
        template: &str,
        vars: &HashMap<String, Value>,
    ) -> Result<String, String> {
        let for_re =
            Regex::new(r"(?s)\{%\s*for\s+(\w+)\s+in\s+(\w+)\s*%\}(.*?)\{%\s*endfor\s*%\}").unwrap();
        let mut result = template.to_string();

        loop {
            let mut made_change = false;
            let new_result = for_re
                .replace_all(&result, |caps: &regex::Captures| {
                    let item_var = caps.get(1).unwrap().as_str();
                    let list_var = caps.get(2).unwrap().as_str();
                    let body = caps.get(3).unwrap().as_str();
                    made_change = true;

                    let list_val = vars.get(list_var);
                    match list_val {
                        Some(Value::Array(arr)) => {
                            let mut output = String::new();
                            for item in arr {
                                let mut local_vars = vars.clone();
                                local_vars.insert(item_var.to_string(), item.clone());
                                match self.process_variables(body, &local_vars) {
                                    Ok(rendered) => output.push_str(&rendered),
                                    Err(_) => output.push_str(&format!("<!-- ERROR rendering item -->")),
                                }
                            }
                            output
                        }
                        _ => format!("<!-- ERROR: '{}' is not iterable -->", list_var),
                    }
                })
                .to_string();

            result = new_result;
            if !made_change || !for_re.is_match(&result) {
                break;
            }
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_variable_substitution() {
        let engine = TemplateEngine::new();
        let mut vars = HashMap::new();
        vars.insert("hostname".to_string(), Value::String("router01".to_string()));

        let result = engine.render("hostname {{ hostname }}", &vars).unwrap();
        assert_eq!(result, "hostname router01");
    }

    #[test]
    fn test_if_true() {
        let engine = TemplateEngine::new();
        let mut vars = HashMap::new();
        vars.insert("domain_name".to_string(), Value::String("example.com".to_string()));

        let result = engine
            .render("{% if domain_name %}ip domain-name {{ domain_name }}{% endif %}", &vars)
            .unwrap();
        assert_eq!(result, "ip domain-name example.com");
    }

    #[test]
    fn test_if_else() {
        let engine = TemplateEngine::new();
        let mut vars = HashMap::new();
        vars.insert("enabled".to_string(), Value::String("true".to_string()));

        let result = engine
            .render("{% if enabled %}yes{% else %}no{% endif %}", &vars)
            .unwrap();
        assert_eq!(result, "yes");
    }

    #[test]
    fn test_for_loop() {
        let engine = TemplateEngine::new();
        let mut vars = HashMap::new();
        vars.insert(
            "interfaces".to_string(),
            Value::Array(vec![
                serde_json::json!({"name": "Gig0/1", "ip": "10.0.0.1"}),
                serde_json::json!({"name": "Gig0/2", "ip": "10.0.1.1"}),
            ]),
        );

        let result = engine
            .render("{% for intf in interfaces %}interface {{ intf.name }} ip {{ intf.ip }}\n{% endfor %}", &vars)
            .unwrap();
        assert!(result.contains("interface Gig0/1 ip 10.0.0.1"));
        assert!(result.contains("interface Gig0/2 ip 10.0.1.1"));
    }
}
