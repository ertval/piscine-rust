use matrix::*;

fn main() {
    // Create a new 3x3 matrix with default values (0 for u32)
    let mut m: Matrix<u32> = Matrix::new_default(3, 3);
    
    println!("New 3x3 matrix:");
    print_matrix(&m);
    
    // Set some values
    m.set(0, 0, 1);
    m.set(0, 1, 2);
    m.set(0, 2, 3);
    m.set(1, 0, 4);
    m.set(1, 1, 5);
    m.set(1, 2, 6);
    m.set(2, 0, 7);
    m.set(2, 1, 8);
    m.set(2, 2, 9);
    
    println!("\nMatrix after setting values:");
    print_matrix(&m);
    
    // Create a matrix from a 2D vector
    let data = vec![
        vec![10, 20, 30],
        vec![40, 50, 60],
        vec![70, 80, 90],
    ];
    let m2 = Matrix::from_vec(data);
    
    println!("\nMatrix created from 2D vector:");
    print_matrix(&m2);
    
    // Access individual elements
    if let Some(value) = m.get(1, 1) {
        println!("\nElement at (1,1): {}", value);
    }
    
    // Modify an element through mutable reference
    if let Some(element) = m.get_mut(0, 0) {
        *element = 99;
    }
    
    println!("\nMatrix after modifying element at (0,0) to 99:");
    print_matrix(&m);
    
    // Convert back to 2D vector
    let vec_data = m.to_vec();
    println!("\nMatrix as 2D vector: {:?}", vec_data);
}

fn print_matrix<T: std::fmt::Display + Clone + Default + lalgebra_scalar::Scalar<Item = T>>(matrix: &Matrix<T>) {
    for i in 0..matrix.rows() {
        for j in 0..matrix.cols() {
            if let Some(value) = matrix.get(i, j) {
                print!("{} ", value);
            }
        }
        println!();
    }
}