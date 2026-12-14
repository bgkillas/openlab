use crate::number::def::ComplexElement;
use malachite::base::num::arithmetic::traits::Pow as _;
impl ComplexElement {
    #[must_use]
    pub fn powi(self, pow: i64) -> Self {
        match self {
            Self::Arbitrary(a) => Self::Arbitrary(a.pow(pow)),
            Self::F128(_) => todo!(),
            Self::F64(a) => Self::F64(a.pow(pow)),
            Self::F32(a) => Self::F32(a.pow(pow)),
        }
    }
    #[must_use]
    pub fn swap(self) -> Self {
        match self {
            Self::Arbitrary(a) => Self::Arbitrary(a.swap()),
            Self::F128(a) => Self::F128(a.swap()),
            Self::F64(a) => Self::F64(a.swap()),
            Self::F32(a) => Self::F32(a.swap()),
        }
    }
}
