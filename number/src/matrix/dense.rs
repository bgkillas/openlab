use core::marker::PhantomData;
use core::ptr::NonNull;
#[derive(Default, Clone, PartialEq, Debug)]
pub struct Matrix<T> {
    pub elems: Vec<T>,
    pub dim: MatrixDimension,
}
#[derive(Default, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub struct MatrixDimension {
    pub width: usize,
    pub height: usize,
}
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub struct MatrixIndex {
    pub col: usize,
    pub row: usize,
}
impl MatrixDimension {
    pub fn size(self) -> usize {
        self.width * self.height
    }
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }
    pub fn index(self, index: MatrixIndex) -> Option<usize> {
        let n = index.row * self.width + index.col;
        (index.col < self.width && index.row < self.height).then_some(n)
    }
}
impl MatrixIndex {
    pub fn new(col: usize, row: usize) -> Self {
        Self { col, row }
    }
}
impl<T> Matrix<T> {
    pub fn size(&self) -> usize {
        self.dim.size()
    }
    pub fn width(&self) -> usize {
        self.dim.width
    }
    pub fn height(&self) -> usize {
        self.dim.height
    }
    pub fn collect<I>(dim: MatrixDimension, iter: I) -> Self
    where
        I: Iterator<Item = T>,
    {
        Self {
            elems: iter.collect(),
            dim,
        }
    }
    pub fn try_collect<I>(dim: MatrixDimension, mut iter: I) -> Option<Self>
    where
        I: Iterator<Item = Option<T>>,
    {
        Some(Self {
            elems: iter.try_collect()?,
            dim,
        })
    }
    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        self.elems.chunks_exact(self.width().max(1))
    }
    pub fn cols(&self) -> ColIter<'_, T> {
        ColIter {
            matrix: NonNull::from_ref(self),
            entry: 0,
            phantom: PhantomData,
        }
    }
}
pub struct ColIter<'a, T> {
    matrix: NonNull<Matrix<T>>,
    entry: usize,
    phantom: PhantomData<fn() -> &'a T>,
}
impl<'a, T: 'a> Iterator for ColIter<'a, T> {
    type Item = ColInnerIter<'a, T>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.entry >= unsafe { self.matrix.as_ref() }.width() {
            return None;
        }
        let iter = ColInnerIter {
            matrix: self.matrix,
            entry: self.entry,
            phantom: PhantomData,
        };
        self.entry += 1;
        Some(iter)
    }
}
pub struct ColInnerIter<'a, T> {
    matrix: NonNull<Matrix<T>>,
    entry: usize,
    phantom: PhantomData<fn() -> &'a T>,
}
impl<'a, T: 'a> Iterator for ColInnerIter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        if unsafe { self.matrix.as_ref() }.size() <= self.entry {
            return None;
        }
        let elem = &unsafe { self.matrix.as_ref() }.elems[self.entry];
        self.entry += unsafe { self.matrix.as_ref() }.width();
        Some(elem)
    }
}
