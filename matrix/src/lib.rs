use lalgebra_scalar::Scalar;

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix<T, const R: usize, const C: usize>(pub [[T; C]; R]);

impl<T, const R: usize, const C: usize> Matrix<T, R, C>
where
    T: Scalar<Item = T> + Copy,
{
    /// Returns an `R x C` matrix filled with zeros.
    pub fn zero() -> Self {
        Matrix([[T::zero(); C]; R])
    }

    /// Returns the identity matrix of size `R x C`.
    /// For non-square matrices the diagonal up to `min(R, C)` is set to one.
    pub fn identity() -> Self {
        let mut m = [[T::zero(); C]; R];
        let min = if R < C { R } else { C };
        for i in 0..min {
            m[i][i] = T::one();
        }
        Matrix(m)
    }

    /// Number of rows
    pub fn rows(&self) -> usize {
        R
    }

    /// Number of columns
    pub fn cols(&self) -> usize {
        C
    }

    /// Get reference to element
    pub fn get(&self, row: usize, col: usize) -> Option<&T> {
        if row < R && col < C {
            Some(&self.0[row][col])
        } else {
            None
        }
    }

    /// Get mutable reference to element
    pub fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut T> {
        if row < R && col < C {
            Some(&mut self.0[row][col])
        } else {
            None
        }
    }

    /// Set element at (row, col). Returns true if set, false if out of bounds.
    pub fn set(&mut self, row: usize, col: usize, value: T) -> bool {
        if row < R && col < C {
            self.0[row][col] = value;
            true
        } else {
            false
        }
    }

    /// Convert to owned 2D vector (clones elements)
    pub fn to_vec(&self) -> Vec<Vec<T>>
    where
        T: Clone,
    {
        let mut out = Vec::with_capacity(R);
        for r in 0..R {
            let mut row = Vec::with_capacity(C);
            for c in 0..C {
                row.push(self.0[r][c].clone());
            }
            out.push(row);
        }
        out
    }

    /// Create a matrix from a 2D vector if dimensions match
    pub fn from_vec(data: Vec<Vec<T>>) -> Option<Self>
    where
        T: Clone,
    {
        if data.len() != R {
            return None;
        }
        for row in &data {
            if row.len() != C {
                return None;
            }
        }

        let arr = std::array::from_fn(|r| std::array::from_fn(|c| data[r][c].clone()));
        Some(Matrix(arr))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_1x1() {
        let m: Matrix<i32, 1, 1> = Matrix::zero();
        assert_eq!(m.rows(), 1);
        assert_eq!(m.cols(), 1);
        assert_eq!(m.0[0][0], 0);
    }

    #[test]
    fn test_zero_matrix() {
        let m = Matrix::<f64, 2, 3>::zero();
        assert_eq!(m.rows(), 2);
        assert_eq!(m.cols(), 3);
        for r in 0..m.rows() {
            for c in 0..m.cols() {
                assert_eq!(m.0[r][c], 0.0);
            }
        }
    }

    #[test]
    fn test_identity() {
        let id = Matrix::<i32, 3, 3>::identity();
        assert_eq!(id.rows(), 3);
        for i in 0..3 {
            for j in 0..3 {
                let expected = if i == j { 1 } else { 0 };
                assert_eq!(id.0[i][j], expected);
            }
        }
    }
}