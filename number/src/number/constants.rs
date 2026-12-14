use crate::complex::def::Complex;
use crate::float::arbitrary::BigFloat;
use crate::number::def::{ComplexElement, ComplexType};
use crate::units::def::Units;
impl ComplexElement {
    pub fn e(ty: ComplexType) -> Self {
        match ty {
            ComplexType::Arbitrary(r, i) => Self::Arbitrary(Units::new(Complex::new(
                BigFloat::e(r),
                BigFloat::new_prec(i),
            ))),
            ComplexType::F128 => Self::F128(Units::new(Complex::real(core::f128::consts::E))),
            ComplexType::F64 => Self::F64(Units::new(Complex::real(core::f64::consts::E))),
            ComplexType::F32 => Self::F32(Units::new(Complex::real(core::f32::consts::E))),
        }
    }
    pub fn phi(ty: ComplexType) -> Self {
        match ty {
            ComplexType::Arbitrary(r, i) => Self::Arbitrary(Units::new(Complex::new(
                BigFloat::phi(r),
                BigFloat::new_prec(i),
            ))),
            ComplexType::F128 => {
                Self::F128(Units::new(Complex::real((1.0 + 5.0f128.sqrt()) / 2.0)))
            }
            ComplexType::F64 => Self::F64(Units::new(Complex::real((1.0 + 5.0f64.sqrt()) / 2.0))),
            ComplexType::F32 => Self::F32(Units::new(Complex::real((1.0 + 5.0f32.sqrt()) / 2.0))),
        }
    }
    pub fn tau(ty: ComplexType) -> Self {
        match ty {
            ComplexType::Arbitrary(r, i) => Self::Arbitrary(Units::new(Complex::new(
                BigFloat::tau(r),
                BigFloat::new_prec(i),
            ))),
            ComplexType::F128 => Self::F128(Units::new(Complex::real(core::f128::consts::TAU))),
            ComplexType::F64 => Self::F64(Units::new(Complex::real(core::f64::consts::TAU))),
            ComplexType::F32 => Self::F32(Units::new(Complex::real(core::f32::consts::TAU))),
        }
    }
    pub fn pi(ty: ComplexType) -> Self {
        match ty {
            ComplexType::Arbitrary(r, i) => Self::Arbitrary(Units::new(Complex::new(
                BigFloat::pi(r),
                BigFloat::new_prec(i),
            ))),
            ComplexType::F128 => Self::F128(Units::new(Complex::real(core::f128::consts::PI))),
            ComplexType::F64 => Self::F64(Units::new(Complex::real(core::f64::consts::PI))),
            ComplexType::F32 => Self::F32(Units::new(Complex::real(core::f32::consts::PI))),
        }
    }
    pub fn pi_over_2(ty: ComplexType) -> Self {
        match ty {
            ComplexType::Arbitrary(r, i) => Self::Arbitrary(Units::new(Complex::new(
                BigFloat::pi_over_2(r),
                BigFloat::new_prec(i),
            ))),
            ComplexType::F128 => {
                Self::F128(Units::new(Complex::real(core::f128::consts::FRAC_PI_2)))
            }
            ComplexType::F64 => Self::F64(Units::new(Complex::real(core::f64::consts::FRAC_PI_2))),
            ComplexType::F32 => Self::F32(Units::new(Complex::real(core::f32::consts::FRAC_PI_2))),
        }
    }
    pub fn pi_over_4(ty: ComplexType) -> Self {
        match ty {
            ComplexType::Arbitrary(r, i) => Self::Arbitrary(Units::new(Complex::new(
                BigFloat::pi_over_4(r),
                BigFloat::new_prec(i),
            ))),
            ComplexType::F128 => {
                Self::F128(Units::new(Complex::real(core::f128::consts::FRAC_PI_4)))
            }
            ComplexType::F64 => Self::F64(Units::new(Complex::real(core::f64::consts::FRAC_PI_4))),
            ComplexType::F32 => Self::F32(Units::new(Complex::real(core::f32::consts::FRAC_PI_4))),
        }
    }
}
