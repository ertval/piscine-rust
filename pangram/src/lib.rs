pub fn is_pangram(s: &str) -> bool {
    // Convert string to lowercase and collect unique alphabetic characters
    let unique_letters: std::collections::HashSet<char> = s
        .chars()
        .filter(|c| c.is_ascii_alphabetic()) // Only ASCII letters (a-z, A-Z)
        .map(|c| c.to_ascii_lowercase())
        .collect();

    // A pangram must contain all 26 letters of the English alphabet
    unique_letters.len() == 26
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classic_pangram() {
        assert_eq!(
            is_pangram("the quick brown fox jumps over the lazy dog!"),
            true
        );
        assert_eq!(
            is_pangram("The quick brown fox jumps over the lazy dog."),
            true
        );
    }

    #[test]
    fn test_not_pangram() {
        assert_eq!(is_pangram("this is not a pangram!"), false);
        assert_eq!(is_pangram("hello world"), false);
        assert_eq!(is_pangram(""), false);
    }

    #[test]
    fn test_case_insensitive() {
        assert_eq!(
            is_pangram("THE QUICK BROWN FOX JUMPS OVER THE LAZY DOG"),
            true
        );
        assert_eq!(
            is_pangram("tHe QuIcK bRoWn FoX jUmPs OvEr ThE lAzY dOg"),
            true
        );
    }

    #[test]
    fn test_with_numbers_and_symbols() {
        assert_eq!(
            is_pangram("ABCDEFGHIJKLMNOPQRSTUVWXYZ 0123456789 !@#$%^&*()"),
            true
        );
        assert_eq!(
            is_pangram("1234567890 !@#$%^&*() ABCDEFGHIJKLMNOPQRSTUVWXY"), // missing Z
            false
        );
    }

    #[test]
    fn test_alphabet_only() {
        assert_eq!(is_pangram("abcdefghijklmnopqrstuvwxyz"), true);
        assert_eq!(is_pangram("ABCDEFGHIJKLMNOPQRSTUVWXYZ"), true);
        assert_eq!(is_pangram("abcdefghijklmnopqrstuvwxy"), false); // missing z
    }

    #[test]
    fn test_repeated_letters() {
        assert_eq!(
            is_pangram(
                "aaabbbcccdddeeefffggghhhiiijjjkkklllmmmnnnooopppqqqrrrssstttuuuvvvwwwxxxyyyzzz"
            ),
            true
        );
    }

    #[test]
    fn test_special_characters_only() {
        assert_eq!(is_pangram("!@#$%^&*()_+-=[]{}|;':\",./<>?"), false);
        assert_eq!(is_pangram("12345678901234567890"), false);
    }
}
