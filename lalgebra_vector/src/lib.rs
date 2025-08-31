use lalgebra_scalar::Scalar;
use std::ops::Add;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Vector<T: Scalar<Item = T>>(pub Vec<T>);

impl<T: Scalar<Item = T>> Add for Vector<T> {
    type Output = Option<Vector<T>>;

    fn add(self, other: Vector<T>) -> Option<Vector<T>> {
        if self.0.len() != other.0.len() {
            return None;
        }
        
        let result: Vec<T> = self.0
            .into_iter()
            .zip(other.0.into_iter())
            .map(|(a, b)| a + b)
            .collect();
        Some(Vector(result))
    }
}

impl<T: Scalar<Item = T>> Vector<T> {
    pub fn new() -> Self {
        Vector(Vec::new())
    }

    pub fn dot(&self, other: &Self) -> Option<T> {
        if self.0.len() != other.0.len() {
            return None;
        }
        
        if self.0.is_empty() {
            return Some(T::zero());
        }
        
        let mut result = T::zero();
        for (a, b) in self.0.iter().zip(other.0.iter()) {
            result = result + (*a * *b);
        }
        
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vector_new() {
        let vector: Vector<i32> = Vector::new();
        assert_eq!(vector.0, Vec::<i32>::new());
    }

    #[test]
    fn test_vector_dot_product() {
        let vector_1: Vector<i64> = Vector(vec![1, 3, -5]);
        let vector_2: Vector<i64> = Vector(vec![4, -2, -1]);
        
        // 1*4 + 3*(-2) + (-5)*(-1) = 4 - 6 + 5 = 3
        assert_eq!(vector_1.dot(&vector_2), Some(3));
    }

    #[test]
    fn test_vector_dot_product_different_lengths() {
        let vector_1: Vector<i32> = Vector(vec![1, 2, 3]);
        let vector_2: Vector<i32> = Vector(vec![4, 5]);
        
        assert_eq!(vector_1.dot(&vector_2), None);
    }

    #[test]
    fn test_vector_dot_product_empty() {
        let vector_1: Vector<i32> = Vector(vec![]);
        let vector_2: Vector<i32> = Vector(vec![]);
        
        assert_eq!(vector_1.dot(&vector_2), Some(0));
    }

    #[test]
    fn test_vector_addition() {
        let vector_1: Vector<i64> = Vector(vec![1, 3, -5]);
        let vector_2: Vector<i64> = Vector(vec![4, -2, -1]);
        
        let result = vector_1 + vector_2;
        assert_eq!(result, Some(Vector(vec![5, 1, -6])));
    }

    #[test]
    fn test_vector_addition_different_lengths() {
        let vector_1: Vector<i32> = Vector(vec![1, 2, 3]);
        let vector_2: Vector<i32> = Vector(vec![4, 5]);
        
        let result = vector_1 + vector_2;
        assert_eq!(result, None); // None for mismatched lengths
    }

    #[test]
    fn test_vector_traits() {
        let vector_1: Vector<i32> = Vector(vec![1, 2, 3]);
        let vector_2 = vector_1.clone(); // Clone
        
        assert_eq!(vector_1, vector_2); // PartialEq
        println!("{:?}", vector_1); // Debug
    }

    #[test]
    fn test_vector_with_floats() {
        let vector_1: Vector<f64> = Vector(vec![1.5, 2.5]);
        let vector_2: Vector<f64> = Vector(vec![2.0, 3.0]);
        
        // 1.5*2.0 + 2.5*3.0 = 3.0 + 7.5 = 10.5
        assert_eq!(vector_1.dot(&vector_2), Some(10.5));
        
        let result = vector_1 + vector_2;
        assert_eq!(result, Some(Vector(vec![3.5, 5.5])));
    }
}
