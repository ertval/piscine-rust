use crate::RomanDigit::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RomanDigit {
    Nulla,
    I,
    V,
    X,
    L,
    C,
    D,
    M,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RomanNumber(pub Vec<RomanDigit>);

impl From<u32> for RomanDigit {
    fn from(value: u32) -> Self {
        match value {
            0 => Nulla,
            1 => I,
            5 => V,
            10 => X,
            50 => L,
            100 => C,
            500 => D,
            1000 => M,
            _ => panic!("Invalid value for RomanDigit: {}", value),
        }
    }
}

impl From<u32> for RomanNumber {
    fn from(mut value: u32) -> Self {
        if value == 0 {
            return RomanNumber(vec![Nulla]);
        }

        let mut digits = Vec::new();

        // Define the values and their corresponding digit patterns
        let roman_values = [
            (1000, vec![M]),
            (900, vec![C, M]),
            (500, vec![D]),
            (400, vec![C, D]),
            (100, vec![C]),
            (90, vec![X, C]),
            (50, vec![L]),
            (40, vec![X, L]),
            (10, vec![X]),
            (9, vec![I, X]),
            (5, vec![V]),
            (4, vec![I, V]),
            (1, vec![I]),
        ];

        for (val, pattern) in &roman_values {
            while value >= *val {
                digits.extend_from_slice(pattern);
                value -= val;
            }
        }

        RomanNumber(digits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roman_digit_from_u32() {
        assert_eq!(RomanDigit::from(0), Nulla);
        assert_eq!(RomanDigit::from(1), I);
        assert_eq!(RomanDigit::from(5), V);
        assert_eq!(RomanDigit::from(10), X);
        assert_eq!(RomanDigit::from(50), L);
        assert_eq!(RomanDigit::from(100), C);
        assert_eq!(RomanDigit::from(500), D);
        assert_eq!(RomanDigit::from(1000), M);
    }

    #[test]
    fn test_roman_number_from_u32() {
        assert_eq!(RomanNumber::from(0), RomanNumber(vec![Nulla]));
        assert_eq!(RomanNumber::from(1), RomanNumber(vec![I]));
        assert_eq!(RomanNumber::from(2), RomanNumber(vec![I, I]));
        assert_eq!(RomanNumber::from(3), RomanNumber(vec![I, I, I]));
        assert_eq!(RomanNumber::from(4), RomanNumber(vec![I, V]));
        assert_eq!(RomanNumber::from(5), RomanNumber(vec![V]));
        assert_eq!(RomanNumber::from(9), RomanNumber(vec![I, X]));
        assert_eq!(RomanNumber::from(10), RomanNumber(vec![X]));
        assert_eq!(RomanNumber::from(32), RomanNumber(vec![X, X, X, I, I]));
        assert_eq!(RomanNumber::from(45), RomanNumber(vec![X, L, V]));
    }

    #[test]
    fn test_subtractive_notation() {
        // Test specific subtractive cases
        assert_eq!(RomanNumber::from(4), RomanNumber(vec![I, V])); // IV
        assert_eq!(RomanNumber::from(9), RomanNumber(vec![I, X])); // IX
        assert_eq!(RomanNumber::from(40), RomanNumber(vec![X, L])); // XL
        assert_eq!(RomanNumber::from(90), RomanNumber(vec![X, C])); // XC
        assert_eq!(RomanNumber::from(400), RomanNumber(vec![C, D])); // CD
        assert_eq!(RomanNumber::from(900), RomanNumber(vec![C, M])); // CM
    }

    #[test]
    fn test_larger_numbers() {
        assert_eq!(
            RomanNumber::from(1994),
            RomanNumber(vec![M, C, M, X, C, I, V])
        );
        assert_eq!(
            RomanNumber::from(2023),
            RomanNumber(vec![M, M, X, X, I, I, I])
        );
    }
}
