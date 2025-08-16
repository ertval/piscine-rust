pub fn first_subword(mut s: String) -> String {
    // if snake_case, split at first '_'
    if let Some(pos) = s.find('_') {
        return s[..pos].to_string();
    }

    // otherwise detect camelCase / PascalCase boundary: lower -> Upper
    let mut prev: Option<char> = None;
    for (i, ch) in s.char_indices() {
        if let Some(p) = prev {
            if p.is_lowercase() && ch.is_uppercase() {
                return s[..i].to_string();
            }
        }
        prev = Some(ch);
    }

    // no boundary found, return whole string
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(first_subword("helloWorld".to_owned()), "hello");
        assert_eq!(first_subword("snake_case".to_owned()), "snake");
        assert_eq!(first_subword("CamelCase".to_owned()), "Camel");
        assert_eq!(first_subword("just".to_owned()), "just");
    }
}
