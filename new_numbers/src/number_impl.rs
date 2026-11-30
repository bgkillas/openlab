use crate::number::{
    ComplexElement, ComplexElementMatrix, ComplexType, Number, NumberElement, NumberElementMatrix,
    RationalElement, RationalElementMatrix,
};
use core::ops::Add;
impl Default for ComplexType {
    fn default() -> Self {
        Self::Arbitrary(512)
    }
}
impl Add<Self> for Number {
    type Output = Option<Self>;
    fn add(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Self::Complex(a), Self::Complex(b)) => (a + b).map(Self::Complex),
            (Self::Matrix(a), Self::Matrix(b)) => (a + b).map(Self::Matrix),
            _ => None,
        }
    }
}
impl Add<Self> for NumberElement {
    type Output = Option<Self>;
    fn add(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Self::Complex(a), Self::Complex(b)) => (a + b).map(Self::Complex),
            (Self::Rational(a), Self::Rational(b)) => (a + b).map(Self::Rational),
            _ => None,
        }
    }
}
impl Add<Self> for NumberElementMatrix {
    type Output = Option<Self>;
    fn add(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Self::Complex(a), Self::Complex(b)) => (a + b).map(Self::Complex),
            (Self::Rational(a), Self::Rational(b)) => (a + b).map(Self::Rational),
            _ => None,
        }
    }
}
impl Add<Self> for ComplexElement {
    type Output = Option<Self>;
    fn add(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Self::Arbitrary(a), Self::Arbitrary(b)) => (a + b).map(Self::Arbitrary),
            (Self::F128(_), Self::F128(_)) => todo!(),
            (Self::F64(a), Self::F64(b)) => (a + b).map(Self::F64),
            (Self::F32(a), Self::F32(b)) => (a + b).map(Self::F32),
            _ => None,
        }
    }
}
impl Add<Self> for RationalElement {
    type Output = Option<Self>;
    fn add(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Self::Arbitrary(a), Self::Arbitrary(b)) => Some(Self::Arbitrary(a + b)),
            (Self::U128(a), Self::U128(b)) => (a + b).map(Self::U128),
            (Self::U64(a), Self::U64(b)) => (a + b).map(Self::U64),
            (Self::U32(a), Self::U32(b)) => (a + b).map(Self::U32),
            _ => None,
        }
    }
}
impl Add<Self> for ComplexElementMatrix {
    type Output = Option<Self>;
    fn add(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Self::Arbitrary(a), Self::Arbitrary(b)) => (a + b).map(Self::Arbitrary),
            (Self::F128(_), Self::F128(_)) => todo!(),
            (Self::F64(a), Self::F64(b)) => (a + b).map(Self::F64),
            (Self::F32(a), Self::F32(b)) => (a + b).map(Self::F32),
            _ => None,
        }
    }
}
impl Add<Self> for RationalElementMatrix {
    type Output = Option<Self>;
    fn add(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Self::Arbitrary(a), Self::Arbitrary(b)) => (a + b).map(Self::Arbitrary),
            (Self::U128(a), Self::U128(b)) => (a + b).map(Self::U128),
            (Self::U64(a), Self::U64(b)) => (a + b).map(Self::U64),
            (Self::U32(a), Self::U32(b)) => (a + b).map(Self::U32),
            _ => None,
        }
    }
}
