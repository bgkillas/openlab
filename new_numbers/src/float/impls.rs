use crate::float::arbitrary::BigFloat;
use core::ops::AddAssign;
use core::ops::Neg;
use core::ops::{Add, Div, Mul, Sub};
use malachite::base::num::arithmetic::traits::{MulAddMul, MulSubMul, NegAssign};
impl PartialEq for BigFloat {
    fn eq(&self, other: &Self) -> bool {
        self.float == other.float
    }
}
impl Mul<Self> for BigFloat {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        self.with_prec(rhs, |a, b, _| Mul::mul(a, b))
    }
}
impl Sub<Self> for BigFloat {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        self.with_prec(rhs, |a, b, _| Sub::sub(a, b))
    }
}
impl Add<Self> for BigFloat {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        self.with_prec(rhs, |a, b, _| Add::add(a, b))
    }
}
impl Div<Self> for BigFloat {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        self.with_prec(rhs, |a, b, p| a.div_prec(b, p).0)
    }
}
impl Mul<&Self> for BigFloat {
    type Output = Self;
    fn mul(self, rhs: &Self) -> Self::Output {
        self.with_prec_ref(rhs, |a, b, _| Mul::mul(a, b))
    }
}
impl Sub<&Self> for BigFloat {
    type Output = Self;
    fn sub(self, rhs: &Self) -> Self::Output {
        self.with_prec_ref(rhs, |a, b, _| Sub::sub(a, b))
    }
}
impl Add<&Self> for BigFloat {
    type Output = Self;
    fn add(self, rhs: &Self) -> Self::Output {
        self.with_prec_ref(rhs, |a, b, _| Add::add(a, b))
    }
}
impl Div<&Self> for BigFloat {
    type Output = Self;
    fn div(self, rhs: &Self) -> Self::Output {
        self.with_prec_ref(rhs, |a, b, p| a.div_prec_val_ref(b, p).0)
    }
}
impl Mul<BigFloat> for &BigFloat {
    type Output = BigFloat;
    fn mul(self, rhs: BigFloat) -> Self::Output {
        self.with_prec_ref_val(rhs, |a, b, _| Mul::mul(a, b))
    }
}
impl Sub<BigFloat> for &BigFloat {
    type Output = BigFloat;
    fn sub(self, rhs: BigFloat) -> Self::Output {
        self.with_prec_ref_val(rhs, |a, b, _| Sub::sub(a, b))
    }
}
impl Add<BigFloat> for &BigFloat {
    type Output = BigFloat;
    fn add(self, rhs: BigFloat) -> Self::Output {
        self.with_prec_ref_val(rhs, |a, b, _| Add::add(a, b))
    }
}
impl Div<BigFloat> for &BigFloat {
    type Output = BigFloat;
    fn div(self, rhs: BigFloat) -> Self::Output {
        self.with_prec_ref_val(rhs, |a, b, p| a.div_prec_ref_val(b, p).0)
    }
}
impl Mul<Self> for &BigFloat {
    type Output = BigFloat;
    fn mul(self, rhs: Self) -> Self::Output {
        self.with_prec_ref_ref(rhs, |a, b, _| Mul::mul(a, b))
    }
}
impl Sub<Self> for &BigFloat {
    type Output = BigFloat;
    fn sub(self, rhs: Self) -> Self::Output {
        self.with_prec_ref_ref(rhs, |a, b, _| Sub::sub(a, b))
    }
}
impl Add<Self> for &BigFloat {
    type Output = BigFloat;
    fn add(self, rhs: Self) -> Self::Output {
        self.with_prec_ref_ref(rhs, |a, b, _| Add::add(a, b))
    }
}
impl Div<Self> for &BigFloat {
    type Output = BigFloat;
    fn div(self, rhs: Self) -> Self::Output {
        self.with_prec_ref_ref(rhs, |a, b, p| a.div_prec_ref_ref(b, p).0)
    }
}
impl AddAssign<&Self> for BigFloat {
    fn add_assign(&mut self, rhs: &Self) {
        self.with_prec_mut_ref(rhs, |a, b, _| AddAssign::add_assign(a, b));
    }
}
impl AddAssign<Self> for BigFloat {
    fn add_assign(&mut self, rhs: Self) {
        self.with_prec_mut_val(rhs, |a, b, _| AddAssign::add_assign(a, b));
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
impl MulAddMul for BigFloat {
    type Output = Self;
    fn mul_add_mul(self, y: Self, z: Self, w: Self) -> Self::Output {
        todo!()
    }
}
impl MulSubMul for BigFloat {
    type Output = Self;
    fn mul_sub_mul(self, y: Self, z: Self, w: Self) -> Self::Output {
        todo!()
    }
}
