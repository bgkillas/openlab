use core::ops::Add;
use std::simd::Simd;
#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub struct Units<T> {
    pub number: T,
    pub units: Simd<f32, 8>,
}
impl<T: Add<T, Output = T>> Add<Self> for Units<T> {
    type Output = Option<Self>;
    fn add(mut self, rhs: Self) -> Self::Output {
        if self.units != rhs.units {
            return None;
        }
        self.number = self.number + rhs.number;
        Some(self)
    }
}
