use crate::fraction::def::Fraction;
use crate::operations::add_checked::CheckedAddAssign;
use core::ops::Add;
use fraction::{CheckedAdd, CheckedMul, CheckedSub, Integer};
use malachite::Rational;
impl<T: Integer + Clone + CheckedAdd + CheckedSub + CheckedMul> Add<Self> for Fraction<T> {
    type Output = Option<Self>;
    fn add(self, rhs: Self) -> Self::Output {
        self.0.checked_add(&rhs.0).map(Self)
    }
}
impl<T: Integer + Clone + CheckedAdd + CheckedSub + CheckedMul> CheckedAddAssign<Self>
    for Fraction<T>
{
    fn checked_add_assign(&mut self, rhs: Self) -> Option<()> {
        self.0 = self.0.checked_add(&rhs.0)?;
        Some(())
    }
}
impl<T: Integer + Clone + CheckedAdd + CheckedSub + CheckedMul> CheckedAddAssign<&Self>
    for Fraction<T>
{
    fn checked_add_assign(&mut self, rhs: &Self) -> Option<()> {
        self.0 = self.0.checked_add(&rhs.0)?;
        Some(())
    }
}
impl CheckedAddAssign<Self> for Rational {
    fn checked_add_assign(&mut self, rhs: Self) -> Option<()> {
        *self += rhs;
        Some(())
    }
}
impl CheckedAddAssign<&Self> for Rational {
    fn checked_add_assign(&mut self, rhs: &Self) -> Option<()> {
        *self += rhs;
        Some(())
    }
}
