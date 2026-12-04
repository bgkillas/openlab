use crate::operations::checked::{
    CheckedAddAssign, CheckedDivAssign, CheckedMulAssign, CheckedSubAssign,
};
use crate::units::def::Units;
use core::ops::Neg;
use core::ops::{Add, AddAssign};
use core::ops::{Div, DivAssign, Mul, MulAssign};
use core::ops::{Sub, SubAssign};
use malachite::base::num::arithmetic::traits::NegAssign;
macro_rules! impl_add_operators {
    ($tr:ident, $f:ident, $ctra:ident, $cfa:ident, $tra:ident, $fa:ident) => {
        impl<T: $tr<T, Output = T>> $tr<Self> for Units<T> {
            type Output = Option<Self>;
            fn $f(self, rhs: Self) -> Self::Output {
                if self.units != rhs.units {
                    return None;
                }
                Some(Self {
                    number: $tr::$f(self.number, rhs.number),
                    units: self.units,
                })
            }
        }
        impl<T: for<'a> $tr<&'a T, Output = T>> $tr<&Self> for Units<T> {
            type Output = Option<Self>;
            fn $f(self, rhs: &Self) -> Self::Output {
                if self.units != rhs.units {
                    return None;
                }
                Some(Self {
                    number: $tr::$f(self.number, &rhs.number),
                    units: self.units,
                })
            }
        }
        impl<T> $tr<Units<T>> for &Units<T>
        where
            for<'a> &'a T: $tr<T, Output = T>,
        {
            type Output = Option<Units<T>>;
            fn $f(self, rhs: Units<T>) -> Self::Output {
                if self.units != rhs.units {
                    return None;
                }
                Some(Units {
                    number: $tr::$f(&self.number, rhs.number),
                    units: rhs.units,
                })
            }
        }
        impl<T> $tr<Self> for &Units<T>
        where
            for<'a> &'a T: $tr<&'a T, Output = T>,
        {
            type Output = Option<Units<T>>;
            fn $f(self, rhs: Self) -> Self::Output {
                if self.units != rhs.units {
                    return None;
                }
                Some(Units {
                    number: $tr::$f(&self.number, &rhs.number),
                    units: self.units,
                })
            }
        }
        impl<T: $tra<T>> $ctra<Self> for Units<T> {
            fn $cfa(&mut self, rhs: Self) -> Option<()> {
                if self.units != rhs.units {
                    return None;
                }
                $tra::$fa(&mut self.number, rhs.number);
                Some(())
            }
        }
        impl<T: for<'a> $tra<&'a T>> $ctra<&Self> for Units<T> {
            fn $cfa(&mut self, rhs: &Self) -> Option<()> {
                if self.units != rhs.units {
                    return None;
                }
                $tra::$fa(&mut self.number, &rhs.number);
                Some(())
            }
        }
    };
}
macro_rules! impl_mul_operators {
    ($tr:ident, $f:ident, $ctra:ident, $cfa:ident, $tra:ident, $fa:ident, $utr:ident, $uf:ident, $utra:ident, $ufa:ident) => {
        impl<T: $tr<T, Output = T>> $tr<Self> for Units<T> {
            type Output = Self;
            fn $f(self, rhs: Self) -> Self::Output {
                Self {
                    number: $tr::$f(self.number, rhs.number),
                    units: $utr::$uf(self.units, rhs.units),
                }
            }
        }
        impl<T: for<'a> $tr<&'a T, Output = T>> $tr<&Self> for Units<T> {
            type Output = Self;
            fn $f(self, rhs: &Self) -> Self::Output {
                Self {
                    number: $tr::$f(self.number, &rhs.number),
                    units: $utr::$uf(self.units, rhs.units),
                }
            }
        }
        impl<T> $tr<Units<T>> for &Units<T>
        where
            for<'a> &'a T: $tr<T, Output = T>,
        {
            type Output = Units<T>;
            fn $f(self, rhs: Units<T>) -> Self::Output {
                Units {
                    number: $tr::$f(&self.number, rhs.number),
                    units: $utr::$uf(self.units, rhs.units),
                }
            }
        }
        impl<T> $tr<Self> for &Units<T>
        where
            for<'a> &'a T: $tr<&'a T, Output = T>,
        {
            type Output = Units<T>;
            fn $f(self, rhs: Self) -> Self::Output {
                Units {
                    number: $tr::$f(&self.number, &rhs.number),
                    units: $utr::$uf(self.units, rhs.units),
                }
            }
        }
        impl<T: $tra<T>> $tra<Self> for Units<T> {
            fn $fa(&mut self, rhs: Self) {
                $tra::$fa(&mut self.number, rhs.number);
                $utra::$ufa(&mut self.units, rhs.units)
            }
        }
        impl<T: for<'a> $tra<&'a T>> $tra<&Self> for Units<T> {
            fn $fa(&mut self, rhs: &Self) {
                $tra::$fa(&mut self.number, &rhs.number);
                $utra::$ufa(&mut self.units, rhs.units)
            }
        }
        impl<T: for<'a> $tra<&'a T>> $ctra<Self> for Units<T> {
            fn $cfa(&mut self, rhs: Self) -> Option<()> {
                $tra::$fa(&mut self.number, &rhs.number);
                $utra::$ufa(&mut self.units, rhs.units);
                Some(())
            }
        }
        impl<T: for<'a> $tra<&'a T>> $ctra<&Self> for Units<T> {
            fn $cfa(&mut self, rhs: &Self) -> Option<()> {
                $tra::$fa(&mut self.number, &rhs.number);
                $utra::$ufa(&mut self.units, rhs.units);
                Some(())
            }
        }
    };
}
impl_add_operators!(
    Add,
    add,
    CheckedAddAssign,
    checked_add_assign,
    AddAssign,
    add_assign
);
impl_add_operators!(
    Sub,
    sub,
    CheckedSubAssign,
    checked_sub_assign,
    SubAssign,
    sub_assign
);
impl_mul_operators!(
    Mul,
    mul,
    CheckedMulAssign,
    checked_mul_assign,
    MulAssign,
    mul_assign,
    Add,
    add,
    AddAssign,
    add_assign
);
impl_mul_operators!(
    Div,
    div,
    CheckedDivAssign,
    checked_div_assign,
    DivAssign,
    div_assign,
    Sub,
    sub,
    SubAssign,
    sub_assign
);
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
