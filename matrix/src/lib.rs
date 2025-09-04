#[derive(Debug, PartialEq)]
pub struct Matrix<T> {
    rows: usize,
    cols: usize,
    data: Vec<T>,
}

impl<T> Matrix<T> {
    // Constructor for creating a Matrix directly from a Vec<Vec<T>>
    pub fn new(data: Vec<Vec<T>>) -> Self {
        let rows = data.len();
        // Handle empty vector case
        let cols = if rows > 0 { data[0].len() } else { 0 };
        let mut flat_data = Vec::with_capacity(rows * cols);
        
        for row in data {
            // Ensure all rows have the same length
            assert_eq!(row.len(), cols, "All rows must have the same length");
            flat_data.extend(row);
        }
        
        Matrix { rows, cols, data: flat_data }
    }
}

impl<T: Clone + Default> Matrix<T> {
    // Create a new matrix with the specified dimensions
    pub fn new_default(rows: usize, cols: usize) -> Self {
        let data = vec![T::default(); rows * cols];
        Matrix { rows, cols, data }
    }

    // Create a matrix from a 2D vector
    pub fn from_vec(data: Vec<Vec<T>>) -> Self {
        Matrix::new(data)
    }

    // Get the number of rows
    pub fn rows(&self) -> usize {
        self.rows
    }

    // Get the number of columns
    pub fn cols(&self) -> usize {
        self.cols
    }

    // Get a reference to an element at (row, col)
    pub fn get(&self, row: usize, col: usize) -> Option<&T> {
        if row < self.rows && col < self.cols {
            Some(&self.data[row * self.cols + col])
        } else {
            None
        }
    }

    // Get a mutable reference to an element at (row, col)
    pub fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut T> {
        if row < self.rows && col < self.cols {
            Some(&mut self.data[row * self.cols + col])
        } else {
            None
        }
    }

    // Set an element at (row, col)
    pub fn set(&mut self, row: usize, col: usize, value: T) -> bool {
        if row < self.rows && col < self.cols {
            self.data[row * self.cols + col] = value;
            true
        } else {
            false
        }
    }

    // Convert to a 2D vector
    pub fn to_vec(&self) -> Vec<Vec<T>> 
    where 
        T: Clone
    {
        let mut result = Vec::with_capacity(self.rows);
        for i in 0..self.rows {
            let mut row = Vec::with_capacity(self.cols);
            for j in 0..self.cols {
                row.push(self.data[i * self.cols + j].clone());
            }
            result.push(row);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_matrix() {
        let matrix: Matrix<i32> = Matrix::new_default(2, 3);
        assert_eq!(matrix.rows(), 2);
        assert_eq!(matrix.cols(), 3);
        assert_eq!(matrix.get(0, 0), Some(&0));
        assert_eq!(matrix.get(1, 2), Some(&0));
        assert_eq!(matrix.get(2, 0), None);
    }

    #[test]
    fn test_from_vec() {
        let data = vec![
            vec![1, 2, 3],
            vec![4, 5, 6],
        ];
        let matrix = Matrix::from_vec(data);
        assert_eq!(matrix.rows(), 2);
        assert_eq!(matrix.cols(), 3);
        assert_eq!(matrix.get(0, 0), Some(&1));
        assert_eq!(matrix.get(1, 2), Some(&6));
    }

    #[test]
    fn test_get_and_set() {
        let mut matrix: Matrix<i32> = Matrix::new_default(2, 2);
        assert_eq!(matrix.get(0, 0), Some(&0));
        
        matrix.set(0, 0, 42);
        assert_eq!(matrix.get(0, 0), Some(&42));
        
        assert_eq!(matrix.set(2, 0, 10), false);
    }

    #[test]
    fn test_get_mut() {
        let mut matrix: Matrix<i32> = Matrix::new_default(2, 2);
        if let Some(element) = matrix.get_mut(0, 0) {
            *element = 99;
        }
        assert_eq!(matrix.get(0, 0), Some(&99));
    }

    #[test]
    fn test_to_vec() {
        let mut matrix: Matrix<i32> = Matrix::new_default(2, 3);
        matrix.set(0, 0, 1);
        matrix.set(0, 1, 2);
        matrix.set(0, 2, 3);
        matrix.set(1, 0, 4);
        matrix.set(1, 1, 5);
        matrix.set(1, 2, 6);
        
        let vec_data = matrix.to_vec();
        assert_eq!(vec_data, vec![
            vec![1, 2, 3],
            vec![4, 5, 6],
        ]);
    }
    
    #[test]
    fn test_new_from_vec_directly() {
        let data = vec![
            vec![1, 2, 3],
            vec![4, 5, 6],
        ];
        let matrix = Matrix::new(data);
        assert_eq!(matrix.rows(), 2);
        assert_eq!(matrix.cols(), 3);
        assert_eq!(matrix.get(0, 0), Some(&1));
        assert_eq!(matrix.get(1, 2), Some(&6));
    }
}