use std::fmt;

#[derive(Debug)]
pub struct Matrix(f32, f32, f32, f32);

impl Matrix {
    pub fn new(a: f32, b: f32, c: f32, d: f32) -> Matrix {
        return Matrix(a, b, c, d);
    }

    pub fn transpose(&self) -> Matrix {
        return Matrix(self.0, self.2, self.1, self.3);
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})\n({}, {})", self.0, self.1, self.2, self.3)
    }
}
