pub fn scytale_cipher(message: &str, i: usize) -> String {
    // Handle edge cases
    if i == 0 || message.is_empty() {
        return String::new();
    }
    
    let chars: Vec<char> = message.chars().collect();
    let len = chars.len();
    
    // Calculate number of rows needed
    let rows = (len + i - 1) / i; // Ceiling division
    
    // Create a grid filled with spaces initially
    let mut grid: Vec<Vec<char>> = vec![vec![' '; i]; rows];
    
    // Fill the grid row by row
    for (idx, &ch) in chars.iter().enumerate() {
        let row = idx / i;
        let col = idx % i;
        grid[row][col] = ch;
    }
    
    let mut result = String::new();
    
    // Read column by column
    for col in 0..i {
        for row in 0..rows {
            // Only add the character if we haven't gone beyond the original message length
            let original_index = row * i + col;
            if original_index < len {
                result.push(grid[row][col]);
            } else {
                // For positions beyond the message, add space if there are more chars in this column
                let mut has_more_chars_in_column = false;
                for check_row in (row + 1)..rows {
                    let check_index = check_row * i + col;
                    if check_index < len {
                        has_more_chars_in_column = true;
                        break;
                    }
                }
                if has_more_chars_in_column {
                    result.push(' ');
                }
            }
        }
    }
    
    result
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
        assert_eq!(scytale_cipher("hello", 3), "hloele");
        // Grid: h e l
        //       l o (empty)
        // Reading: h,l,e,o,l -> "hloele"
    }
}
