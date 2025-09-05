use matrix::Matrix as MatrixOrig;
use matrix_ops::Matrix;

fn main() {
    let matrix = Matrix(MatrixOrig(vec![vec![8, 1], vec![9, 1]]));
    let matrix_2 = Matrix(MatrixOrig(vec![vec![1, 1], vec![1, 1]]));
    println!("{:?}", matrix + matrix_2);

    let matrix = Matrix(MatrixOrig(vec![vec![1, 3], vec![2, 5]]));
    let matrix_2 = Matrix(MatrixOrig(vec![vec![3, 1], vec![1, 1]]));
    println!("{:?}", matrix - matrix_2);

    let matrix = Matrix(MatrixOrig(vec![vec![1, 1], vec![1, 1]]));
    let matrix_2 = Matrix(MatrixOrig(vec![vec![1, 1, 3], vec![1, 1]]));
    println!("{:?}", matrix - matrix_2);

    let matrix = Matrix(MatrixOrig(vec![vec![1, 3], vec![9, 1]]));
    let matrix_2 = Matrix(MatrixOrig(vec![vec![1, 1, 3], vec![1, 1]]));
    println!("{:?}", matrix + matrix_2);
}
