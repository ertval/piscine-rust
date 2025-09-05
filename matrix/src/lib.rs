use lalgebra_scalar::Scalar;

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl<T: Scalar<Item = T>> Matrix<T> {
    /// Returns a 1 x 1 matrix containing a zero value for the scalar type.
    pub fn new() -> Matrix<T> {
        Matrix(vec![vec![T::zero()]])
    }

    /// Returns a `row x col` matrix filled with zeros.
    pub fn zero(row: usize, col: usize) -> Matrix<T> {
        let mut data: Vec<Vec<T>> = Vec::with_capacity(row);
        for _ in 0..row {
            data.push(vec![T::zero(); col]);
        }
        Matrix(data)
    }

    /// Returns the identity matrix of size `n`.
    /// The identity has `one` on the diagonal and `zero` elsewhere.
    pub fn identity(n: usize) -> Matrix<T> {
        let mut m = Self::zero(n, n);
        for i in 0..n {
            if let Some(row) = m.0.get_mut(i) {
                if i < row.len() {
                    row[i] = T::one();
                }
            }
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_is_1x1_zero() {
        let m: Matrix<i32> = Matrix::new();
        assert_eq!(m.0.len(), 1);
        assert_eq!(m.0[0].len(), 1);
        assert_eq!(m.0[0][0], 0);
    }

    #[test]
    fn test_zero_matrix() {
        let m = Matrix::<f64>::zero(2, 3);
        assert_eq!(m.0.len(), 2);
        assert_eq!(m.0[0].len(), 3);
        for row in m.0.iter() {
            for &v in row.iter() {
                assert_eq!(v, 0.0);
            }
        }
    }

    #[test]
    fn test_identity() {
        let id = Matrix::<i32>::identity(4);
        assert_eq!(id.0.len(), 4);
        for i in 0..4 {
            for j in 0..4 {
                let expected = if i == j { 1 } else { 0 };
                assert_eq!(id.0[i][j], expected);
            }
        }
    }
}

impl<T: Scalar<Item = T>> Matrix<T> {
    /// Create a matrix from a 2D vector
    pub fn from_vec(data: Vec<Vec<T>>) -> Self {
        Matrix(data)
    }

    /// Create a matrix filled with zeros using the scalar zero value
    pub fn new_default(rows: usize, cols: usize) -> Self {
        Matrix(vec![vec![T::zero(); cols]; rows])
    }

    /// Number of rows
    pub fn rows(&self) -> usize {
        self.0.len()
    }

    /// Number of columns (0 if no rows)
    pub fn cols(&self) -> usize {
        if self.0.is_empty() {
            0
        } else {
            self.0[0].len()
        }
    }

    /// Get reference to element
    pub fn get(&self, row: usize, col: usize) -> Option<&T> {
        self.0.get(row).and_then(|r| r.get(col))
    }

    /// Get mutable reference to element
    pub fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut T> {
        self.0.get_mut(row).and_then(|r| r.get_mut(col))
    }

    /// Set element at (row, col). Returns true if set, false if out of bounds.
    pub fn set(&mut self, row: usize, col: usize, value: T) -> bool {
        if let Some(r) = self.0.get_mut(row) {
            if col < r.len() {
                r[col] = value;
                return true;
            }
        }
        false
    }

    /// Convert to owned 2D vector (clones elements)
    pub fn to_vec(&self) -> Vec<Vec<T>>
    where
        T: Clone,
    {
        self.0.clone()
    }
}