pub fn scytale_cipher(message: &str, i: usize) -> String {
    // Handle edge cases
    if i == 0 || message.is_empty() {
        return String::new();
    }

    let chars: Vec<char> = message.chars().collect();
    let len = chars.len();

    // Calculate number of rows needed
    let rows = (len + i - 1) / i;

    // Create the full grid size and pad with spaces
    let total_cells = rows * i;
    let mut padded_chars = chars.clone();

    // Pad with spaces to fill the complete grid
    while padded_chars.len() < total_cells {
        padded_chars.push(' ');
    }

    let mut result = String::new();

    // Read column by column from the padded grid
    for col in 0..i {
        for row in 0..rows {
            let index = row * i + col;
            result.push(padded_chars[index]);
        }
    }

    // Remove trailing spaces
    result.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provided_examples() {
        assert_eq!(scytale_cipher("scytale Code", 6), "sec yCtoadle");
        assert_eq!(scytale_cipher("scytale Code", 8), "sCcoydtea l e");
    }

    #[test]
    fn test_edge_cases() {
        // Empty string
        assert_eq!(scytale_cipher("", 5), "");

        // Zero size
        assert_eq!(scytale_cipher("hello", 0), "");

        // Size 1 (should return original)
        assert_eq!(scytale_cipher("hello", 1), "hello");

        // Size larger than message length
        assert_eq!(scytale_cipher("hi", 5), "hi");
    }

    #[test]
    fn test_manual_verification() {
        // Let's manually verify "scytale Code" with size 6
        // Original: "scytale Code" (12 characters)
        // Grid (6 columns, 2 rows):
        // s c y t a l
        // e   C o d e
        // Reading column by column: "sec yCtoadle"

        let result = scytale_cipher("scytale Code", 6);
        assert_eq!(result, "sec yCtoadle");

        // Verify character by character
        let chars: Vec<char> = result.chars().collect();
        assert_eq!(chars[0], 's'); // Col 0: s, e
        assert_eq!(chars[1], 'e');
        assert_eq!(chars[2], 'c'); // Col 1: c, (space)
        assert_eq!(chars[3], ' ');
        assert_eq!(chars[4], 'y'); // Col 2: y, C
        assert_eq!(chars[5], 'C');
    }

    #[test]
    fn test_simple_cases() {
        // Test with exact multiples
        assert_eq!(scytale_cipher("abcd", 2), "acbd");
        // Grid: a b
        //       c d
        // Reading: a,c,b,d -> "acbd"

        assert_eq!(scytale_cipher("abcdef", 3), "adbecf");
        // Grid: a b c
        //       d e f
        // Reading: a,d,b,e,c,f -> "adbecf"
    }

    #[test]
    fn test_uneven_grid() {
        // Test when message doesn't fill the grid completely
        assert_eq!(scytale_cipher("hello", 3), "hleol");
        // Grid: h e l
        //       l o (space)
        // Reading: h,l,e,o,l -> "hleol"
    }
}
