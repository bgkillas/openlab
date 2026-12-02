use crate::complex::def::Complex;
use crate::float::arbitrary::BigFloat;
use crate::fraction::def::Fraction;
use crate::matrix::dense::Matrix;
use crate::units::def::Units;
use malachite::Rational;
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub enum ComplexType {
    Arbitrary(u64),
    F128,
    F64,
    F32,
}
#[derive(Copy, Clone, Default, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub enum RationalType {
    #[default]
    Arbitrary,
    U128,
    U64,
    U32,
}
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub enum NumberType {
    Complex(ComplexType),
    Rational(RationalType),
}
#[derive(Clone, PartialEq, Debug)]
pub enum NumberElement {
    Complex(ComplexElement),
    Rational(RationalElement),
}
#[derive(Clone, PartialEq, Debug)]
pub enum ComplexElement {
    Arbitrary(Units<Complex<BigFloat>>),
    F128(Units<Complex<f128>>),
    F64(Units<Complex<f64>>),
    F32(Units<Complex<f32>>),
}
#[derive(Clone, PartialEq, Debug)]
pub enum RationalElement {
    Arbitrary(Rational),
    U128(Fraction<u128>),
    U64(Fraction<u64>),
    U32(Fraction<u32>),
}
#[derive(Clone, PartialEq, Debug)]
pub enum NumberElementMatrix {
    Complex(ComplexElementMatrix),
    Rational(RationalElementMatrix),
}
#[derive(Clone, PartialEq, Debug)]
pub enum ComplexElementMatrix {
    Arbitrary(Matrix<Units<Complex<BigFloat>>>),
    F128(Matrix<Units<Complex<f128>>>),
    F64(Matrix<Units<Complex<f64>>>),
    F32(Matrix<Units<Complex<f32>>>),
}
#[derive(Clone, PartialEq, Debug)]
pub enum RationalElementMatrix {
    Arbitrary(Matrix<Rational>),
    U128(Matrix<Fraction<u128>>),
    U64(Matrix<Fraction<u64>>),
    U32(Matrix<Fraction<u32>>),
}
#[derive(Clone, PartialEq, Debug)]
pub enum Number {
    Complex(NumberElement),
    Matrix(NumberElementMatrix),
}
