pub fn num_to_ordinal(x: u32) -> String {
    let suffix = match x % 100 {
        // Special cases for 11, 12, 13 which end in "th" even though they end in 1, 2, 3
        11..=13 => "th",
        // For other numbers, check the last digit
        _ => match x % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    };
    format!("{}{}", x, suffix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_ordinals() {
        assert_eq!(num_to_ordinal(1), "1st");
        assert_eq!(num_to_ordinal(2), "2nd");
        assert_eq!(num_to_ordinal(3), "3rd");
        assert_eq!(num_to_ordinal(4), "4th");
        assert_eq!(num_to_ordinal(5), "5th");
        assert_eq!(num_to_ordinal(6), "6th");
        assert_eq!(num_to_ordinal(7), "7th");
        assert_eq!(num_to_ordinal(8), "8th");
        assert_eq!(num_to_ordinal(9), "9th");
        assert_eq!(num_to_ordinal(10), "10th");
    }

    #[test]
    fn test_special_cases() {
        // Special cases: 11, 12, 13 end in "th"
        assert_eq!(num_to_ordinal(11), "11th");
        assert_eq!(num_to_ordinal(12), "12th");
        assert_eq!(num_to_ordinal(13), "13th");
    }

    #[test]
    fn test_teens() {
        assert_eq!(num_to_ordinal(14), "14th");
        assert_eq!(num_to_ordinal(15), "15th");
        assert_eq!(num_to_ordinal(16), "16th");
        assert_eq!(num_to_ordinal(17), "17th");
        assert_eq!(num_to_ordinal(18), "18th");
        assert_eq!(num_to_ordinal(19), "19th");
    }

    #[test]
    fn test_twenties() {
        assert_eq!(num_to_ordinal(20), "20th");
        assert_eq!(num_to_ordinal(21), "21st");
        assert_eq!(num_to_ordinal(22), "22nd");
        assert_eq!(num_to_ordinal(23), "23rd");
        assert_eq!(num_to_ordinal(24), "24th");
    }

    #[test]
    fn test_larger_numbers() {
        assert_eq!(num_to_ordinal(43), "43rd");
        assert_eq!(num_to_ordinal(47), "47th");
        assert_eq!(num_to_ordinal(101), "101st");
        assert_eq!(num_to_ordinal(102), "102nd");
        assert_eq!(num_to_ordinal(103), "103rd");
        assert_eq!(num_to_ordinal(111), "111th"); // Special case in hundreds
        assert_eq!(num_to_ordinal(112), "112th"); // Special case in hundreds
        assert_eq!(num_to_ordinal(113), "113th"); // Special case in hundreds
        assert_eq!(num_to_ordinal(121), "121st");
        assert_eq!(num_to_ordinal(122), "122nd");
        assert_eq!(num_to_ordinal(123), "123rd");
    }

    #[test]
    fn test_zero() {
        assert_eq!(num_to_ordinal(0), "0th");
    }

    #[test]
    fn test_from_requirements() {
        // Test cases from the requirements
        assert_eq!(num_to_ordinal(1), "1st");
        assert_eq!(num_to_ordinal(22), "22nd");
        assert_eq!(num_to_ordinal(43), "43rd");
        assert_eq!(num_to_ordinal(47), "47th");
    }
}
