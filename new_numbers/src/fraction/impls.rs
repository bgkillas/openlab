use crate::fraction::def::Fraction;
use core::ops::Add;
use fraction::{CheckedAdd, CheckedMul, CheckedSub, Integer};
impl<T: Integer + Clone + CheckedAdd + CheckedSub + CheckedMul> Add for Fraction<T> {
    type Output = Option<Self>;
    fn add(self, rhs: Self) -> Self::Output {
        self.0.checked_add(&rhs.0).map(Self)
    }
}
