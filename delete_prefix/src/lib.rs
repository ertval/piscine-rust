pub fn delete_prefix<'a>(prefix: &str, s: &'a str) -> Option<&'a str> {
    if s.starts_with(prefix) {
        Some(&s[prefix.len()..])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_prefix() {
        assert_eq!(delete_prefix("ab", "abcdefghijklmnop"), Some("cdefghijklmnop"));
    }

    #[test]
    fn returns_none_when_not_prefix() {
        assert_eq!(delete_prefix("x", "abcdefghijklmnop"), None);
    }
}
