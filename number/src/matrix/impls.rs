use crate::matrix::dense::{MatrixDimension, MatrixIndex, Matrix};
use crate::operations::checked::{
    CheckedAddAssign, CheckedMulAssign, CheckedSubAssign, CheckedSum,
};
use core::ops::Add;
use core::ops::Mul;
use core::ops::Neg;
use core::ops::Sub;
use disjoint_impls::disjoint_impls;
use malachite::base::num::arithmetic::traits::NegAssign;
macro_rules! impl_add_operators {
    ($tr:ident, $f:ident, $ctra:ident, $cfa:ident) => {
        impl<T: $ctra<T>> $tr<Self> for Matrix<T> {
            type Output = Option<Self>;
            fn $f(mut self, rhs: Self) -> Self::Output {
                if self.dim != rhs.dim {
                    return None;
                }
                for (a, b) in self.elems.iter_mut().zip(rhs.elems.into_iter()) {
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
        impl<T: $ctra<T>> $ctra<Self> for Matrix<T> {
            fn $cfa(&mut self, rhs: Self) -> Option<()> {
                if self.dim != rhs.dim {
                    return None;
                }
                for (a, b) in self.elems.iter_mut().zip(rhs.elems.into_iter()) {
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
impl<T: for<'a> CheckedAddAssign<&'a T>> Add<Matrix<T>> for &Matrix<T> {
    type Output = Option<Matrix<T>>;
    fn add(self, mut rhs: Matrix<T>) -> Self::Output {
        if self.dim != rhs.dim {
            return None;
        }
        for (b, a) in rhs.elems.iter_mut().zip(self.elems.iter()) {
            b.checked_add_assign(a);
        }
        Some(rhs)
    }
}
impl<T> Sub<Matrix<T>> for &Matrix<T>
where
    for<'a> &'a Matrix<T>: Sub<&'a Matrix<T>, Output = Option<Matrix<T>>>,
{
    type Output = Option<Matrix<T>>;
    fn sub(self, rhs: Matrix<T>) -> Self::Output {
        Sub::sub(self, &rhs)
    }
}
impl<T> Mul<Self> for Matrix<T>
where
    for<'a> &'a Self: Mul<&'a Self, Output = Option<Self>>,
{
    type Output = Option<Self>;
    fn mul(self, rhs: Self) -> Self::Output {
        &self * &rhs
    }
}
impl<T> Mul<&Self> for Matrix<T>
where
    for<'a> &'a Self: Mul<&'a Self, Output = Option<Self>>,
{
    type Output = Option<Self>;
    fn mul(self, rhs: &Self) -> Self::Output {
        &self * rhs
    }
}
impl<T> Mul<Matrix<T>> for &Matrix<T>
where
    for<'a> &'a Matrix<T>: Mul<&'a Matrix<T>, Output = Option<Matrix<T>>>,
{
    type Output = Option<Matrix<T>>;
    fn mul(self, rhs: Matrix<T>) -> Self::Output {
        self * &rhs
    }
}
impl<T: CheckedSum<Option<T>>> Mul<Self> for &Matrix<T>
where
    for<'a> &'a T: Mul<&'a T, Output = Option<T>>,
{
    type Output = Option<Matrix<T>>;
    fn mul(self, rhs: Self) -> Self::Output {
        if self.width() != rhs.height() {
            return None;
        }
        let dim = MatrixDimension {
            width: rhs.width(),
            height: self.height(),
        };
        let mut elems = Vec::with_capacity(dim.size());
        let uninit = elems.spare_capacity_mut();
        let mut vec = Vec::with_capacity(rhs.height());
        for (i, col) in rhs.cols().enumerate() {
            vec.extend(col);
            for (j, row) in self.rows().enumerate() {
                let index = MatrixIndex::new(i, j);
                let entry = T::checked_sum(row.iter().zip(vec.iter()).map(|(a, &b)| a.mul(b)))?;
                uninit[dim.index(index).unwrap()].write(entry);
            }
            vec.clear();
        }
        Some(Matrix { elems, dim })
    }
}
impl<T> CheckedMulAssign<Self> for Matrix<T>
where
    for<'a> &'a Self: Mul<&'a Self, Output = Option<Self>>,
{
    fn checked_mul_assign(&mut self, rhs: Self) -> Option<()> {
        self.checked_mul_assign(&rhs)
    }
}
impl<T> CheckedMulAssign<&Self> for Matrix<T>
where
    for<'a> &'a Self: Mul<&'a Self, Output = Option<Self>>,
{
    fn checked_mul_assign(&mut self, rhs: &Self) -> Option<()> {
        *self = <&Self as Mul>::mul(self, rhs)?;
        Some(())
    }
}
impl_add_operators!(Add, add, CheckedAddAssign, checked_add_assign);
impl_add_operators!(Sub, sub, CheckedSubAssign, checked_sub_assign);
impl<T: NegAssign> Neg for Matrix<T> {
    type Output = Self;
    fn neg(mut self) -> Self::Output {
        self.elems.iter_mut().for_each(NegAssign::neg_assign);
        self
    }
}
impl<T: NegAssign> NegAssign for Matrix<T> {
    fn neg_assign(&mut self) {
        self.elems.iter_mut().for_each(NegAssign::neg_assign);
    }
}
