#[derive(Clone)]
pub struct StringValue {
    pub value: String,
}

pub trait AppendStr {
    fn append_str(&mut self, str_to_append: String) -> Self;
    fn append_number(&mut self, nb_to_append: f64) -> Self;
    fn remove_punctuation_marks(&mut self) -> Self;
}

impl AppendStr for StringValue {
    fn append_str(&mut self, str_to_append: String) -> Self {
        self.value.push_str(&str_to_append);
        self.clone()
    }

    fn append_number(&mut self, nb_to_append: f64) -> Self {
        self.value.push_str(&nb_to_append.to_string());
        self.clone()
    }

    fn remove_punctuation_marks(&mut self) -> Self {
        self.value.retain(|c| !matches!(c, '.' | ',' | '?' | '!'));
        self.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append_str() {
        let mut str_val = StringValue {
            value: String::from("hello"),
        };
        str_val.append_str(String::from(" world"));
        assert_eq!(str_val.value, "hello world");
    }

    #[test]
    fn test_append_number() {
        let mut str_val = StringValue {
            value: String::from("value: "),
        };
        str_val.append_number(42.5);
        assert_eq!(str_val.value, "value: 42.5");
    }

    #[test]
    fn test_remove_punctuation_marks() {
        let mut str_val = StringValue {
            value: String::from("hello, world! How are you?"),
        };
        str_val.remove_punctuation_marks();
        assert_eq!(str_val.value, "hello world How are you");
    }

    #[test]
    fn test_chained_operations() {
        let mut str_val = StringValue {
            value: String::from("hello"),
        };
        str_val.append_str(String::from(" there!"));
        str_val.remove_punctuation_marks();
        assert_eq!(str_val.value, "hello there");
    }
}
