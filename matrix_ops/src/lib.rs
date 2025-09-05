use lalgebra_scalar::Scalar;
use matrix::Matrix as MatrixOrig;
use std::ops::{Add, Sub};

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix<T>(pub MatrixOrig<T>);

impl<T: Scalar<Item = T> + Copy> Add for Matrix<T> {
    type Output = Option<Matrix<T>>;

    fn add(self, other: Matrix<T>) -> Self::Output {
        // Check if matrices have the same dimensions
        if self.0.rows() != other.0.rows() || self.0.cols() != other.0.cols() {
            return None;
        }

        let mut result_data = Vec::new();

        for i in 0..self.0.rows() {
            let mut row = Vec::new();
            for j in 0..self.0.cols() {
                // Get elements from both matrices and add them
                let self_elem = self.0.get(i, j)?;
                let other_elem = other.0.get(i, j)?;
                row.push(*self_elem + *other_elem);
            }
            result_data.push(row);
        }

        Some(Matrix(MatrixOrig(result_data)))
    }
}

impl<T: Scalar<Item = T> + Copy> Sub for Matrix<T> {
    type Output = Option<Matrix<T>>;

    fn sub(self, other: Matrix<T>) -> Self::Output {
        // Check if matrices have the same dimensions
        if self.0.rows() != other.0.rows() || self.0.cols() != other.0.cols() {
            return None;
        }

        let mut result_data = Vec::new();

        for i in 0..self.0.rows() {
            let mut row = Vec::new();
            for j in 0..self.0.cols() {
                // Get elements from both matrices and subtract them
                let self_elem = self.0.get(i, j)?;
                let other_elem = other.0.get(i, j)?;
                row.push(*self_elem - *other_elem);
            }
            result_data.push(row);
        }

        Some(Matrix(MatrixOrig(result_data)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addition_same_dimensions() {
        let matrix = Matrix(MatrixOrig(vec![vec![8, 1], vec![9, 1]]));
        let matrix_2 = Matrix(MatrixOrig(vec![vec![1, 1], vec![1, 1]]));
        let result = matrix + matrix_2;
        assert!(result.is_some());
        let result_matrix = result.unwrap();
        assert_eq!(result_matrix.0.0, vec![vec![9, 2], vec![10, 2]]);
    }

    #[test]
    fn test_subtraction_same_dimensions() {
        let matrix = Matrix(MatrixOrig(vec![vec![1, 3], vec![2, 5]]));
        let matrix_2 = Matrix(MatrixOrig(vec![vec![3, 1], vec![1, 1]]));
        let result = matrix - matrix_2;
        assert!(result.is_some());
        let result_matrix = result.unwrap();
        assert_eq!(result_matrix.0.0, vec![vec![-2, 2], vec![1, 4]]);
    }

    #[test]
    fn test_addition_different_dimensions() {
        let matrix = Matrix(MatrixOrig(vec![vec![1, 1], vec![1, 1]]));
        let matrix_2 = Matrix(MatrixOrig(vec![vec![1, 1, 3], vec![1, 1]]));
        let result = matrix + matrix_2;
        assert!(result.is_none());
    }

    #[test]
    fn test_subtraction_different_dimensions() {
        let matrix = Matrix(MatrixOrig(vec![vec![1, 3], vec![9, 1]]));
        let matrix_2 = Matrix(MatrixOrig(vec![vec![1, 1, 3], vec![1, 1]]));
        let result = matrix - matrix_2;
        assert!(result.is_none());
    }
}
