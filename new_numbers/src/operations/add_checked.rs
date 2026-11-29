pub trait CheckedAddAssign<T> {
    fn checked_add_assign(&mut self, rhs: T) -> Option<()>;
}
