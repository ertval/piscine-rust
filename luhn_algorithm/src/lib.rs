pub fn is_luhn_formula(code: &str) -> bool {
    // Remove all spaces from the input
    let cleaned = code.replace(' ', "");

    // Invalid inputs: empty string or single digit
    if cleaned.is_empty() || cleaned.len() == 1 {
        return false;
    }

    // Check that all characters are digits
    if !cleaned.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }

    // Convert to vector of digits for easier processing
    let digits: Vec<u32> = cleaned.chars().map(|c| c.to_digit(10).unwrap()).collect();

    let mut sum = 0;

    // Process digits from right to left
    for (i, &digit) in digits.iter().rev().enumerate() {
        let mut current_digit = digit;

        // Every second digit starting from the right (0-indexed, so odd indices)
        if i % 2 == 1 {
            current_digit *= 2;
            // If result is more than 9, subtract 9
            if current_digit > 9 {
                current_digit -= 9;
            }
        }

        sum += current_digit;
    }

    // Valid if sum is evenly divisible by 10
    sum % 10 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_string() {
        assert_eq!(is_luhn_formula(""), false);
    }

    #[test]
    fn test_single_digit() {
        assert_eq!(is_luhn_formula("1"), false);
        assert_eq!(is_luhn_formula("0"), false);
        assert_eq!(is_luhn_formula("9"), false);
    }

    #[test]
    fn test_provided_examples() {
        assert_eq!(is_luhn_formula(""), false);
        assert_eq!(is_luhn_formula("1"), false);
        assert_eq!(is_luhn_formula("79927398713"), true);
        assert_eq!(is_luhn_formula("7992 7398 713"), true);
        assert_eq!(is_luhn_formula("1234567890123456"), false);
    }

    #[test]
    fn test_manual_verification() {
        // Let's verify the example from the description: 4539 3195 0343 6467
        // According to the description, this should be valid
        // Let's manually trace:
        // 4539 3195 0343 6467
        // From right: 7,6,6,4,3,4,3,0,5,9,1,3,9,3,5,4
        // Every second (1-indexed from right): 6,4,4,0,9,3,3,5
        // Multiply by 2: 12,8,8,0,18,6,6,10
        // Subtract 9 if > 9: 3,8,8,0,9,6,6,1
        // Sum: 7+3+6+8+4+8+3+0+0+9+5+6+9+6+1+3+5+1 = 80
        // 80 % 10 == 0, so valid
        assert_eq!(is_luhn_formula("4539319503436467"), true);
        assert_eq!(is_luhn_formula("4539 3195 0343 6467"), true);
    }

    #[test]
    fn test_valid_numbers() {
        // Some known valid credit card test numbers
        assert_eq!(is_luhn_formula("4111111111111111"), true); // Visa test number
        assert_eq!(is_luhn_formula("5555555555554444"), true); // Mastercard test number
    }

    #[test]
    fn test_invalid_numbers() {
        assert_eq!(is_luhn_formula("4111111111111112"), false); // Modified last digit
        assert_eq!(is_luhn_formula("1234567890123456"), false); // Sequential digits
    }

    #[test]
    fn test_spaces_ignored() {
        // Same number with and without spaces should give same result
        assert_eq!(
            is_luhn_formula("79927398713"),
            is_luhn_formula("7992 7398 713")
        );
        assert_eq!(
            is_luhn_formula("4111111111111111"),
            is_luhn_formula("4111 1111 1111 1111")
        );
        assert_eq!(
            is_luhn_formula("1234567890123456"),
            is_luhn_formula("1234 5678 9012 3456")
        );
    }

    #[test]
    fn test_non_numeric() {
        assert_eq!(is_luhn_formula("123a456"), false);
        assert_eq!(is_luhn_formula("12-34-56"), false);
        assert_eq!(is_luhn_formula("abcdef"), false);
    }

    #[test]
    fn test_two_digit_numbers() {
        // Two digit numbers should be processed normally
        assert_eq!(is_luhn_formula("00"), true); // 0*2 + 0 = 0, 0%10==0
        assert_eq!(is_luhn_formula("18"), true); // 1*2 + 8 = 10, 10%10==0
        assert_eq!(is_luhn_formula("26"), true); // 2*2 + 6 = 10, 10%10==0
    }
}
