pub fn pig_latin(text: &str) -> String {
    // Handle empty string
    if text.is_empty() {
        return String::new();
    }

    let text = text.to_lowercase();
    let chars: Vec<char> = text.chars().collect();

    // Check if first character is a vowel
    if is_vowel(chars[0]) {
        // Rule 1: If word begins with vowel, add "ay"
        return format!("{}ay", text);
    }

    // Find the first vowel position
    let mut consonant_end = 0;

    // Check for "qu" pattern
    if chars.len() >= 2 && chars[0] == 'q' && chars[1] == 'u' {
        // Word starts with "qu" - move only "q" to end, "u" is treated as vowel
        consonant_end = 1;
    } else if chars.len() >= 3 && chars[1] == 'q' && chars[2] == 'u' {
        // Rule 3: consonant + "qu" pattern - move consonant + "qu" to end
        consonant_end = 3;
    } else {
        // Rule 2: Find all consonants before first vowel
        for (i, &ch) in chars.iter().enumerate() {
            if is_vowel(ch) {
                break;
            }
            consonant_end = i + 1;
        }
    }

    // Split the word and rearrange
    let consonant_part = &text[..consonant_end];
    let rest_part = &text[consonant_end..];

    format!("{}{}ay", rest_part, consonant_part)
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vowel_words() {
        // Words starting with vowels should just add "ay"
        assert_eq!(pig_latin("igloo"), "iglooay");
        assert_eq!(pig_latin("apple"), "appleay");
        assert_eq!(pig_latin("elephant"), "elephantay");
        assert_eq!(pig_latin("under"), "underay");
        assert_eq!(pig_latin("over"), "overay");
    }

    #[test]
    fn test_consonant_words() {
        // Words starting with consonants
        assert_eq!(pig_latin("hello"), "ellohay");
        assert_eq!(pig_latin("xenon"), "enonxay");
        assert_eq!(pig_latin("chair"), "airchay");
        assert_eq!(pig_latin("school"), "oolschay");
        assert_eq!(pig_latin("trash"), "ashtray");
    }

    #[test]
    fn test_consonant_qu_words() {
        // Words starting with consonant + "qu"
        assert_eq!(pig_latin("square"), "aresquay");
        assert_eq!(pig_latin("squeeze"), "eezesquay");
    }

    #[test]
    fn test_qu_only_words() {
        // Words starting with "qu" (move only 'q' to end)
        assert_eq!(pig_latin("queen"), "ueenqay");
        assert_eq!(pig_latin("quiet"), "uietqay");
        assert_eq!(pig_latin("quick"), "uickqay");
    }

    #[test]
    fn test_edge_cases() {
        // Single character words
        assert_eq!(pig_latin("a"), "aay");
        assert_eq!(pig_latin("I"), "iay");
        assert_eq!(pig_latin("b"), "bay");

        // Empty string
        assert_eq!(pig_latin(""), "");
    }

    #[test]
    fn test_case_insensitive() {
        // Function should handle uppercase input
        assert_eq!(pig_latin("Hello"), "ellohay");
        assert_eq!(pig_latin("APPLE"), "appleay");
        assert_eq!(pig_latin("QuEeN"), "ueenqay");
    }

    #[test]
    fn test_multiple_consonants() {
        // Words with multiple consonants at the beginning
        assert_eq!(pig_latin("three"), "eethray");
        assert_eq!(pig_latin("string"), "ingstray");
        assert_eq!(pig_latin("splash"), "ashsplay");
    }
}
