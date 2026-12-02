#[derive(Clone, PartialEq, Debug)]
pub struct Matrix<T> {
    pub elems: Vec<T>,
    pub dim: Dimension,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Dimension {
    pub width: usize,
    pub height: usize,
}
impl Dimension {
    pub fn size(self) -> usize {
        self.width * self.height
    }
}
impl<T> Matrix<T> {
    pub fn size(&self) -> usize {
        self.dim.size()
    }
    pub fn collect<I>(dim: Dimension, iter: I) -> Self
    where
        I: Iterator<Item = T>,
    {
        Self {
            elems: iter.collect(),
            dim,
        }
    }
    pub fn try_collect<I>(dim: Dimension, mut iter: I) -> Option<Self>
    where
        I: Iterator<Item = Option<T>>,
    {
        Some(Self {
            elems: iter.try_collect()?,
            dim,
        })
    }
}
