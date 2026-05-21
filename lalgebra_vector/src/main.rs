use lalgebra_vector::*;

fn main() {
    let vector_1: Vector<i64> = Vector(vec![1, 3, -5]);
    let vector_2: Vector<i64> = Vector(vec![4, -2, -1]);
    println!("{:?}", vector_1.clone().dot(vector_2.clone()));
    println!("{:?}", vector_1 + vector_2);
}
