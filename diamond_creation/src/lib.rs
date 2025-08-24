pub fn get_diamond(c: char) -> Vec<String> {
    // Handle the base case for 'A'
    if c == 'A' {
        return vec!["A".to_string()];
    }

    let mut result = Vec::new();

    // Calculate the width of the diamond
    let max_width = 2 * (c as u8 - b'A') + 1;

    // Generate the top half (including middle)
    for i in 0..=(c as u8 - b'A') {
        let current_char = (b'A' + i) as char;
        let line = create_diamond_line(current_char, max_width);
        result.push(line);
    }

    // Generate the bottom half (excluding middle)
    for i in (0..(c as u8 - b'A')).rev() {
        let current_char = (b'A' + i) as char;
        let line = create_diamond_line(current_char, max_width);
        result.push(line);
    }

    result
}

fn create_diamond_line(c: char, total_width: u8) -> String {
    if c == 'A' {
        // Special case for 'A' - it's centered with no internal spacing
        let spaces_each_side = (total_width - 1) / 2;
        format!(
            "{}{}{}",
            " ".repeat(spaces_each_side as usize),
            c,
            " ".repeat(spaces_each_side as usize)
        )
    } else {
        // For other letters, we have two instances with spacing between them
        let letter_distance_from_center = c as u8 - b'A';
        let leading_spaces = (total_width - 1) / 2 - letter_distance_from_center;
        let internal_spaces = 2 * letter_distance_from_center - 1;
        let trailing_spaces = leading_spaces;

        format!(
            "{}{}{}{}{}",
            " ".repeat(leading_spaces as usize),
            c,
            " ".repeat(internal_spaces as usize),
            c,
            " ".repeat(trailing_spaces as usize)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diamond_a() {
        assert_eq!(get_diamond('A'), vec!["A"]);
    }

    #[test]
    fn test_diamond_b() {
        let expected = vec![" A ".to_string(), "B B".to_string(), " A ".to_string()];
        assert_eq!(get_diamond('B'), expected);
    }

    #[test]
    fn test_diamond_c() {
        let expected = vec![
            "  A  ".to_string(),
            " B B ".to_string(),
            "C   C".to_string(),
            " B B ".to_string(),
            "  A  ".to_string(),
        ];
        assert_eq!(get_diamond('C'), expected);
    }

    #[test]
    fn test_diamond_d() {
        let expected = vec![
            "   A   ".to_string(),
            "  B B  ".to_string(),
            " C   C ".to_string(),
            "D     D".to_string(),
            " C   C ".to_string(),
            "  B B  ".to_string(),
            "   A   ".to_string(),
        ];
        assert_eq!(get_diamond('D'), expected);
    }

    #[test]
    fn test_line_creation() {
        // Test individual line creation
        assert_eq!(create_diamond_line('A', 5), "  A  ");
        assert_eq!(create_diamond_line('B', 5), " B B ");
        assert_eq!(create_diamond_line('C', 5), "C   C");
    }

    #[test]
    fn test_symmetry() {
        let diamond = get_diamond('E');
        let len = diamond.len();

        // Test vertical symmetry
        for i in 0..len / 2 {
            assert_eq!(diamond[i], diamond[len - 1 - i]);
        }

        // Test that all lines have the same length
        let expected_width = diamond[0].len();
        for line in &diamond {
            assert_eq!(line.len(), expected_width);
        }
    }
}
