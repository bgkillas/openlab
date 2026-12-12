pub trait ComplexFuns<T> {
    fn to_polar(self) -> (T, T);
    fn from_polar(r: T, t: T) -> Self;
}
