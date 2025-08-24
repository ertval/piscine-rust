pub fn score(word: &str) -> u64 {
    word.chars()
        .map(|c| match c.to_ascii_uppercase() {
            'A' | 'E' | 'I' | 'O' | 'U' | 'L' | 'N' | 'R' | 'S' | 'T' => 1,
            'D' | 'G' => 2,
            'B' | 'C' | 'M' | 'P' => 3,
            'F' | 'H' | 'V' | 'W' | 'Y' => 4,
            'K' => 5,
            'J' | 'X' => 8,
            'Q' | 'Z' => 10,
            _ => 0, // Non-alphabetic characters have no value
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_letter() {
        assert_eq!(score("a"), 1);
        assert_eq!(score("A"), 1);
        assert_eq!(score("z"), 10);
        assert_eq!(score("Z"), 10);
    }

    #[test]
    fn test_non_alphabetic() {
        assert_eq!(score("ã ê Á?"), 0); // Non-ASCII letters and symbols
        assert_eq!(score("123"), 0);
        assert_eq!(score("!@#"), 0);
    }

    #[test]
    fn test_mixed_string() {
        assert_eq!(score("ThiS is A Test"), 14);
        // T=1, h=4, i=1, S=1, i=1, s=1, A=1, T=1, e=1, s=1, t=1 = 14
    }

    #[test]
    fn test_empty_string() {
        assert_eq!(score(""), 0);
    }

    #[test]
    fn test_all_letter_values() {
        assert_eq!(score("aeioulnrst"), 10); // 10 letters worth 1 each
        assert_eq!(score("dg"), 4); // 2 + 2
        assert_eq!(score("bcmp"), 12); // 3 + 3 + 3 + 3
        assert_eq!(score("fhvwy"), 20); // 4 + 4 + 4 + 4 + 4
        assert_eq!(score("k"), 5);
        assert_eq!(score("jx"), 16); // 8 + 8
        assert_eq!(score("qz"), 20); // 10 + 10
    }
}
