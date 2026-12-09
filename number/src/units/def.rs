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
