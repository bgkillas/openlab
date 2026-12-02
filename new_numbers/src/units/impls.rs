use crate::operations::checked::CheckedAddAssign;
use crate::units::def::Units;
use core::ops::Neg;
use core::ops::{Add, AddAssign};
use malachite::base::num::arithmetic::traits::NegAssign;
impl<T: Add<T, Output = T>> Add<Self> for Units<T> {
    type Output = Option<Self>;
    fn add(self, rhs: Self) -> Self::Output {
        if self.units != rhs.units {
            return None;
        }
        Some(Self {
            number: self.number + rhs.number,
            units: self.units,
        })
    }
}
impl<T: for<'a> Add<&'a T, Output = T>> Add<&Self> for Units<T> {
    type Output = Option<Self>;
    fn add(self, rhs: &Self) -> Self::Output {
        if self.units != rhs.units {
            return None;
        }
        Some(Self {
            number: self.number + &rhs.number,
            units: self.units,
        })
    }
}
impl<T> Add<Units<T>> for &Units<T>
where
    for<'a> &'a T: Add<T, Output = T>,
{
    type Output = Option<Units<T>>;
    fn add(self, rhs: Units<T>) -> Self::Output {
        if self.units != rhs.units {
            return None;
        }
        Some(Units {
            number: &self.number + rhs.number,
            units: rhs.units,
        })
    }
}
impl<T> Add<Self> for &Units<T>
where
    for<'a> &'a T: Add<&'a T, Output = T>,
{
    type Output = Option<Units<T>>;
    fn add(self, rhs: Self) -> Self::Output {
        if self.units != rhs.units {
            return None;
        }
        Some(Units {
            number: &self.number + &rhs.number,
            units: self.units,
        })
    }
}
impl<T: AddAssign<T>> CheckedAddAssign<Self> for Units<T> {
    fn checked_add_assign(&mut self, rhs: Self) -> Option<()> {
        if self.units != rhs.units {
            return None;
        }
        self.number += rhs.number;
        Some(())
    }
}
impl<T: for<'a> AddAssign<&'a T>> CheckedAddAssign<&Self> for Units<T> {
    fn checked_add_assign(&mut self, rhs: &Self) -> Option<()> {
        if self.units != rhs.units {
            return None;
        }
        self.number += &rhs.number;
        Some(())
    }
}
impl<T: Neg<Output = T>> Neg for Units<T> {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self {
            number: -self.number,
            units: self.units,
        }
    }
}
impl<T: NegAssign> NegAssign for Units<T> {
    fn neg_assign(&mut self) {
        self.number.neg_assign();
    }
}
