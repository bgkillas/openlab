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
