use crate::float::arbitrary::BigFloat;
use core::ops::AddAssign;
use core::ops::{Add, Div, Mul, Sub};
impl PartialEq for BigFloat {
    fn eq(&self, other: &Self) -> bool {
        self.float == other.float
    }
}
impl Mul for BigFloat {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        self.with_prec(rhs, |a, b, _| a * b)
    }
}
impl Sub for BigFloat {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        self.with_prec(rhs, |a, b, _| a - b)
    }
}
impl Add for BigFloat {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        self.with_prec(rhs, |a, b, _| a + b)
    }
}
impl Div for BigFloat {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        self.with_prec(rhs, |a, b, p| a.div_prec(b, p).0)
    }
}

impl<'a> AddAssign<&'a Self> for BigFloat {
    fn add_assign(&mut self, rhs: &'a Self) {
        self.with_prec_mut_ref(rhs, |a, b, _| *a += b);
    }
}
