use crate::complex::def::Complex;
use core::ops::Add;
impl<T: Add<T, Output = T>> Add<Self> for Complex<T> {
    type Output = Self;
    fn add(mut self, rhs: Self) -> Self::Output {
        self.re = self.re + rhs.re;
        self.im = self.im + rhs.im;
        self
    }
}
