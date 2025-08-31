use std::ops::{Add, Div, Mul, Sub};

pub trait Scalar:
    Copy
    + Clone
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + PartialEq
{
    type Item;
    fn zero() -> Self::Item;
    fn one() -> Self::Item;
}

// Implementation for u32
impl Scalar for u32 {
    type Item = u32;

    fn zero() -> Self::Item {
        0
    }

    fn one() -> Self::Item {
        1
    }
}

// Implementation for u64
impl Scalar for u64 {
    type Item = u64;

    fn zero() -> Self::Item {
        0
    }

    fn one() -> Self::Item {
        1
    }
}

// Implementation for i32
impl Scalar for i32 {
    type Item = i32;

    fn zero() -> Self::Item {
        0
    }

    fn one() -> Self::Item {
        1
    }
}

// Implementation for i64
impl Scalar for i64 {
    type Item = i64;

    fn zero() -> Self::Item {
        0
    }

    fn one() -> Self::Item {
        1
    }
}

// Implementation for f32
impl Scalar for f32 {
    type Item = f32;

    fn zero() -> Self::Item {
        0.0
    }

    fn one() -> Self::Item {
        1.0
    }
}

// Implementation for f64
impl Scalar for f64 {
    type Item = f64;

    fn zero() -> Self::Item {
        0.0
    }

    fn one() -> Self::Item {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_u32_scalar() {
        assert_eq!(u32::zero(), 0u32);
        assert_eq!(u32::one(), 1u32);
    }

    #[test]
    fn test_u64_scalar() {
        assert_eq!(u64::zero(), 0u64);
        assert_eq!(u64::one(), 1u64);
    }

    #[test]
    fn test_i32_scalar() {
        assert_eq!(i32::zero(), 0i32);
        assert_eq!(i32::one(), 1i32);
    }

    #[test]
    fn test_i64_scalar() {
        assert_eq!(i64::zero(), 0i64);
        assert_eq!(i64::one(), 1i64);
    }

    #[test]
    fn test_f32_scalar() {
        assert_eq!(f32::zero(), 0.0f32);
        assert_eq!(f32::one(), 1.0f32);
    }

    #[test]
    fn test_f64_scalar() {
        assert_eq!(f64::zero(), 0.0f64);
        assert_eq!(f64::one(), 1.0f64);
    }

    #[test]
    fn test_arithmetic_operations() {
        // Test that types implementing Scalar can do arithmetic
        let a = 5i32;
        let b = 3i32;

        assert_eq!(a + b, 8i32);
        assert_eq!(a - b, 2i32);
        assert_eq!(a * b, 15i32);
        assert_eq!(a / b, 1i32);

        let x = 5.5f64;
        let y = 2.0f64;

        assert_eq!(x + y, 7.5f64);
        assert_eq!(x - y, 3.5f64);
        assert_eq!(x * y, 11.0f64);
        assert_eq!(x / y, 2.75f64);
    }

    #[test]
    fn test_copy_clone_traits() {
        let a = 42i32;
        let b = a; // Copy
        let c = a.clone(); // Clone

        assert_eq!(a, b);
        assert_eq!(a, c);
        assert_eq!(b, c);
    }
}
