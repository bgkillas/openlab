use crate::operations::add_checked::CheckedAddAssign;
use core::ops::Add;
use core::ops::AddAssign;
use std::simd::Simd;
#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub struct Units<T> {
    pub number: T,
    pub units: Simd<f32, 8>,
}
impl<T: Add<T, Output = T>> Add<Self> for Units<T> {
    type Output = Option<Self>;
    fn add(mut self, rhs: Self) -> Self::Output {
        if self.units != rhs.units {
            return None;
        }
        self.number = self.number + rhs.number;
        Some(self)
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
impl<'a, T: AddAssign<&'a T>> CheckedAddAssign<&'a Self> for Units<T> {
    fn checked_add_assign(&mut self, rhs: &'a Self) -> Option<()> {
        if self.units != rhs.units {
            return None;
        }
        self.number += &rhs.number;
        Some(())
    }
}
