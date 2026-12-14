#[derive(Clone, PartialEq, Debug, Default)]
pub struct Complex<T> {
    pub re: T,
    pub im: T,
}
impl<T> Complex<T> {
    pub fn new(re: T, im: T) -> Self {
        Self { re, im }
    }
    pub fn swap(self) -> Self {
        Self::new(self.im, self.re)
    }
}
impl<T: Default> Complex<T> {
    pub fn real(re: T) -> Self {
        Self {
            re,
            im: T::default(),
        }
    }
    pub fn imag(im: T) -> Self {
        Self {
            re: T::default(),
            im,
        }
    }
}
