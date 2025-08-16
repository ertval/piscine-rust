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

// sum: inputs are 0..=255 (u8). The sum should stay within u8 range or error.
pub fn sum(a: u8, b: u8) -> ScalarResult<u16> {
    let result = (a as u16) + (b as u16);
    if result > 255 {
        ScalarResult(Err("attempt to add with overflow"))
    } else {
        ScalarResult(Ok(result))
    }
}

// diff: inputs are in range -32768..=32767 (i16). The difference should stay within i16 range.
pub fn diff(a: i16, b: i16) -> ScalarResult<i32> {
    let result = (a as i32) - (b as i32);
    if result < -32768 || result > 32767 {
        ScalarResult(Err("attempt to subtract with overflow"))
    } else {
        ScalarResult(Ok(result))
    }
}

// pro: inputs are -128..=127 (i8). The product should stay within i8 range.
pub fn pro(a: i8, b: i8) -> ScalarResult<i16> {
    let result = (a as i16) * (b as i16);
    if result < -128 || result > 127 {
        ScalarResult(Err("attempt to multiply with overflow"))
    } else {
        ScalarResult(Ok(result))
    }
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
        assert_eq!(sum(100, 50).unwrap(), 150u16);
        // This should now error since 255 + 255 > 255
        assert!(sum(255, 255).is_err());
    }

    #[test]
    fn test_diff() {
        assert_eq!(diff(0, 0).unwrap(), 0i32);
        assert_eq!(diff(100, 50).unwrap(), 50i32);
        assert_eq!(diff(-100, 50).unwrap(), -150i32);
        // These should now error since results are outside i16 range
        assert!(diff(32767, -32768).is_err()); // result would be 65535
        assert!(diff(-32768, 32767).is_err()); // result would be -65535
    }

    #[test]
    fn test_pro() {
        assert_eq!(pro(0, 0).unwrap(), 0i16);
        assert_eq!(pro(10, 5).unwrap(), 50i16);
        assert_eq!(pro(-128, 1).unwrap(), -128i16);
        // This should now error since 127 * 127 = 16129 > 127
        assert!(pro(127, 127).is_err());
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
        // Test cases that should produce errors based on main.rs comments
        assert!(sum(1, 255).is_err()); // 1 + 255 = 256 > 255 (u8 max)
        assert!(pro(-128, 2).is_err()); // -128 * 2 = -256 < -128 (i8 min)
        assert!(diff(-32768, 32766).is_err()); // -32768 - 32766 = -65534 < -32768 (i16 min)
    }
}
