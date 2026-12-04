use crate::float::arbitrary::DEFAULT_PREC;
use crate::number::def::{
    ComplexElement, ComplexElementMatrix, ComplexType, Number, NumberElement, NumberElementMatrix,
    RationalElement, RationalElementMatrix,
};
use crate::operations::checked::{CheckedAddAssign, CheckedMulAssign, CheckedSubAssign};
use core::ops::{Add, Mul, Sub};
impl Default for ComplexType {
    fn default() -> Self {
        Self::Arbitrary(DEFAULT_PREC)
    }
}
macro_rules! impl_operator {
    ($tr:ident, $f:ident, $ctra:ident, $cfa:ident) => {
        impl $tr<Self> for Number {
            type Output = Option<Self>;
            fn $f(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (Self::Complex(a), Self::Complex(b)) => $tr::$f(a, b).map(Self::Complex),
                    (Self::Matrix(a), Self::Matrix(b)) => $tr::$f(a, b).map(Self::Matrix),
                    _ => None,
                }
            }
        }
        impl $tr<Self> for NumberElement {
            type Output = Option<Self>;
            fn $f(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (Self::Complex(a), Self::Complex(b)) => $tr::$f(a, b).map(Self::Complex),
                    (Self::Rational(a), Self::Rational(b)) => $tr::$f(a, b).map(Self::Rational),
                    _ => None,
                }
            }
        }
        impl $tr<Self> for NumberElementMatrix {
            type Output = Option<Self>;
            fn $f(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (Self::Complex(a), Self::Complex(b)) => $tr::$f(a, b).map(Self::Complex),
                    (Self::Rational(a), Self::Rational(b)) => $tr::$f(a, b).map(Self::Rational),
                    _ => None,
                }
            }
        }
        impl $tr<Self> for ComplexElement {
            type Output = Option<Self>;
            fn $f(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => $tr::$f(a, b).map(Self::Arbitrary),
                    (Self::F128(a), Self::F128(b)) => $tr::$f(a, b).map(Self::F128),
                    (Self::F64(a), Self::F64(b)) => $tr::$f(a, b).map(Self::F64),
                    (Self::F32(a), Self::F32(b)) => $tr::$f(a, b).map(Self::F32),
                    _ => None,
                }
            }
        }
        impl $tr<Self> for RationalElement {
            type Output = Option<Self>;
            fn $f(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => {
                        Some(Self::Arbitrary($tr::$f(a, b)))
                    }
                    (Self::U128(a), Self::U128(b)) => $tr::$f(a, b).map(Self::U128),
                    (Self::U64(a), Self::U64(b)) => $tr::$f(a, b).map(Self::U64),
                    (Self::U32(a), Self::U32(b)) => $tr::$f(a, b).map(Self::U32),
                    _ => None,
                }
            }
        }
        impl $tr<Self> for ComplexElementMatrix {
            type Output = Option<Self>;
            fn $f(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => $tr::$f(a, b).map(Self::Arbitrary),
                    (Self::F128(a), Self::F128(b)) => $tr::$f(a, b).map(Self::F128),
                    (Self::F64(a), Self::F64(b)) => $tr::$f(a, b).map(Self::F64),
                    (Self::F32(a), Self::F32(b)) => $tr::$f(a, b).map(Self::F32),
                    _ => None,
                }
            }
        }
        impl $tr<Self> for RationalElementMatrix {
            type Output = Option<Self>;
            fn $f(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => $tr::$f(a, b).map(Self::Arbitrary),
                    (Self::U128(a), Self::U128(b)) => $tr::$f(a, b).map(Self::U128),
                    (Self::U64(a), Self::U64(b)) => $tr::$f(a, b).map(Self::U64),
                    (Self::U32(a), Self::U32(b)) => $tr::$f(a, b).map(Self::U32),
                    _ => None,
                }
            }
        }

        impl $tr<&Self> for Number {
            type Output = Option<Self>;
            fn $f(self, rhs: &Self) -> Self::Output {
                match (self, rhs) {
                    (Self::Complex(a), Self::Complex(b)) => $tr::$f(a, b).map(Self::Complex),
                    (Self::Matrix(a), Self::Matrix(b)) => $tr::$f(a, b).map(Self::Matrix),
                    _ => None,
                }
            }
        }
        impl $tr<&Self> for NumberElement {
            type Output = Option<Self>;
            fn $f(self, rhs: &Self) -> Self::Output {
                match (self, rhs) {
                    (Self::Complex(a), Self::Complex(b)) => $tr::$f(a, b).map(Self::Complex),
                    (Self::Rational(a), Self::Rational(b)) => $tr::$f(a, b).map(Self::Rational),
                    _ => None,
                }
            }
        }
        impl $tr<&Self> for NumberElementMatrix {
            type Output = Option<Self>;
            fn $f(self, rhs: &Self) -> Self::Output {
                match (self, rhs) {
                    (Self::Complex(a), Self::Complex(b)) => $tr::$f(a, b).map(Self::Complex),
                    (Self::Rational(a), Self::Rational(b)) => $tr::$f(a, b).map(Self::Rational),
                    _ => None,
                }
            }
        }
        impl $tr<&Self> for ComplexElement {
            type Output = Option<Self>;
            fn $f(self, rhs: &Self) -> Self::Output {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => $tr::$f(a, b).map(Self::Arbitrary),
                    (Self::F128(a), Self::F128(b)) => $tr::$f(a, b).map(Self::F128),
                    (Self::F64(a), Self::F64(b)) => $tr::$f(a, b).map(Self::F64),
                    (Self::F32(a), Self::F32(b)) => $tr::$f(a, b).map(Self::F32),
                    _ => None,
                }
            }
        }
        impl $tr<&Self> for RationalElement {
            type Output = Option<Self>;
            fn $f(self, rhs: &Self) -> Self::Output {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => {
                        Some(Self::Arbitrary($tr::$f(a, b)))
                    }
                    (Self::U128(a), Self::U128(b)) => $tr::$f(a, b).map(Self::U128),
                    (Self::U64(a), Self::U64(b)) => $tr::$f(a, b).map(Self::U64),
                    (Self::U32(a), Self::U32(b)) => $tr::$f(a, b).map(Self::U32),
                    _ => None,
                }
            }
        }
        impl $tr<&Self> for ComplexElementMatrix {
            type Output = Option<Self>;
            fn $f(self, rhs: &Self) -> Self::Output {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => $tr::$f(a, b).map(Self::Arbitrary),
                    (Self::F128(a), Self::F128(b)) => $tr::$f(a, b).map(Self::F128),
                    (Self::F64(a), Self::F64(b)) => $tr::$f(a, b).map(Self::F64),
                    (Self::F32(a), Self::F32(b)) => $tr::$f(a, b).map(Self::F32),
                    _ => None,
                }
            }
        }
        impl $tr<&Self> for RationalElementMatrix {
            type Output = Option<Self>;
            fn $f(self, rhs: &Self) -> Self::Output {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => $tr::$f(a, b).map(Self::Arbitrary),
                    (Self::U128(a), Self::U128(b)) => $tr::$f(a, b).map(Self::U128),
                    (Self::U64(a), Self::U64(b)) => $tr::$f(a, b).map(Self::U64),
                    (Self::U32(a), Self::U32(b)) => $tr::$f(a, b).map(Self::U32),
                    _ => None,
                }
            }
        }

        impl $tr<Number> for &Number {
            type Output = Option<Number>;
            fn $f(self, rhs: Number) -> Self::Output {
                match (self, rhs) {
                    (Number::Complex(a), Number::Complex(b)) => $tr::$f(a, b).map(Number::Complex),
                    (Number::Matrix(a), Number::Matrix(b)) => $tr::$f(a, b).map(Number::Matrix),
                    _ => None,
                }
            }
        }
        impl $tr<NumberElement> for &NumberElement {
            type Output = Option<NumberElement>;
            fn $f(self, rhs: NumberElement) -> Self::Output {
                match (self, rhs) {
                    (NumberElement::Complex(a), NumberElement::Complex(b)) => {
                        $tr::$f(a, b).map(NumberElement::Complex)
                    }
                    (NumberElement::Rational(a), NumberElement::Rational(b)) => {
                        $tr::$f(a, b).map(NumberElement::Rational)
                    }
                    _ => None,
                }
            }
        }
        impl $tr<NumberElementMatrix> for &NumberElementMatrix {
            type Output = Option<NumberElementMatrix>;
            fn $f(self, rhs: NumberElementMatrix) -> Self::Output {
                match (self, rhs) {
                    (NumberElementMatrix::Complex(a), NumberElementMatrix::Complex(b)) => {
                        $tr::$f(a, b).map(NumberElementMatrix::Complex)
                    }
                    (NumberElementMatrix::Rational(a), NumberElementMatrix::Rational(b)) => {
                        $tr::$f(a, b).map(NumberElementMatrix::Rational)
                    }
                    _ => None,
                }
            }
        }
        impl $tr<ComplexElement> for &ComplexElement {
            type Output = Option<ComplexElement>;
            fn $f(self, rhs: ComplexElement) -> Self::Output {
                match (self, rhs) {
                    (ComplexElement::Arbitrary(a), ComplexElement::Arbitrary(b)) => {
                        $tr::$f(a, b).map(ComplexElement::Arbitrary)
                    }
                    (ComplexElement::F128(a), ComplexElement::F128(b)) => {
                        $tr::$f(a, b).map(ComplexElement::F128)
                    }
                    (ComplexElement::F64(a), ComplexElement::F64(b)) => {
                        $tr::$f(a, b).map(ComplexElement::F64)
                    }
                    (ComplexElement::F32(a), ComplexElement::F32(b)) => {
                        $tr::$f(a, b).map(ComplexElement::F32)
                    }
                    _ => None,
                }
            }
        }
        impl $tr<RationalElement> for &RationalElement {
            type Output = Option<RationalElement>;
            fn $f(self, rhs: RationalElement) -> Self::Output {
                match (self, rhs) {
                    (RationalElement::Arbitrary(a), RationalElement::Arbitrary(b)) => {
                        Some(RationalElement::Arbitrary($tr::$f(a, b)))
                    }
                    (RationalElement::U128(a), RationalElement::U128(b)) => {
                        $tr::$f(a, b).map(RationalElement::U128)
                    }
                    (RationalElement::U64(a), RationalElement::U64(b)) => {
                        $tr::$f(a, b).map(RationalElement::U64)
                    }
                    (RationalElement::U32(a), RationalElement::U32(b)) => {
                        $tr::$f(a, b).map(RationalElement::U32)
                    }
                    _ => None,
                }
            }
        }
        impl $tr<ComplexElementMatrix> for &ComplexElementMatrix {
            type Output = Option<ComplexElementMatrix>;
            fn $f(self, rhs: ComplexElementMatrix) -> Self::Output {
                match (self, rhs) {
                    (ComplexElementMatrix::Arbitrary(a), ComplexElementMatrix::Arbitrary(b)) => {
                        $tr::$f(a, b).map(ComplexElementMatrix::Arbitrary)
                    }
                    (ComplexElementMatrix::F128(a), ComplexElementMatrix::F128(b)) => {
                        $tr::$f(a, b).map(ComplexElementMatrix::F128)
                    }
                    (ComplexElementMatrix::F64(a), ComplexElementMatrix::F64(b)) => {
                        $tr::$f(a, b).map(ComplexElementMatrix::F64)
                    }
                    (ComplexElementMatrix::F32(a), ComplexElementMatrix::F32(b)) => {
                        $tr::$f(a, b).map(ComplexElementMatrix::F32)
                    }
                    _ => None,
                }
            }
        }
        impl $tr<RationalElementMatrix> for &RationalElementMatrix {
            type Output = Option<RationalElementMatrix>;
            fn $f(self, rhs: RationalElementMatrix) -> Self::Output {
                match (self, rhs) {
                    (RationalElementMatrix::Arbitrary(a), RationalElementMatrix::Arbitrary(b)) => {
                        $tr::$f(a, b).map(RationalElementMatrix::Arbitrary)
                    }
                    (RationalElementMatrix::U128(a), RationalElementMatrix::U128(b)) => {
                        $tr::$f(a, b).map(RationalElementMatrix::U128)
                    }
                    (RationalElementMatrix::U64(a), RationalElementMatrix::U64(b)) => {
                        $tr::$f(a, b).map(RationalElementMatrix::U64)
                    }
                    (RationalElementMatrix::U32(a), RationalElementMatrix::U32(b)) => {
                        $tr::$f(a, b).map(RationalElementMatrix::U32)
                    }
                    _ => None,
                }
            }
        }

        impl $tr<Self> for &Number {
            type Output = Option<Number>;
            fn $f(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (Number::Complex(a), Number::Complex(b)) => $tr::$f(a, b).map(Number::Complex),
                    (Number::Matrix(a), Number::Matrix(b)) => $tr::$f(a, b).map(Number::Matrix),
                    _ => None,
                }
            }
        }
        impl $tr<Self> for &NumberElement {
            type Output = Option<NumberElement>;
            fn $f(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (NumberElement::Complex(a), NumberElement::Complex(b)) => {
                        $tr::$f(a, b).map(NumberElement::Complex)
                    }
                    (NumberElement::Rational(a), NumberElement::Rational(b)) => {
                        $tr::$f(a, b).map(NumberElement::Rational)
                    }
                    _ => None,
                }
            }
        }
        impl $tr<Self> for &NumberElementMatrix {
            type Output = Option<NumberElementMatrix>;
            fn $f(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (NumberElementMatrix::Complex(a), NumberElementMatrix::Complex(b)) => {
                        $tr::$f(a, b).map(NumberElementMatrix::Complex)
                    }
                    (NumberElementMatrix::Rational(a), NumberElementMatrix::Rational(b)) => {
                        $tr::$f(a, b).map(NumberElementMatrix::Rational)
                    }
                    _ => None,
                }
            }
        }
        impl $tr<Self> for &ComplexElement {
            type Output = Option<ComplexElement>;
            fn $f(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (ComplexElement::Arbitrary(a), ComplexElement::Arbitrary(b)) => {
                        $tr::$f(a, b).map(ComplexElement::Arbitrary)
                    }
                    (ComplexElement::F128(a), ComplexElement::F128(b)) => {
                        $tr::$f(a, b).map(ComplexElement::F128)
                    }
                    (ComplexElement::F64(a), ComplexElement::F64(b)) => {
                        $tr::$f(a, b).map(ComplexElement::F64)
                    }
                    (ComplexElement::F32(a), ComplexElement::F32(b)) => {
                        $tr::$f(a, b).map(ComplexElement::F32)
                    }
                    _ => None,
                }
            }
        }
        impl $tr<Self> for &RationalElement {
            type Output = Option<RationalElement>;
            fn $f(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (RationalElement::Arbitrary(a), RationalElement::Arbitrary(b)) => {
                        Some(RationalElement::Arbitrary($tr::$f(a, b)))
                    }
                    (RationalElement::U128(a), RationalElement::U128(b)) => {
                        $tr::$f(a, b).map(RationalElement::U128)
                    }
                    (RationalElement::U64(a), RationalElement::U64(b)) => {
                        $tr::$f(a, b).map(RationalElement::U64)
                    }
                    (RationalElement::U32(a), RationalElement::U32(b)) => {
                        $tr::$f(a, b).map(RationalElement::U32)
                    }
                    _ => None,
                }
            }
        }
        impl $tr<Self> for &ComplexElementMatrix {
            type Output = Option<ComplexElementMatrix>;
            fn $f(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (ComplexElementMatrix::Arbitrary(a), ComplexElementMatrix::Arbitrary(b)) => {
                        $tr::$f(a, b).map(ComplexElementMatrix::Arbitrary)
                    }
                    (ComplexElementMatrix::F128(a), ComplexElementMatrix::F128(b)) => {
                        $tr::$f(a, b).map(ComplexElementMatrix::F128)
                    }
                    (ComplexElementMatrix::F64(a), ComplexElementMatrix::F64(b)) => {
                        $tr::$f(a, b).map(ComplexElementMatrix::F64)
                    }
                    (ComplexElementMatrix::F32(a), ComplexElementMatrix::F32(b)) => {
                        $tr::$f(a, b).map(ComplexElementMatrix::F32)
                    }
                    _ => None,
                }
            }
        }
        impl $tr<Self> for &RationalElementMatrix {
            type Output = Option<RationalElementMatrix>;
            fn $f(self, rhs: Self) -> Self::Output {
                match (self, rhs) {
                    (RationalElementMatrix::Arbitrary(a), RationalElementMatrix::Arbitrary(b)) => {
                        $tr::$f(a, b).map(RationalElementMatrix::Arbitrary)
                    }
                    (RationalElementMatrix::U128(a), RationalElementMatrix::U128(b)) => {
                        $tr::$f(a, b).map(RationalElementMatrix::U128)
                    }
                    (RationalElementMatrix::U64(a), RationalElementMatrix::U64(b)) => {
                        $tr::$f(a, b).map(RationalElementMatrix::U64)
                    }
                    (RationalElementMatrix::U32(a), RationalElementMatrix::U32(b)) => {
                        $tr::$f(a, b).map(RationalElementMatrix::U32)
                    }
                    _ => None,
                }
            }
        }

        impl $ctra<Self> for Number {
            fn $cfa(&mut self, rhs: Self) -> Option<()> {
                match (self, rhs) {
                    (Self::Complex(a), Self::Complex(b)) => $ctra::$cfa(a, b),
                    (Self::Matrix(a), Self::Matrix(b)) => $ctra::$cfa(a, b),
                    _ => None,
                }
            }
        }
        impl $ctra<Self> for NumberElement {
            fn $cfa(&mut self, rhs: Self) -> Option<()> {
                match (self, rhs) {
                    (Self::Complex(a), Self::Complex(b)) => $ctra::$cfa(a, b),
                    (Self::Rational(a), Self::Rational(b)) => $ctra::$cfa(a, b),
                    _ => None,
                }
            }
        }
        impl $ctra<Self> for NumberElementMatrix {
            fn $cfa(&mut self, rhs: Self) -> Option<()> {
                match (self, rhs) {
                    (Self::Complex(a), Self::Complex(b)) => $ctra::$cfa(a, b),
                    (Self::Rational(a), Self::Rational(b)) => $ctra::$cfa(a, b),
                    _ => None,
                }
            }
        }
        impl $ctra<Self> for ComplexElement {
            fn $cfa(&mut self, rhs: Self) -> Option<()> {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => $ctra::$cfa(a, b),
                    (Self::F128(a), Self::F128(b)) => $ctra::$cfa(a, b),
                    (Self::F64(a), Self::F64(b)) => $ctra::$cfa(a, b),
                    (Self::F32(a), Self::F32(b)) => $ctra::$cfa(a, b),
                    _ => None,
                }
            }
        }
        impl $ctra<Self> for RationalElement {
            fn $cfa(&mut self, rhs: Self) -> Option<()> {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => $ctra::$cfa(a, b),
                    (Self::U128(a), Self::U128(b)) => $ctra::$cfa(a, b),
                    (Self::U64(a), Self::U64(b)) => $ctra::$cfa(a, b),
                    (Self::U32(a), Self::U32(b)) => $ctra::$cfa(a, b),
                    _ => None,
                }
            }
        }
        impl $ctra<Self> for ComplexElementMatrix {
            fn $cfa(&mut self, rhs: Self) -> Option<()> {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => $ctra::$cfa(a, b),
                    (Self::F128(a), Self::F128(b)) => $ctra::$cfa(a, b),
                    (Self::F64(a), Self::F64(b)) => $ctra::$cfa(a, b),
                    (Self::F32(a), Self::F32(b)) => $ctra::$cfa(a, b),
                    _ => None,
                }
            }
        }
        impl $ctra<Self> for RationalElementMatrix {
            fn $cfa(&mut self, rhs: Self) -> Option<()> {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => $ctra::$cfa(a, b),
                    (Self::U128(a), Self::U128(b)) => $ctra::$cfa(a, b),
                    (Self::U64(a), Self::U64(b)) => $ctra::$cfa(a, b),
                    (Self::U32(a), Self::U32(b)) => $ctra::$cfa(a, b),
                    _ => None,
                }
            }
        }

        impl $ctra<&Self> for Number {
            fn $cfa(&mut self, rhs: &Self) -> Option<()> {
                match (self, rhs) {
                    (Self::Complex(a), Self::Complex(b)) => $ctra::$cfa(a, b),
                    (Self::Matrix(a), Self::Matrix(b)) => $ctra::$cfa(a, b),
                    _ => None,
                }
            }
        }
        impl $ctra<&Self> for NumberElement {
            fn $cfa(&mut self, rhs: &Self) -> Option<()> {
                match (self, rhs) {
                    (Self::Complex(a), Self::Complex(b)) => $ctra::$cfa(a, b),
                    (Self::Rational(a), Self::Rational(b)) => $ctra::$cfa(a, b),
                    _ => None,
                }
            }
        }
        impl $ctra<&Self> for NumberElementMatrix {
            fn $cfa(&mut self, rhs: &Self) -> Option<()> {
                match (self, rhs) {
                    (Self::Complex(a), Self::Complex(b)) => $ctra::$cfa(a, b),
                    (Self::Rational(a), Self::Rational(b)) => $ctra::$cfa(a, b),
                    _ => None,
                }
            }
        }
        impl $ctra<&Self> for ComplexElement {
            fn $cfa(&mut self, rhs: &Self) -> Option<()> {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => $ctra::$cfa(a, b),
                    (Self::F128(a), Self::F128(b)) => $ctra::$cfa(a, b),
                    (Self::F64(a), Self::F64(b)) => $ctra::$cfa(a, b),
                    (Self::F32(a), Self::F32(b)) => $ctra::$cfa(a, b),
                    _ => None,
                }
            }
        }
        impl $ctra<&Self> for RationalElement {
            fn $cfa(&mut self, rhs: &Self) -> Option<()> {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => $ctra::$cfa(a, b),
                    (Self::U128(a), Self::U128(b)) => $ctra::$cfa(a, b),
                    (Self::U64(a), Self::U64(b)) => $ctra::$cfa(a, b),
                    (Self::U32(a), Self::U32(b)) => $ctra::$cfa(a, b),
                    _ => None,
                }
            }
        }
        impl $ctra<&Self> for ComplexElementMatrix {
            fn $cfa(&mut self, rhs: &Self) -> Option<()> {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => $ctra::$cfa(a, b),
                    (Self::F128(a), Self::F128(b)) => $ctra::$cfa(a, b),
                    (Self::F64(a), Self::F64(b)) => $ctra::$cfa(a, b),
                    (Self::F32(a), Self::F32(b)) => $ctra::$cfa(a, b),
                    _ => None,
                }
            }
        }
        impl $ctra<&Self> for RationalElementMatrix {
            fn $cfa(&mut self, rhs: &Self) -> Option<()> {
                match (self, rhs) {
                    (Self::Arbitrary(a), Self::Arbitrary(b)) => $ctra::$cfa(a, b),
                    (Self::U128(a), Self::U128(b)) => $ctra::$cfa(a, b),
                    (Self::U64(a), Self::U64(b)) => $ctra::$cfa(a, b),
                    (Self::U32(a), Self::U32(b)) => $ctra::$cfa(a, b),
                    _ => None,
                }
            }
        }
    };
}
impl_operator!(Add, add, CheckedAddAssign, checked_add_assign);
impl_operator!(Sub, sub, CheckedSubAssign, checked_sub_assign);
//impl_operator!(Mul, mul, CheckedMulAssign, checked_mul_assign);
