use lalgebra_scalar::Scalar;
use std::ops::{Add, Sub};

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

pub use Matrix as Wrapper;

impl<T: Scalar<Item = T> + Copy> Add for Matrix<T> {
    type Output = Option<Matrix<T>>;

    fn add(self, other: Matrix<T>) -> Self::Output {
        // Check if matrices have the same dimensions (including per-row lengths)
        if self.0.len() != other.0.len() {
            return None;
        }

        let mut result_data = Vec::new();

        for i in 0..self.0.len() {
            let a_row = &self.0[i];
            let b_row = &other.0[i];
            if a_row.len() != b_row.len() {
                return None;
            }
            let mut row = Vec::new();
            for j in 0..a_row.len() {
                // copy values (T: Copy) and add
                row.push(a_row[j] + b_row[j]);
            }
            result_data.push(row);
        }

        Some(Matrix(result_data))
    }
}

impl<T: Scalar<Item = T> + Copy> Sub for Matrix<T> {
    type Output = Option<Matrix<T>>;

    fn sub(self, other: Matrix<T>) -> Self::Output {
        // Check if matrices have the same dimensions (including per-row lengths)
        if self.0.len() != other.0.len() {
            return None;
        }

        let mut result_data = Vec::new();

        for i in 0..self.0.len() {
            let a_row = &self.0[i];
            let b_row = &other.0[i];
            if a_row.len() != b_row.len() {
                return None;
            }
            let mut row = Vec::new();
            for j in 0..a_row.len() {
                // copy values (T: Copy) and subtract
                row.push(a_row[j] - b_row[j]);
            }
            result_data.push(row);
        }

        Some(Matrix(result_data))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addition_same_dimensions() {
        let matrix = Matrix(vec![vec![8, 1], vec![9, 1]]);
        let matrix_2 = Matrix(vec![vec![1, 1], vec![1, 1]]);
        let result = matrix + matrix_2;
        assert!(result.is_some());
        let result_matrix = result.unwrap();
        assert_eq!(result_matrix.0, vec![vec![9, 2], vec![10, 2]]);
    }

    #[test]
    fn test_subtraction_same_dimensions() {
        let matrix = Matrix(vec![vec![1, 3], vec![2, 5]]);
        let matrix_2 = Matrix(vec![vec![3, 1], vec![1, 1]]);
        let result = matrix - matrix_2;
        assert!(result.is_some());
        let result_matrix = result.unwrap();
        assert_eq!(result_matrix.0, vec![vec![-2, 2], vec![1, 4]]);
    }

    #[test]
    fn test_addition_different_dimensions() {
        let matrix = Matrix(vec![vec![1, 1], vec![1, 1]]);
        let matrix_2 = Matrix(vec![vec![1, 1, 3], vec![1, 1]]);
        let result = matrix + matrix_2;
        assert!(result.is_none());
    }

    #[test]
    fn test_subtraction_different_dimensions() {
        let matrix = Matrix(vec![vec![1, 3], vec![9, 1]]);
        let matrix_2 = Matrix(vec![vec![1, 1, 3], vec![1, 1]]);
        let result = matrix - matrix_2;
        assert!(result.is_none());
    }
}
