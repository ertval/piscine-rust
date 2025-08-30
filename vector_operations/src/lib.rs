use std::ops::{Add, Sub};

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ThreeDVector<T> {
    pub i: T,
    pub j: T,
    pub k: T,
}

impl<T> Add for ThreeDVector<T>
where
    T: Add<Output = T>,
{
    type Output = ThreeDVector<T>;

    fn add(self, other: ThreeDVector<T>) -> ThreeDVector<T> {
        ThreeDVector {
            i: self.i + other.i,
            j: self.j + other.j,
            k: self.k + other.k,
        }
    }
}

impl<T> Sub for ThreeDVector<T>
where
    T: Sub<Output = T>,
{
    type Output = ThreeDVector<T>;

    fn sub(self, other: ThreeDVector<T>) -> ThreeDVector<T> {
        ThreeDVector {
            i: self.i - other.i,
            j: self.j - other.j,
            k: self.k - other.k,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vector_addition() {
        let a = ThreeDVector { i: 3, j: 5, k: 2 };
        let b = ThreeDVector { i: 2, j: 7, k: 4 };
        let result = a + b;
        let expected = ThreeDVector { i: 5, j: 12, k: 6 };
        assert_eq!(result, expected);
    }

    #[test]
    fn test_vector_subtraction() {
        let a = ThreeDVector { i: 5, j: 12, k: 6 };
        let b = ThreeDVector { i: 2, j: 7, k: 4 };
        let result = a - b;
        let expected = ThreeDVector { i: 3, j: 5, k: 2 };
        assert_eq!(result, expected);
    }

    #[test]
    fn test_vector_addition_floats() {
        let a = ThreeDVector {
            i: 1.5,
            j: 2.3,
            k: 3.7,
        };
        let b = ThreeDVector {
            i: 0.5,
            j: 1.7,
            k: 1.3,
        };
        let result = a + b;
        let expected = ThreeDVector {
            i: 2.0,
            j: 4.0,
            k: 5.0,
        };
        assert_eq!(result, expected);
    }

    #[test]
    fn test_vector_subtraction_floats() {
        let a = ThreeDVector {
            i: 2.0,
            j: 4.0,
            k: 5.0,
        };
        let b = ThreeDVector {
            i: 0.5,
            j: 1.7,
            k: 1.3,
        };
        let result = a - b;
        let expected = ThreeDVector {
            i: 1.5,
            j: 2.3,
            k: 3.7,
        };
        assert_eq!(result, expected);
    }

    #[test]
    fn test_copy_clone_traits() {
        let a = ThreeDVector { i: 1, j: 2, k: 3 };
        let b = a; // Copy
        let c = a.clone(); // Clone

        assert_eq!(a, b);
        assert_eq!(a, c);
        assert_eq!(b, c);
    }
}
