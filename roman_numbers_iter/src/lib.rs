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

impl RomanNumber {
    fn digit_value(digit: RomanDigit) -> i32 {
        match digit {
            Nulla => 0,
            I => 1,
            V => 5,
            X => 10,
            L => 50,
            C => 100,
            D => 500,
            M => 1000,
        }
    }

    fn to_u32(&self) -> u32 {
        let mut total: i32 = 0;
        let mut iter = self.0.iter().peekable();

        while let Some(&digit) = iter.next() {
            let value = Self::digit_value(digit);
            if let Some(&next_digit) = iter.peek() {
                let next_value = Self::digit_value(*next_digit);
                if next_value > value {
                    total -= value;
                    continue;
                }
            }

            total += value;
        }

        total as u32
    }
}

impl Iterator for RomanNumber {
    type Item = RomanNumber;

    fn next(&mut self) -> Option<Self::Item> {
        let next_value = self.to_u32() + 1;
        let next_number = RomanNumber::from(next_value);
        *self = next_number.clone();
        Some(next_number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iterator_next() {
        let mut number = RomanNumber::from(15);
        assert_eq!(number.next(), Some(RomanNumber(vec![X, V, I])));
        assert_eq!(number, RomanNumber(vec![X, V, I]));
    }
}
