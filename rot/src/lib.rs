pub fn rotate(input: &str, key: i8) -> String {
    input
        .chars()
        .map(|c| {
            if c.is_ascii_alphabetic() {
                // Determine if it's uppercase or lowercase
                let is_uppercase = c.is_ascii_uppercase();
                
                // Convert to lowercase for calculation
                let base_char = if is_uppercase { b'A' } else { b'a' };
                let char_byte = c as u8;
                
                // Calculate position in alphabet (0-25)
                let position = (char_byte - base_char) as i8;
                
                // Apply rotation with proper modulo arithmetic
                // Use + 26 to handle negative numbers properly
                let rotated_position = ((position + key) % 26 + 26) % 26;
                
                // Convert back to character
                let rotated_char = (base_char + rotated_position as u8) as char;
                
                rotated_char
            } else {
                // Non-alphabetic characters remain unchanged
                c
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_rotation() {
        assert_eq!(rotate("a", 1), "b");
        assert_eq!(rotate("z", 1), "a"); // wrap around
        assert_eq!(rotate("A", 1), "B");
        assert_eq!(rotate("Z", 1), "A"); // wrap around
    }

    #[test]
    fn test_negative_rotation() {
        assert_eq!(rotate("b", -1), "a");
        assert_eq!(rotate("a", -1), "z"); // wrap around
        assert_eq!(rotate("B", -1), "A");
        assert_eq!(rotate("A", -1), "Z"); // wrap around
    }

    #[test]
    fn test_provided_examples() {
        assert_eq!(rotate("a", 26), "a"); // full rotation
        assert_eq!(rotate("m", 0), "m"); // no rotation
        assert_eq!(rotate("m", 13), "z"); // ROT13
        assert_eq!(rotate("a", 15), "p");
        assert_eq!(rotate("MISS", 5), "RNXX");
        assert_eq!(rotate("a", -1), "z");
    }

    #[test]
    fn test_rot13_decoding() {
        assert_eq!(
            rotate("Gur svir obkvat jvmneqf whzc dhvpxyl.", 13),
            "The five boxing wizards jump quickly."
        );
    }

    #[test]
    fn test_with_numbers_and_punctuation() {
        assert_eq!(
            rotate("Testing with numbers 1 2 3", 4),
            "Xiwxmrk amxl ryqfivw 1 2 3"
        );
    }

    #[test]
    fn test_negative_large_rotation() {
        assert_eq!(rotate("Testing", -14), "Fqefuzs");
    }

    #[test]
    fn test_mixed_case() {
        assert_eq!(rotate("AbC", 1), "BcD");
        assert_eq!(rotate("XyZ", 3), "AbC");
    }

    #[test]
    fn test_large_positive_rotation() {
        // Test that rotations > 26 work correctly
        assert_eq!(rotate("a", 27), "b"); // 27 % 26 = 1
        assert_eq!(rotate("a", 52), "a"); // 52 % 26 = 0
    }

    #[test]
    fn test_large_negative_rotation() {
        // Test that large negative rotations work correctly
        assert_eq!(rotate("b", -27), "a"); // -27 % 26 = -1, which becomes 25, then wraps
    }
}
