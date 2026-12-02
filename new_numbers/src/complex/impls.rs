use crate::complex::def::Complex;
use core::ops::Add;
use core::ops::AddAssign;
use core::ops::Neg;
use malachite::base::num::arithmetic::traits::NegAssign;
use replace_with::replace_with_or_abort;
impl<T: Add<T, Output = T>> Add<Self> for Complex<T> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            re: self.re + rhs.re,
            im: self.im + rhs.im,
        }
    }
}
impl<T: for<'a> Add<&'a T, Output = T>> Add<&Self> for Complex<T> {
    type Output = Self;
    fn add(self, rhs: &Self) -> Self::Output {
        Self {
            re: self.re + &rhs.re,
            im: self.im + &rhs.im,
        }
    }
}
impl<T> Add<Complex<T>> for &Complex<T>
where
    for<'a> &'a T: Add<T, Output = T>,
{
    type Output = Complex<T>;
    fn add(self, rhs: Complex<T>) -> Self::Output {
        Complex {
            re: &self.re + rhs.re,
            im: &self.im + rhs.im,
        }
    }
}
impl<T> Add<Self> for &Complex<T>
where
    for<'a> &'a T: Add<&'a T, Output = T>,
{
    type Output = Complex<T>;
    fn add(self, rhs: Self) -> Self::Output {
        Complex {
            re: &self.re + &rhs.re,
            im: &self.im + &rhs.im,
        }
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
impl<T: Neg<Output = T>> Neg for Complex<T> {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self {
            re: -self.re,
            im: -self.im,
        }
    }
}
impl<T: Neg<Output = T>> NegAssign for Complex<T> {
    fn neg_assign(&mut self) {
        replace_with_or_abort(self, Neg::neg);
    }
}
