use crate::float::arbitrary::{BigFloat, DEFAULT_PREC};
use core::iter::{Product, Sum};
use core::ops::AddAssign;
use core::ops::Neg;
use core::ops::{Add, Div, Mul, Sub};
use core::ops::{MulAssign, SubAssign};
use malachite::base::num::arithmetic::traits::{NegAssign, Pow, Reciprocal};
use malachite::float::BigExponentFloat;
impl Default for BigFloat {
    fn default() -> Self {
        Self {
            float: BigExponentFloat::default(),
            prec: DEFAULT_PREC,
        }
    }
}
impl PartialEq for BigFloat {
    fn eq(&self, other: &Self) -> bool {
        self.float == other.float
    }
}
macro_rules! impl_operator {
    ($tr:ident, $f:ident, $tra:ident, $fa:ident) => {
        impl $tr<Self> for BigFloat {
            type Output = Self;
            fn $f(self, rhs: Self) -> Self::Output {
                self.with_prec(rhs, |a, b, _| $tr::$f(a, b))
            }
        }
        impl $tr<&Self> for BigFloat {
            type Output = Self;
            fn $f(self, rhs: &Self) -> Self::Output {
                self.with_prec_ref(rhs, |a, b, _| $tr::$f(a, b))
            }
        }
        impl $tr<BigFloat> for &BigFloat {
            type Output = BigFloat;
            fn $f(self, rhs: BigFloat) -> Self::Output {
                self.with_prec_ref_val(rhs, |a, b, _| $tr::$f(a, b))
            }
        }
        impl $tr<Self> for &BigFloat {
            type Output = BigFloat;
            fn $f(self, rhs: Self) -> Self::Output {
                self.with_prec_ref_ref(rhs, |a, b, _| $tr::$f(a, b))
            }
        }
        impl $tra<Self> for BigFloat {
            fn $fa(&mut self, rhs: Self) {
                self.with_prec_mut_val(rhs, |a, b, _| $tra::$fa(a, b));
            }
        }
        impl $tra<&Self> for BigFloat {
            fn $fa(&mut self, rhs: &Self) {
                self.with_prec_mut_ref(rhs, |a, b, _| $tra::$fa(a, b));
            }
        }
    };
}
impl_operator!(Add, add, AddAssign, add_assign);
impl_operator!(Mul, mul, MulAssign, mul_assign);
impl_operator!(Sub, sub, SubAssign, sub_assign);
impl Div<Self> for BigFloat {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        self.with_prec(rhs, |a, b, p| a.div_prec(b, p).0)
    }
}
impl Div<&Self> for BigFloat {
    type Output = Self;
    fn div(self, rhs: &Self) -> Self::Output {
        self.with_prec_ref(rhs, |a, b, p| a.div_prec_val_ref(b, p).0)
    }
}
impl Div<BigFloat> for &BigFloat {
    type Output = BigFloat;
    fn div(self, rhs: BigFloat) -> Self::Output {
        self.with_prec_ref_val(rhs, |a, b, p| a.div_prec_ref_val(b, p).0)
    }
}
impl Div<Self> for &BigFloat {
    type Output = BigFloat;
    fn div(self, rhs: Self) -> Self::Output {
        self.with_prec_ref_ref(rhs, |a, b, p| a.div_prec_ref_ref(b, p).0)
    }
}
impl Neg for BigFloat {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self {
            float: -self.float,
            prec: self.prec,
        }
    }
}
impl NegAssign for BigFloat {
    fn neg_assign(&mut self) {
        self.float.neg_assign();
    }
}
impl Reciprocal for BigFloat {
    type Output = Self;
    fn reciprocal(self) -> Self::Output {
        self.with_prec_unary(|f, p| f.reciprocal_prec(p).0)
    }
}
impl Sum<Self> for BigFloat {
    fn sum<I>(mut iter: I) -> Self
    where
        I: Iterator<Item = Self>,
    {
        let first = iter.next().unwrap_or_default();
        iter.fold(first, |sum, b| sum + b)
    }
}
impl Product<Self> for BigFloat {
    fn product<I>(mut iter: I) -> Self
    where
        I: Iterator<Item = Self>,
    {
        let first = iter.next().unwrap_or_default();
        iter.fold(first, |sum, b| sum * b)
    }
}
impl Pow<i64> for BigFloat {
    type Output = Self;
    fn pow(self, exp: i64) -> Self::Output {
        self.with_prec_unary(|v, p| v.pow_s_prec(exp, p * exp.unsigned_abs()).0)
    }
}
impl From<i64> for BigFloat {
    fn from(value: i64) -> Self {
        Self {
            float: BigExponentFloat::from(value),
            prec: 64,
        }
    }
}
