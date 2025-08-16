pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

// sum: inputs are 0..=255 (u8). The sum should stay within u8 range or error.
pub fn sum(a: u8, b: u8) -> u16 {
    let result = (a as u16) + (b as u16);
    if result > 255 {
        panic!("ERROR: attempt to add with overflow")
    } else {
        result
    }
}

// diff: inputs are in range -32768..=32767 (i16). The difference should stay within i16 range.
pub fn diff(a: i16, b: i16) -> i32 {
    let result = (a as i32) - (b as i32);
    if result < -32768 || result > 32767 {
        panic!("ERROR: attempt to subtract with overflow")
    } else {
        result
    }
}

// pro: inputs are -128..=127 (i8). The product should stay within i8 range.
pub fn pro(a: i8, b: i8) -> i16 {
    let result = (a as i16) * (b as i16);
    if result < -128 || result > 127 {
        panic!("ERROR: attempt to multiply with overflow")
    } else {
        result
    }
}

// quo: quotient of two 32-bit values (integer division)
// quo: quotient of two 32-bit floating-point values (use f64 for caller convenience)
pub fn quo(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        panic!("ERROR: attempt to divide by zero");
    }
    if a.is_nan() || b.is_nan() {
        panic!("ERROR: NaN argument in division");
    }
    a / b
}

// rem: remainder of division between two 32-bit floating-point values
pub fn rem(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        panic!("ERROR: attempt to divide by zero");
    }
    if a.is_nan() || b.is_nan() {
        panic!("ERROR: NaN argument in remainder operation");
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
        assert_eq!(sum(100, 50), 150u16);
    }

    #[test]
    #[should_panic(expected = "ERROR: attempt to add with overflow")]
    fn test_sum_overflow() {
        sum(255, 255); // This should panic since 255 + 255 > 255
    }

    #[test]
    fn test_diff() {
        assert_eq!(diff(0, 0), 0i32);
        assert_eq!(diff(100, 50), 50i32);
        assert_eq!(diff(-100, 50), -150i32);
    }

    #[test]
    #[should_panic(expected = "ERROR: attempt to subtract with overflow")]
    fn test_diff_overflow1() {
        diff(32767, -32768); // result would be 65535
    }

    #[test]
    #[should_panic(expected = "ERROR: attempt to subtract with overflow")]
    fn test_diff_overflow2() {
        diff(-32768, 32767); // result would be -65535
    }

    #[test]
    fn test_pro() {
        assert_eq!(pro(0, 0), 0i16);
        assert_eq!(pro(10, 5), 50i16);
        assert_eq!(pro(-128, 1), -128i16);
    }

    #[test]
    #[should_panic(expected = "ERROR: attempt to multiply with overflow")]
    fn test_pro_overflow() {
        pro(127, 127); // This should panic since 127 * 127 = 16129 > 127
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
    #[should_panic(expected = "ERROR: attempt to divide by zero")]
    fn test_quo_div_by_zero() {
        quo(1.0, 0.0);
    }

    #[test]
    #[should_panic(expected = "ERROR: attempt to divide by zero")]
    fn test_rem_div_by_zero() {
        rem(1.0, 0.0);
    }

    #[test]
    #[should_panic(expected = "ERROR: attempt to add with overflow")]
    fn test_sum_overflow_case() {
        sum(1, 255); // 1 + 255 = 256 > 255 (u8 max)
    }

    #[test]
    #[should_panic(expected = "ERROR: attempt to multiply with overflow")]
    fn test_pro_overflow_case() {
        pro(-128, 2); // -128 * 2 = -256 < -128 (i8 min)
    }

    #[test]
    #[should_panic(expected = "ERROR: attempt to subtract with overflow")]
    fn test_diff_overflow_case() {
        diff(-32768, 32766); // -32768 - 32766 = -65534 < -32768 (i16 min)
    }
}
