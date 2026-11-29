use fraction::{GenericFraction, Integer};
#[derive(Clone, PartialEq, Debug)]
pub struct Fraction<T: Integer + Clone>(pub(crate) GenericFraction<T>);
