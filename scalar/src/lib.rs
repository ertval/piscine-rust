pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

// sum: inputs are 0..=255 (u8). The sum can be up to 510 so return u16.
pub fn sum(a: u8, b: u8) -> u16 {
    // Use checked arithmetic and panic with a descriptive message on overflow
    (a as u16).checked_add(b as u16).expect("attempt to add with overflow")
}

// diff: inputs are in range -32768..=32767 (i16). The difference can go beyond i16,
// so use i32 for the result.
pub fn diff(a: i16, b: i16) -> i32 {
    // Use checked arithmetic and panic with a descriptive message on overflow
    (a as i32).checked_sub(b as i32).expect("attempt to subtract with overflow")
}

// pro: inputs are -128..=127 (i8). The product fits in i16.
pub fn pro(a: i8, b: i8) -> i16 {
    // Use checked arithmetic and panic with a descriptive message on overflow
    (a as i16).checked_mul(b as i16).expect("attempt to multiply with overflow")
}

// quo: quotient of two 32-bit values (integer division)
// quo: quotient of two 32-bit floating-point values (use f64 for caller convenience)
pub fn quo(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        panic!("attempt to divide by zero");
    }
    if a.is_nan() || b.is_nan() {
        panic!("NaN argument in division");
    }
    a / b
}

// rem: remainder of division between two 32-bit floating-point values
pub fn rem(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        panic!("attempt to divide by zero");
    }
    if a.is_nan() || b.is_nan() {
        panic!("NaN argument in remainder operation");
    }
    a % b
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
        assert_eq!(sum(0, 0), 0u16);
        assert_eq!(sum(255, 0), 255u16);
        assert_eq!(sum(255, 255), 510u16);
    }

    #[test]
    fn test_diff() {
        assert_eq!(diff(0, 0), 0i32);
        assert_eq!(diff(32767, -32768), 65535i32);
        assert_eq!(diff(-32768, 32767), -65535i32);
    }

    #[test]
    fn test_pro() {
        assert_eq!(pro(0, 0), 0i16);
        assert_eq!(pro(127, 127), 16129i16);
        assert_eq!(pro(-128, 1), -128i16);
    }

    #[test]
    fn test_quo_rem() {
        let eps = 1e-12;
        assert!((quo(10.0, 2.0) - 5.0).abs() < eps);
        assert!((rem(10.0, 3.0) - 1.0).abs() < eps);
        assert!((quo(-7.0, 3.0) - (-7.0 / 3.0)).abs() < eps);
        assert!((rem(-7.0, 3.0) - (-7.0 % 3.0)).abs() < eps);
    }

    #[test]
    #[should_panic(expected = "attempt to divide by zero")]
    fn test_quo_div_by_zero() {
        quo(1.0, 0.0);
    }

    #[test]
    #[should_panic(expected = "attempt to divide by zero")]
    fn test_rem_div_by_zero() {
        rem(1.0, 0.0);
    }
}
