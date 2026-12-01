use crate::matrix::dense::Matrix;
use crate::operations::checked::{CheckedAddAssign, CheckedSubAssign};
use core::ops::{Add, Sub};
impl<T: for<'a> CheckedAddAssign<&'a T>> Add<Self> for Matrix<T> {
    type Output = Option<Self>;
    fn add(mut self, rhs: Self) -> Self::Output {
        if self.dim() != rhs.dim() {
            return None;
        }
        for (a, b) in self.elems.iter_mut().zip(rhs.elems.iter()) {
            a.checked_add_assign(b)?;
        }
        Some(self)
    }
}
impl<T: for<'a> CheckedSubAssign<&'a T>> Sub<Self> for Matrix<T> {
    type Output = Option<Self>;
    fn sub(mut self, rhs: Self) -> Self::Output {
        if self.dim() != rhs.dim() {
            return None;
        }
        for (a, b) in self.elems.iter_mut().zip(rhs.elems.iter()) {
            a.checked_sub_assign(b)?;
        }
        Some(self)
    }
}
