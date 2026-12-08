use crate::fraction::def::Fraction;
use crate::operations::checked::{
    CheckedAddAssign, CheckedDivAssign, CheckedMulAssign, CheckedSubAssign,
};
use core::ops::Neg;
use core::ops::{Add, Div, Mul, Sub};
use core::ops::{AddAssign, DivAssign, MulAssign, SubAssign};
use fraction::{CheckedAdd, CheckedDiv, CheckedMul, CheckedSub, GenericFraction, Integer};
use malachite::Rational;
use malachite::base::num::arithmetic::traits::NegAssign;
impl<T: Integer + Clone> Default for Fraction<T> {
    fn default() -> Self {
        Self(GenericFraction::default())
    }
}
macro_rules! impl_operator {
    ($tr:ident, $f:ident, $ctra:ident, $cfa:ident, $ctr:ident, $cf:ident, $tra:ident, $fa:ident) => {
        impl<T: Integer + Clone + CheckedAdd + CheckedSub + CheckedMul + CheckedDiv> $tr<Self>
            for Fraction<T>
        {
            type Output = Option<Self>;
            fn $f(self, rhs: Self) -> Self::Output {
                $ctr::$cf(&self.0, &rhs.0).map(Self)
            }
        }
        impl<T: Integer + Clone + CheckedAdd + CheckedSub + CheckedMul + CheckedDiv> $tr<&Self>
            for Fraction<T>
        {
            type Output = Option<Self>;
            fn $f(self, rhs: &Self) -> Self::Output {
                $ctr::$cf(&self.0, &rhs.0).map(Self)
            }
        }
        impl<T: Integer + Clone + CheckedAdd + CheckedSub + CheckedMul + CheckedDiv>
            $tr<Fraction<T>> for &Fraction<T>
        {
            type Output = Option<Fraction<T>>;
            fn $f(self, rhs: Fraction<T>) -> Self::Output {
                $ctr::$cf(&self.0, &rhs.0).map(Fraction)
            }
        }
        impl<T: Integer + Clone + CheckedAdd + CheckedSub + CheckedMul + CheckedDiv> $tr<Self>
            for &Fraction<T>
        {
            type Output = Option<Fraction<T>>;
            fn $f(self, rhs: Self) -> Self::Output {
                $ctr::$cf(&self.0, &rhs.0).map(Fraction)
            }
        }
        impl<T: Integer + Clone + CheckedAdd + CheckedSub + CheckedMul + CheckedDiv> $ctra<Self>
            for Fraction<T>
        {
            fn $cfa(&mut self, rhs: Self) -> Option<()> {
                self.0 = $ctr::$cf(&self.0, &rhs.0)?;
                Some(())
            }
        }
        impl<T: Integer + Clone + CheckedAdd + CheckedSub + CheckedMul + CheckedDiv> $ctra<&Self>
            for Fraction<T>
        {
            fn $cfa(&mut self, rhs: &Self) -> Option<()> {
                self.0 = $ctr::$cf(&self.0, &rhs.0)?;
                Some(())
            }
        }
        impl $ctra<Self> for Rational {
            fn $cfa(&mut self, rhs: Self) -> Option<()> {
                $tra::$fa(self, rhs);
                Some(())
            }
        }
        impl $ctra<&Self> for Rational {
            fn $cfa(&mut self, rhs: &Self) -> Option<()> {
                $tra::$fa(self, rhs);
                Some(())
            }
        }
    };
}
impl<T: Integer + Clone> Neg for Fraction<T> {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self(self.0.neg())
    }
}
impl<T: Integer + Clone> NegAssign for Fraction<T> {
    fn neg_assign(&mut self) {
        match &mut self.0 {
            GenericFraction::Rational(s, _) | GenericFraction::Infinity(s) => *s = s.neg(),
            GenericFraction::NaN => {}
        }
    }
}
impl_operator!(
    Add,
    add,
    CheckedAddAssign,
    checked_add_assign,
    CheckedAdd,
    checked_add,
    AddAssign,
    add_assign
);
impl_operator!(
    Mul,
    mul,
    CheckedMulAssign,
    checked_mul_assign,
    CheckedMul,
    checked_mul,
    MulAssign,
    mul_assign
);
impl_operator!(
    Sub,
    sub,
    CheckedSubAssign,
    checked_sub_assign,
    CheckedSub,
    checked_sub,
    SubAssign,
    sub_assign
);
impl_operator!(
    Div,
    div,
    CheckedDivAssign,
    checked_div_assign,
    CheckedDiv,
    checked_div,
    DivAssign,
    div_assign
);
