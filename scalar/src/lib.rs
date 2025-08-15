use std::fmt;

#[derive(Debug, PartialEq)]
pub struct ScalarResult<T>(Result<T, &'static str>);

impl<T: fmt::Display> fmt::Display for ScalarResult<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.0 {
            Ok(value) => write!(f, "{}", value),
            Err(msg) => write!(f, "ERROR: {}", msg),
        }
    }
}

impl<T> ScalarResult<T> {
    pub fn unwrap(self) -> T {
        self.0.unwrap()
    }
    
    pub fn is_ok(&self) -> bool {
        self.0.is_ok()
    }
    
    pub fn is_err(&self) -> bool {
        self.0.is_err()
    }
}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

// sum: inputs are 0..=255 (u8). The sum can be up to 510 so return u16.
pub fn sum(a: u8, b: u8) -> ScalarResult<u16> {
    ScalarResult((a as u16).checked_add(b as u16).ok_or("attempt to add with overflow"))
}

// diff: inputs are in range -32768..=32767 (i16). The difference can go beyond i16,
// so use i32 for the result.
pub fn diff(a: i16, b: i16) -> ScalarResult<i32> {
    ScalarResult((a as i32).checked_sub(b as i32).ok_or("attempt to subtract with overflow"))
}

// pro: inputs are -128..=127 (i8). The product fits in i16.
pub fn pro(a: i8, b: i8) -> ScalarResult<i16> {
    ScalarResult((a as i16).checked_mul(b as i16).ok_or("attempt to multiply with overflow"))
}

// quo: quotient of two 32-bit values (integer division)
// quo: quotient of two 32-bit floating-point values (use f64 for caller convenience)
pub fn quo(a: f64, b: f64) -> ScalarResult<f64> {
    if b == 0.0 {
        return ScalarResult(Err("attempt to divide by zero"));
    }
    if a.is_nan() || b.is_nan() {
        return ScalarResult(Err("NaN argument in division"));
    }
    ScalarResult(Ok(a / b))
}

// rem: remainder of division between two 32-bit floating-point values
pub fn rem(a: f64, b: f64) -> ScalarResult<f64> {
    if b == 0.0 {
        return ScalarResult(Err("attempt to divide by zero"));
    }
    if a.is_nan() || b.is_nan() {
        return ScalarResult(Err("NaN argument in remainder operation"));
    }
    ScalarResult(Ok(a % b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}

#[cfg(test)]
mod scalar_tests {
    use super::*;

    #[test]
    fn test_sum() {
        assert_eq!(sum(0, 0).unwrap(), 0u16);
        assert_eq!(sum(255, 0).unwrap(), 255u16);
        assert_eq!(sum(255, 255).unwrap(), 510u16);
    }

    #[test]
    fn test_diff() {
        assert_eq!(diff(0, 0).unwrap(), 0i32);
        assert_eq!(diff(32767, -32768).unwrap(), 65535i32);
        assert_eq!(diff(-32768, 32767).unwrap(), -65535i32);
    }

    #[test]
    fn test_pro() {
        assert_eq!(pro(0, 0).unwrap(), 0i16);
        assert_eq!(pro(127, 127).unwrap(), 16129i16);
        assert_eq!(pro(-128, 1).unwrap(), -128i16);
    }

    #[test]
    fn test_quo_rem() {
        let eps = 1e-12;
        assert!((quo(10.0, 2.0).unwrap() - 5.0).abs() < eps);
        assert!((rem(10.0, 3.0).unwrap() - 1.0).abs() < eps);
        assert!((quo(-7.0, 3.0).unwrap() - (-7.0 / 3.0)).abs() < eps);
        assert!((rem(-7.0, 3.0).unwrap() - (-7.0 % 3.0)).abs() < eps);
    }

    #[test]
    fn test_quo_div_by_zero() {
        assert!(quo(1.0, 0.0).is_err());
    }

    #[test]
    fn test_rem_div_by_zero() {
        assert!(rem(1.0, 0.0).is_err());
    }

    #[test]
    fn test_overflow_cases() {
        // Test cases that should produce errors
        assert!(sum(1, 255).is_err()); // This should overflow
        assert!(pro(-128, 2).is_err()); // This should overflow  
        // Note: diff should not overflow with i16 -> i32 conversion
    }
}
