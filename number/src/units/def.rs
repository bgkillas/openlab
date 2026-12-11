use malachite::base::num::arithmetic::traits::Pow;
use std::array;
use std::simd::Simd;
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
impl<T: Pow<i64, Output = T>> Pow<i64> for Units<T> {
    type Output = Self;
    fn pow(self, rhs: i64) -> Self::Output {
        Self {
            number: self.number.pow(rhs),
            units: self.units * Simd::from_array(array::from_fn(|_| rhs as f32)),
        }
    }
}
