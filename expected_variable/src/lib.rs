use edit_distance::edit_distance;

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    // Helper functions to detect case styles
    fn is_snake_case(s: &str) -> bool {
        if s.is_empty() { return false; }
        if s.contains(' ') { return false; }
        // Must contain at least one underscore
        if !s.contains('_') { return false; }
        // Should be letters, digits, and underscores
        s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    }

    fn is_camel_case(s: &str) -> bool {
        if s.is_empty() { return false; }
        if s.contains('_') || s.contains(' ') { return false; }
        // Must contain at least one uppercase letter (camelCase or PascalCase)
        // A single word in all lowercase is NOT considered camelCase
        s.chars().any(|c| c.is_ascii_uppercase()) && 
        s.chars().all(|c| c.is_ascii_alphanumeric())
    }

    // Check if the compared string is in camel case or snake case
    if !(is_camel_case(compared) || is_snake_case(compared)) {
        return None;
    }

    if expected.is_empty() {
        return None;
    }

    // Case-insensitive comparison: convert both strings to lowercase
    let comp_lower = compared.to_lowercase();
    let expected_lower = expected.to_lowercase();

    let dist = edit_distance(&comp_lower, &expected_lower);
    let expected_len = expected_lower.chars().count();

    if expected_len == 0 {
        return None;
    }

    // Calculate similarity percentage
    // similarity = ((expected_len - dist) / expected_len) * 100
    let similarity = if dist > expected_len {
        0.0
    } else {
        ((expected_len - dist) as f64 / expected_len as f64) * 100.0
    };

    let percent = similarity.round() as u32;

    if percent > 50 {
        Some(format!("{}%", percent))
    } else {
        None
    }
}
