use crate::matrix::dense::Matrix;
use crate::operations::add_checked::CheckedAddAssign;
use core::ops::Add;
impl<T: for<'a> CheckedAddAssign<&'a T> + Default> Add<Self> for Matrix<T> {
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
