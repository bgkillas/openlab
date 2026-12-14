use crate::complex::def::Complex;
use core::array;
use core::simd::Simd;
use malachite::base::num::arithmetic::traits::Pow;
#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub struct Units<T> {
    pub number: T,
    pub units: SimdUnits,
}
pub type SimdUnits = Simd<f32, 8>;
impl<T> Units<T> {
    pub fn new(number: T) -> Self {
        Self {
            number,
            units: SimdUnits::default(),
        }
    }
}
impl<T> Units<Complex<T>> {
    pub fn swap(self) -> Self {
        Self {
            number: self.number.swap(),
            units: self.units,
        }
    }
}
impl<T: Pow<i64, Output = T>> Pow<i64> for Units<T> {
    type Output = Self;
    fn pow(self, exp: i64) -> Self::Output {
        Self {
            number: self.number.pow(exp),
            #[expect(clippy::cast_precision_loss)]
            #[expect(clippy::as_conversions)]
            units: self.units * Simd::from_array(array::from_fn(|_| exp as f32)),
        }
    }
}
