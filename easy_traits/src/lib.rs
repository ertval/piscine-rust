pub trait AppendStrExt {
    fn append_str(&mut self, str_to_append: &str) -> &mut Self;
    fn append_number(&mut self, nb_to_append: f64) -> &mut Self;
    fn remove_punctuation_marks(&mut self) -> &mut Self;
}

impl AppendStrExt for String {
    fn append_str(&mut self, str_to_append: &str) -> &mut Self {
        self.push_str(str_to_append);
        self
    }

    fn append_number(&mut self, nb_to_append: f64) -> &mut Self {
        self.push_str(&nb_to_append.to_string());
        self
    }

    fn remove_punctuation_marks(&mut self) -> &mut Self {
        self.retain(|c| !matches!(c, '.' | ',' | '?' | '!'));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append_str() {
        let mut s = "hello".to_owned();
        s.append_str(" world");
        assert_eq!(s, "hello world");
    }

    #[test]
    fn test_append_number() {
        let mut s = "value: ".to_owned();
        s.append_number(42.5);
        assert_eq!(s, "value: 42.5");
    }

    #[test]
    fn test_remove_punctuation_marks() {
        let mut s = "hello, world! How are you?".to_owned();
        s.remove_punctuation_marks();
        assert_eq!(s, "hello world How are you");
    }

    #[test]
    fn test_chained_operations() {
        let mut s = "hello".to_owned();
        s.append_str(" there!").remove_punctuation_marks();
        assert_eq!(s, "hello there");
    }
}
