use crate::matrix::dense::Matrix;
use crate::operations::checked::{CheckedAddAssign, CheckedSubAssign};
use core::ops::Add;
use core::ops::Sub;
use disjoint_impls::disjoint_impls;
macro_rules! impl_add_operators {
    ($tr:ident, $f:ident, $ctra:ident, $cfa:ident) => {
        impl<T: for<'a> $ctra<&'a T>> $tr<Self> for Matrix<T> {
            type Output = Option<Self>;
            fn $f(mut self, rhs: Self) -> Self::Output {
                if self.dim != rhs.dim {
                    return None;
                }
                for (a, b) in self.elems.iter_mut().zip(rhs.elems.iter()) {
                    $ctra::$cfa(a, b)?;
                }
                Some(self)
            }
        }
        impl<T: for<'a> $ctra<&'a T>> $tr<&Self> for Matrix<T> {
            type Output = Option<Self>;
            fn $f(mut self, rhs: &Self) -> Self::Output {
                if self.dim != rhs.dim {
                    return None;
                }
                for (a, b) in self.elems.iter_mut().zip(rhs.elems.iter()) {
                    $ctra::$cfa(a, b)?;
                }
                Some(self)
            }
        }
        impl<T: for<'a> $ctra<&'a T>> $tr<Matrix<T>> for &Matrix<T> {
            type Output = Option<Matrix<T>>;
            fn $f(self, mut rhs: Matrix<T>) -> Self::Output {
                if self.dim != rhs.dim {
                    return None;
                }
                for (a, b) in rhs.elems.iter_mut().zip(self.elems.iter()) {
                    $ctra::$cfa(a, b)?;
                }
                Some(rhs)
            }
        }
        disjoint_impls! {
            #[disjoint_impls(remote)]
            pub trait $tr<T> {
                type Output;
                fn $f(self, rhs: T)-> Self::Output;
            }
            impl<'a, T> $tr<Self> for &'a Matrix<T>
            where
                &'a T: $tr<&'a T, Output = Option<T>>,
            {
                type Output = Option<Matrix<T>>;
                fn $f(self, rhs: Self) -> Self::Output {
                    if self.dim != rhs.dim {
                        return None;
                    }
                    Matrix::try_collect(
                        self.dim,
                        self.elems.iter().zip(rhs.elems.iter()).map(|(a, b)| $tr::$f(a,b)),
                    )
                }
            }
            impl<'a, T> $tr<Self> for &'a Matrix<T>
            where
                &'a T: $tr<&'a T, Output = T>,
            {
                type Output = Option<Matrix<T>>;
                fn $f(self, rhs: Self) -> Self::Output {
                    if self.dim != rhs.dim {
                        return None;
                    }
                    Some(Matrix::collect(
                        self.dim,
                        self.elems.iter().zip(rhs.elems.iter()).map(|(a, b)| $tr::$f(a,b)),
                    ))
                }
            }
        }
        impl<T: for<'a> $ctra<&'a T>> $ctra<Self> for Matrix<T> {
            fn $cfa(&mut self, rhs: Self) -> Option<()> {
                if self.dim != rhs.dim {
                    return None;
                }
                for (a, b) in self.elems.iter_mut().zip(rhs.elems.iter()) {
                    $ctra::$cfa(a, b)?;
                }
                Some(())
            }
        }
        impl<T: for<'a> $ctra<&'a T>> $ctra<&Self> for Matrix<T> {
            fn $cfa(&mut self, rhs: &Self) -> Option<()> {
                if self.dim != rhs.dim {
                    return None;
                }
                for (a, b) in self.elems.iter_mut().zip(rhs.elems.iter()) {
                    $ctra::$cfa(a, b)?;
                }
                Some(())
            }
        }
    };
}
impl_add_operators!(Add, add, CheckedAddAssign, checked_add_assign);
impl_add_operators!(Sub, sub, CheckedSubAssign, checked_sub_assign);
