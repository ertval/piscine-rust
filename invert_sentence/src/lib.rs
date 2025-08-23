pub fn invert_sentence(string: &str) -> String {
    // Extract words (non-whitespace sequences)
    let words: Vec<&str> = string.split_whitespace().collect();

    // If no words, return the original string
    if words.is_empty() {
        return string.to_string();
    }

    // Reverse the words
    let mut reversed_words = words;
    reversed_words.reverse();

    let mut result = String::new();
    let mut word_index = 0;
    let mut chars = string.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch.is_whitespace() {
            // Add whitespace as-is
            result.push(ch);
        } else {
            // We're at the start of a word
            // Add the corresponding reversed word
            if word_index < reversed_words.len() {
                result.push_str(reversed_words[word_index]);
                word_index += 1;
            }

            // Skip the rest of the original word
            while let Some(&next_ch) = chars.peek() {
                if next_ch.is_whitespace() {
                    break;
                }
                chars.next();
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_invert() {
        assert_eq!(invert_sentence("Rust is Awesome"), "Awesome is Rust");
    }

    #[test]
    fn test_preserve_whitespace() {
        assert_eq!(
            invert_sentence("    word1     word2  "),
            "    word2     word1  "
        );
    }

    #[test]
    fn test_punctuation() {
        assert_eq!(invert_sentence("Hello, World!"), "World! Hello,");
    }

    #[test]
    fn test_empty_string() {
        assert_eq!(invert_sentence(""), "");
    }

    #[test]
    fn test_single_word() {
        assert_eq!(invert_sentence("Hello"), "Hello");
    }

    #[test]
    fn test_only_whitespace() {
        assert_eq!(invert_sentence("   "), "   ");
    }
}
