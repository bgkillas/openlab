use crate::complex::def::Complex;
use core::ops::Add;
use core::ops::AddAssign;
impl<T: Add<T, Output = T>> Add<Self> for Complex<T> {
    type Output = Self;
    fn add(mut self, rhs: Self) -> Self::Output {
        self.re = self.re + rhs.re;
        self.im = self.im + rhs.im;
        self
    }
}
impl<T: AddAssign<T>> AddAssign<Self> for Complex<T> {
    fn add_assign(&mut self, rhs: Self) {
        self.re += rhs.re;
        self.im += rhs.im;
    }
}
impl<'a, T: AddAssign<&'a T>> AddAssign<&'a Self> for Complex<T> {
    fn add_assign(&mut self, rhs: &'a Self) {
        self.re += &rhs.re;
        self.im += &rhs.im;
    }
}
