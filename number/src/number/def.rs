use crate::complex::def::Complex;
use crate::float::arbitrary::BigFloat;
use crate::fraction::def::Fraction;
use crate::matrix::dense::Matrix;
use crate::units::def::Units;
use fraction::Num as _;
use malachite::Rational;
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub enum ComplexType {
    Arbitrary(u64, u64),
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
pub enum Number {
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
pub enum NumberMatrix {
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
impl ComplexElement {
    pub fn parse(ty: ComplexType, base: u8, str: &str) -> Option<Self> {
        Some(match ty {
            ComplexType::Arbitrary(r, i) => Self::Arbitrary(Units::new(Complex::new(
                BigFloat::parse(base, r, str)?,
                BigFloat::new_prec(i),
            ))),
            ComplexType::F128 => {
                todo!()
            }
            ComplexType::F64 => Self::F64(Units::new(Complex::real(
                f64::from_str_radix(str, u32::from(base)).ok()?,
            ))),
            ComplexType::F32 => Self::F32(Units::new(Complex::real(
                f32::from_str_radix(str, u32::from(base)).ok()?,
            ))),
        })
    }
    pub fn parse_full(ty: ComplexType, base: u8, re: &str, im: &str) -> Option<Self> {
        Some(match ty {
            ComplexType::Arbitrary(r, i) => Self::Arbitrary(Units::new(Complex::new(
                BigFloat::parse(base, r, re)?,
                BigFloat::parse(base, i, im)?,
            ))),
            ComplexType::F128 => {
                todo!()
            }
            ComplexType::F64 => Self::F64(Units::new(Complex::new(
                f64::from_str_radix(re, u32::from(base)).ok()?,
                f64::from_str_radix(im, u32::from(base)).ok()?,
            ))),
            ComplexType::F32 => Self::F32(Units::new(Complex::new(
                f32::from_str_radix(re, u32::from(base)).ok()?,
                f32::from_str_radix(im, u32::from(base)).ok()?,
            ))),
        })
    }
    pub fn ty(&self) -> ComplexType {
        match self {
            Self::Arbitrary(n) => ComplexType::Arbitrary(n.number.re.prec, n.number.im.prec),
            Self::F128(_) => ComplexType::F128,
            Self::F64(_) => ComplexType::F64,
            Self::F32(_) => ComplexType::F32,
        }
    }
}
impl Default for Number {
    fn default() -> Self {
        todo!()
    }
}
impl Default for NumberMatrix {
    fn default() -> Self {
        todo!()
    }
}
#[macro_export]
macro_rules! num {
    ($ty:expr, E) => {
        match $ty {
            $crate::number::def::ComplexType::Arbitrary(r, i) => {
                $crate::number::def::ComplexElement::Arbitrary($crate::units::def::Units::new(
                    $crate::complex::def::Complex::new(
                        $crate::float::arbitrary::BigFloat::e(r),
                        $crate::float::arbitrary::BigFloat::new_prec(i),
                    ),
                ))
            }
            $crate::number::def::ComplexType::F128 => $crate::number::def::ComplexElement::F128(
                $crate::units::def::Units::new($crate::complex::def::Complex::real(std::f128::consts::E)),
            ),
            $crate::number::def::ComplexType::F64 => $crate::number::def::ComplexElement::F64(
                $crate::units::def::Units::new($crate::complex::def::Complex::real(std::f64::consts::E)),
            ),
            $crate::number::def::ComplexType::F32 => $crate::number::def::ComplexElement::F32(
                $crate::units::def::Units::new($crate::complex::def::Complex::real(std::f32::consts::E)),
            ),
        }
    };
    ($ty:expr, PI / 4) => {
        match $ty {
            $crate::number::def::ComplexType::Arbitrary(r, i) => {
                $crate::number::def::ComplexElement::Arbitrary($crate::units::def::Units::new(
                    $crate::complex::def::Complex::new(
                        $crate::float::arbitrary::BigFloat::pi_over_4(r),
                        $crate::float::arbitrary::BigFloat::new_prec(i),
                    ),
                ))
            }
            $crate::number::def::ComplexType::F128 => $crate::number::def::ComplexElement::F128(
                $crate::units::def::Units::new($crate::complex::def::Complex::real(std::f128::consts::FRAC_PI_4)),
            ),
            $crate::number::def::ComplexType::F64 => $crate::number::def::ComplexElement::F64(
                $crate::units::def::Units::new($crate::complex::def::Complex::real(std::f64::consts::FRAC_PI_4)),
            ),
            $crate::number::def::ComplexType::F32 => $crate::number::def::ComplexElement::F32(
                $crate::units::def::Units::new($crate::complex::def::Complex::real(std::f32::consts::FRAC_PI_4)),
            ),
        }
    };
    ($ty:expr, PI / 2) => {
        match $ty {
            $crate::number::def::ComplexType::Arbitrary(r, i) => {
                $crate::number::def::ComplexElement::Arbitrary($crate::units::def::Units::new(
                    $crate::complex::def::Complex::new(
                        $crate::float::arbitrary::BigFloat::pi_over_2(r),
                        $crate::float::arbitrary::BigFloat::new_prec(i),
                    ),
                ))
            }
            $crate::number::def::ComplexType::F128 => $crate::number::def::ComplexElement::F128(
                $crate::units::def::Units::new($crate::complex::def::Complex::real(std::f128::consts::FRAC_PI_2)),
            ),
            $crate::number::def::ComplexType::F64 => $crate::number::def::ComplexElement::F64(
                $crate::units::def::Units::new($crate::complex::def::Complex::real(std::f64::consts::FRAC_PI_2)),
            ),
            $crate::number::def::ComplexType::F32 => $crate::number::def::ComplexElement::F32(
                $crate::units::def::Units::new($crate::complex::def::Complex::real(std::f32::consts::FRAC_PI_2)),
            ),
        }
    };
    ($ty:expr, PI) => {
        match $ty {
            $crate::number::def::ComplexType::Arbitrary(r, i) => {
                $crate::number::def::ComplexElement::Arbitrary($crate::units::def::Units::new(
                    $crate::complex::def::Complex::new(
                        $crate::float::arbitrary::BigFloat::pi(r),
                        $crate::float::arbitrary::BigFloat::new_prec(i),
                    ),
                ))
            }
            $crate::number::def::ComplexType::F128 => $crate::number::def::ComplexElement::F128(
                $crate::units::def::Units::new($crate::complex::def::Complex::real(std::f128::consts::PI)),
            ),
            $crate::number::def::ComplexType::F64 => $crate::number::def::ComplexElement::F64(
                $crate::units::def::Units::new($crate::complex::def::Complex::real(std::f64::consts::PI)),
            ),
            $crate::number::def::ComplexType::F32 => $crate::number::def::ComplexElement::F32(
                $crate::units::def::Units::new($crate::complex::def::Complex::real(std::f32::consts::PI)),
            ),
        }
    };
    ($ty:expr, $re:literal) => {
        match $ty {
            $crate::number::def::ComplexType::Arbitrary(r, i) => {
                $crate::number::def::ComplexElement::Arbitrary($crate::units::def::Units::new(
                    $crate::complex::def::Complex::new(
                        $crate::float::arbitrary::BigFloat::parse(10, r, stringify!($re)).unwrap(),
                        $crate::float::arbitrary::BigFloat::new_prec(i),
                    ),
                ))
            }
            #[allow(clippy::lossy_float_literal)]
            $crate::number::def::ComplexType::F128 => $crate::number::def::ComplexElement::F128(
                $crate::units::def::Units::new($crate::complex::def::Complex::real($re)),
            ),
            #[allow(clippy::lossy_float_literal)]
            $crate::number::def::ComplexType::F64 => $crate::number::def::ComplexElement::F64(
                $crate::units::def::Units::new($crate::complex::def::Complex::real($re)),
            ),
            #[allow(clippy::lossy_float_literal)]
            $crate::number::def::ComplexType::F32 => $crate::number::def::ComplexElement::F32(
                $crate::units::def::Units::new($crate::complex::def::Complex::real($re)),
            ),
        }
    };
    ($ty:expr, $re:literal, $im:literal) => {
        match $ty {
            $crate::number::def::ComplexType::Arbitrary(r, i) => {
                $crate::number::def::ComplexElement::Arbitrary($crate::units::def::Units::new(
                    $crate::complex::def::Complex::new(
                        $crate::float::arbitrary::BigFloat::parse(10, r, stringify!($re)).unwrap(),
                        $crate::float::arbitrary::BigFloat::parse(10, r, stringify!($im)).unwrap(),
                    ),
                ))
            }
            #[allow(clippy::lossy_float_literal)]
            $crate::number::def::ComplexType::F128 => $crate::number::def::ComplexElement::F128(
                $crate::units::def::Units::new($crate::complex::def::Complex::new($re, $im)),
            ),
            #[allow(clippy::lossy_float_literal)]
            $crate::number::def::ComplexType::F64 => $crate::number::def::ComplexElement::F64(
                $crate::units::def::Units::new($crate::complex::def::Complex::new($re, $im)),
            ),
            #[allow(clippy::lossy_float_literal)]
            $crate::number::def::ComplexType::F32 => $crate::number::def::ComplexElement::F32(
                $crate::units::def::Units::new($crate::complex::def::Complex::new($re, $im)),
            ),
        }
    };
    ($ty:expr, 0<$base:literal>$($re:tt)*) => {
        ComplexElement::parse($ty, $base, stringify!($($re)*)).unwrap()
    };
}
