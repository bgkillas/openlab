#[derive(Clone, PartialEq, Debug)]
pub struct Matrix<T> {
    pub elems: Vec<T>,
    pub width: usize,
    pub height: usize,
}
impl<T> Matrix<T> {
    pub fn size(&self) -> usize {
        self.width * self.height
    }
    pub fn dim(&self) -> (usize, usize) {
        (self.width, self.height)
    }
}
