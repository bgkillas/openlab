use crate::matrix::dense::Matrix;
use crate::operations::checked::CheckedAddAssign;
use core::ops::Add;
use disjoint_impls::disjoint_impls;
impl<T: for<'a> CheckedAddAssign<&'a T>> Add<Self> for Matrix<T> {
    type Output = Option<Self>;
    fn add(mut self, rhs: Self) -> Self::Output {
        if self.dim != rhs.dim {
            return None;
        }
        for (a, b) in self.elems.iter_mut().zip(rhs.elems.iter()) {
            a.checked_add_assign(b)?;
        }
        Some(self)
    }
}
impl<T: for<'a> CheckedAddAssign<&'a T>> Add<&Self> for Matrix<T> {
    type Output = Option<Self>;
    fn add(mut self, rhs: &Self) -> Self::Output {
        if self.dim != rhs.dim {
            return None;
        }
        for (a, b) in self.elems.iter_mut().zip(rhs.elems.iter()) {
            a.checked_add_assign(b)?;
        }
        Some(self)
    }
}
impl<T: for<'a> CheckedAddAssign<&'a T>> Add<Matrix<T>> for &Matrix<T> {
    type Output = Option<Matrix<T>>;
    fn add(self, mut rhs: Matrix<T>) -> Self::Output {
        if self.dim != rhs.dim {
            return None;
        }
        for (a, b) in rhs.elems.iter_mut().zip(self.elems.iter()) {
            a.checked_add_assign(b)?;
        }
        Some(rhs)
    }
}
disjoint_impls! {
    #[disjoint_impls(remote)]
    pub trait Add<T> {
        type Output;
        fn add(self, rhs: T)-> Self::Output;
    }
    impl<'a, T> Add<Self> for &'a Matrix<T>
    where
        &'a T: Add<&'a T, Output = Option<T>>,
    {
        type Output = Option<Matrix<T>>;
        fn add(self, rhs: Self) -> Self::Output {
            if self.dim != rhs.dim {
                return None;
            }
            Matrix::try_collect(
                self.dim,
                self.elems.iter().zip(rhs.elems.iter()).map(|(a, b)| a + b),
            )
        }
    }
    impl<'a, T> Add<Self> for &'a Matrix<T>
    where
        &'a T: Add<&'a T, Output = T>,
    {
        type Output = Option<Matrix<T>>;
        fn add(self, rhs: Self) -> Self::Output {
            if self.dim != rhs.dim {
                return None;
            }
            Some(Matrix::collect(
                self.dim,
                self.elems.iter().zip(rhs.elems.iter()).map(|(a, b)| a + b),
            ))
        }
    }
}
impl<T: for<'a> CheckedAddAssign<&'a T>> CheckedAddAssign<Self> for Matrix<T> {
    fn checked_add_assign(&mut self, rhs: Self) -> Option<()> {
        if self.dim != rhs.dim {
            return None;
        }
        for (a, b) in self.elems.iter_mut().zip(rhs.elems.iter()) {
            a.checked_add_assign(b)?;
        }
        Some(())
    }
}
impl<T: for<'a> CheckedAddAssign<&'a T>> CheckedAddAssign<&Self> for Matrix<T> {
    fn checked_add_assign(&mut self, rhs: &Self) -> Option<()> {
        if self.dim != rhs.dim {
            return None;
        }
        for (a, b) in self.elems.iter_mut().zip(rhs.elems.iter()) {
            a.checked_add_assign(b)?;
        }
        Some(())
    }
}
