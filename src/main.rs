mod matrix;
use crate::matrix::Matrix;

fn main() {
    let matrix = Matrix::new(1.1, 1.5, 2.1, 2.5);

    println!("Matrix\n{}", matrix);
    println!("Transpose\n{}", matrix.transpose());
}
