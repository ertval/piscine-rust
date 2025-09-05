use std::ops::Mul;

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl<T> Matrix<T> {
    pub fn number_of_cols(&self) -> usize {
        if self.number_of_rows() == 0 {
            0
        } else {
            self.0[0].len()
        }
    }

    pub fn number_of_rows(&self) -> usize {
        self.0.len()
    }

    pub fn row(&self, n: usize) -> Vec<T>
    where
        T: Clone,
    {
        self.0[n].clone()
    }

    pub fn col(&self, n: usize) -> Vec<T>
    where
        T: Clone,
    {
        self.0.iter().map(|r| r[n].clone()).collect()
    }
}

impl<T> Mul for Matrix<T>
where
    T: Clone + Default + std::ops::Add<Output = T> + std::ops::Mul<Output = T>,
{
    type Output = Option<Matrix<T>>;

    fn mul(self, rhs: Matrix<T>) -> Option<Matrix<T>> {
        let r1 = self.number_of_rows();
        let c1 = self.number_of_cols();
        let r2 = rhs.number_of_rows();
        let c2 = rhs.number_of_cols();

        if c1 != r2 {
            return None;
        }

        let mut data: Vec<Vec<T>> = vec![vec![T::default(); c2]; r1];

        for i in 0..r1 {
            for j in 0..c2 {
                let mut sum = T::default();
                for k in 0..c1 {
                    let a = self.0[i][k].clone();
                    let b = rhs.0[k][j].clone();
                    sum = sum + a * b;
                }
                data[i][j] = sum;
            }
        }

        Some(Matrix(data))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_matrix_ops() {
        let matrix: Matrix<u32> = Matrix(vec![vec![3, 6], vec![8, 0]]);
        assert_eq!(matrix.col(0), vec![3, 8]);
        assert_eq!(matrix.row(1), vec![8, 0]);

        let matrix_1: Matrix<u32> = Matrix(vec![vec![0, 1], vec![0, 0]]);
        let matrix_2: Matrix<u32> = Matrix(vec![vec![0, 0], vec![1, 0]]);
        let mult = matrix_1.clone() * matrix_2.clone();
        assert_eq!(mult, Some(Matrix(vec![vec![1, 0], vec![0, 0]])));
        assert_eq!(matrix_1.number_of_cols(), 2);
        assert_eq!(matrix_2.number_of_rows(), 2);
    }
}
