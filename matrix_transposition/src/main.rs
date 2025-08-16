use matrix_transposition::*;

fn main() {
    let matrix = Matrix((1, 3), (4, 5));
    println!("Original matrix {:?}", matrix);
    println!("Transpose matrix {:?}", transpose(matrix));
}

// And its output:
// $ cargo run
// Original matrix Matrix((1, 3), (4, 5))
// Transpose matrix Matrix((1, 4), (3, 5))
// $