use lalgebra_scalar::Scalar;
use matrix::Matrix;
use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, PartialEq)]
pub struct Wrapper<T, const R: usize, const C: usize>(pub Matrix<T, R, C>);

impl<T, const R: usize, const C: usize> From<[[T; C]; R]> for Wrapper<T, R, C> {
    fn from(data: [[T; C]; R]) -> Self {
        Wrapper(Matrix(data))
    }
}

impl<T, const R: usize, const C: usize> Add for Wrapper<T, R, C>
where
    T: Scalar<Item = T> + Copy,
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let mut data = [[T::zero(); C]; R];
        for r in 0..R {
            for c in 0..C {
                data[r][c] = self.0 .0[r][c] + rhs.0 .0[r][c];
            }
        }
        Wrapper(Matrix(data))
    }
}

impl<T, const R: usize, const C: usize> Sub for Wrapper<T, R, C>
where
    T: Scalar<Item = T> + Copy,
{
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        let mut data = [[T::zero(); C]; R];
        for r in 0..R {
            for c in 0..C {
                data[r][c] = self.0 .0[r][c] - rhs.0 .0[r][c];
            }
        }
        Wrapper(Matrix(data))
    }
}

impl<T, const R: usize, const C: usize, const K: usize> Mul<Wrapper<T, C, K>>
    for Wrapper<T, R, C>
where
    T: Scalar<Item = T> + Copy,
{
    type Output = Wrapper<T, R, K>;

    fn mul(self, rhs: Wrapper<T, C, K>) -> Self::Output {
        let mut data = [[T::zero(); K]; R];
        for i in 0..R {
            for j in 0..K {
                let mut sum = T::zero();
                for k in 0..C {
                    sum = sum + self.0 .0[i][k] * rhs.0 .0[k][j];
                }
                data[i][j] = sum;
            }
        }
        Wrapper(Matrix(data))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addition_same_dimensions() {
        let result = Wrapper::from([[8, 1], [9, 1]]) + Wrapper::from([[1, 1], [1, 1]]);
        assert_eq!(result, Wrapper::from([[9, 2], [10, 2]]));
    }

    #[test]
    fn test_subtraction_same_dimensions() {
        let result = Wrapper::from([[1, 3], [2, 5]]) - Wrapper::from([[3, 1], [1, 1]]);
        assert_eq!(result, Wrapper::from([[-2, 2], [1, 4]]));
    }

    #[test]
    fn test_multiplication() {
        let result = Wrapper::from([[1, 2], [3, 4]]) * Wrapper::from([[5, 6], [7, 8]]);
        assert_eq!(result, Wrapper::from([[19, 22], [43, 50]]));
    }
}
