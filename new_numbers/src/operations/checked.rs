use core::ops::{Add, Mul};
pub trait CheckedAddAssign<T> {
    fn checked_add_assign(&mut self, rhs: T) -> Option<()>;
}
pub trait CheckedSubAssign<T> {
    fn checked_sub_assign(&mut self, rhs: T) -> Option<()>;
}
pub trait CheckedMulAssign<T> {
    fn checked_mul_assign(&mut self, rhs: T) -> Option<()>;
}
pub trait CheckedDivAssign<T> {
    fn checked_div_assign(&mut self, rhs: T) -> Option<()>;
}
pub trait CheckedSum<T>: Sized {
    fn checked_sum<I>(iter: I) -> Option<Self>
    where
        I: Iterator<Item = T>;
}
pub trait CheckedProduct<T>: Sized {
    fn checked_product<I>(iter: I) -> Option<Self>
    where
        I: Iterator<Item = T>;
}
impl<T> CheckedSum<Self> for T
where
    Self: Add<Self, Output = Option<Self>>,
{
    fn checked_sum<I>(mut iter: I) -> Option<Self>
    where
        I: Iterator<Item = Self>,
    {
        let first = iter.next()?;
        iter.try_fold(first, |sum, b| sum + b)
    }
}
impl<'a, T: Clone + 'a> CheckedSum<&'a Self> for T
where
    Self: Add<&'a Self, Output = Option<Self>>,
{
    fn checked_sum<I>(mut iter: I) -> Option<Self>
    where
        I: Iterator<Item = &'a Self>,
    {
        let first = iter.next()?.clone();
        iter.try_fold(first, |sum, b| sum + b)
    }
}
impl<T> CheckedProduct<Self> for T
where
    Self: Mul<Self, Output = Option<Self>>,
{
    fn checked_product<I>(mut iter: I) -> Option<Self>
    where
        I: Iterator<Item = Self>,
    {
        let first = iter.next()?;
        iter.try_fold(first, |sum, b| sum * b)
    }
}
impl<'a, T: Clone + 'a> CheckedProduct<&'a Self> for T
where
    Self: Mul<&'a Self, Output = Option<Self>>,
{
    fn checked_product<I>(mut iter: I) -> Option<Self>
    where
        I: Iterator<Item = &'a Self>,
    {
        let first = iter.next()?.clone();
        iter.try_fold(first, |sum, b| sum * b)
    }
}
