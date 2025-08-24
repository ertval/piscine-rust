pub fn number_logic(num: u32) -> bool {
    // Convert number to string to get individual digits and count
    let num_str = num.to_string();
    let num_digits = num_str.len() as u32;

    // Calculate sum of each digit raised to the power of total digits
    let mut sum = 0u32;

    for ch in num_str.chars() {
        if let Some(digit) = ch.to_digit(10) {
            // Use checked_pow to avoid overflow issues
            if let Some(powered_digit) = digit.checked_pow(num_digits) {
                sum = sum.saturating_add(powered_digit);
            } else {
                // If overflow occurs in pow, this can't be an Armstrong number
                return false;
            }
        }
    }

    // Check if the sum equals the original number
    sum == num
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_digit_numbers() {
        // Single digit numbers are always Armstrong numbers
        assert_eq!(number_logic(0), true);
        assert_eq!(number_logic(1), true);
        assert_eq!(number_logic(2), true);
        assert_eq!(number_logic(9), true);
    }

    #[test]
    fn test_provided_examples() {
        assert_eq!(number_logic(9), true); // 9 = 9^1 = 9
        assert_eq!(number_logic(10), false); // 10 != 1^2 + 0^2 = 1
        assert_eq!(number_logic(153), true); // 153 = 1^3 + 5^3 + 3^3 = 1 + 125 + 27 = 153
        assert_eq!(number_logic(154), false); // 154 != 1^3 + 5^3 + 4^3 = 1 + 125 + 64 = 190
    }

    #[test]
    fn test_other_armstrong_numbers() {
        assert_eq!(number_logic(370), true); // 3^3 + 7^3 + 0^3 = 27 + 343 + 0 = 370
        assert_eq!(number_logic(371), true); // 3^3 + 7^3 + 1^3 = 27 + 343 + 1 = 371
        assert_eq!(number_logic(407), true); // 4^3 + 0^3 + 7^3 = 64 + 0 + 343 = 407
    }

    #[test]
    fn test_non_armstrong_numbers() {
        assert_eq!(number_logic(100), false);
        assert_eq!(number_logic(200), false);
        assert_eq!(number_logic(999), false);
    }
}
