use regex::Regex;

#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub is_valid: bool,
    pub error: Option<String>,
    pub reason: Option<String>,
}

impl ValidationResult {
    pub fn valid() -> Self {
        Self { is_valid: true, error: None, reason: None }
    }

    pub fn invalid(error: &str, reason: &str) -> Self {
        Self { is_valid: false, error: Some(error.to_string()), reason: Some(reason.to_string()) }
    }
}

/// Validates that a name conforms to rules similar to Claude API requirements.
/// Pattern: ^[a-zA-Z0-9_.-]{1,64}$
pub fn validate_name(name: &str) -> ValidationResult {
    if name.is_empty() {
        return ValidationResult::invalid("Name cannot be empty", "name cannot be empty");
    }

    if name.len() > 64 {
        return ValidationResult::invalid(
            &format!("Name '{}' is {} characters long, maximum allowed is 64", name, name.len()),
            &format!("name is {} characters long, maximum allowed is 64", name.len()),
        );
    }

    let re = Regex::new(r"^[a-zA-Z0-9_.-]+$").expect("invalid regex");
    if !re.is_match(name) {
        return ValidationResult::invalid(
            &format!("Name '{}' contains invalid characters. Only alphanumeric characters, underscores, dots, and hyphens are allowed", name),
            "name contains invalid characters. Only alphanumeric characters, underscores, dots, and hyphens are allowed",
        );
    }

    ValidationResult::valid()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_name_empty() {
        let r = validate_name("");
        assert!(!r.is_valid);
        assert_eq!(r.error.unwrap(), "Name cannot be empty");
    }

    #[test]
    fn test_validate_name_length() {
        let long = "a".repeat(65);
        let r = validate_name(&long);
        assert!(!r.is_valid);
    }

    #[test]
    fn test_validate_name_invalid_chars() {
        let r = validate_name("foo$bar");
        assert!(!r.is_valid);
    }

    #[test]
    fn test_validate_name_valid() {
        let r = validate_name("foo-bar_123.V1");
        assert!(r.is_valid);
    }
}
