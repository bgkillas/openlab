use crate::complex::def::Complex;
use crate::complex::funs::ComplexFuns;
use crate::float::arbitrary::BigFloat;
use core::ops::Add;
use core::ops::AddAssign;
use core::ops::Div;
use core::ops::DivAssign;
use core::ops::Mul;
use core::ops::MulAssign;
use core::ops::Neg;
use core::ops::{Sub, SubAssign};
use fraction::Zero as _;
use malachite::base::num::arithmetic::traits::{NegAssign, Pow};
use malachite::base::num::basic::traits::{Pi as _, PiOver2 as _};

macro_rules! impl_add_operator {
    ($tr:ident, $f:ident, $tra:ident, $fa:ident) => {
        impl<T: $tr<T, Output = T>> $tr<Self> for Complex<T> {
            type Output = Self;
            fn $f(self, rhs: Self) -> Self::Output {
                Self {
                    re: $tr::$f(self.re, rhs.re),
                    im: $tr::$f(self.im, rhs.im),
                }
            }
        }
        impl<T: for<'a> $tr<&'a T, Output = T>> $tr<&Self> for Complex<T> {
            type Output = Self;
            fn $f(self, rhs: &Self) -> Self::Output {
                Self {
                    re: $tr::$f(self.re, &rhs.re),
                    im: $tr::$f(self.im, &rhs.im),
                }
            }
        }
        impl<T> $tr<Complex<T>> for &Complex<T>
        where
            for<'a> &'a T: $tr<T, Output = T>,
        {
            type Output = Complex<T>;
            fn $f(self, rhs: Complex<T>) -> Self::Output {
                Complex {
                    re: $tr::$f(&self.re, rhs.re),
                    im: $tr::$f(&self.im, rhs.im),
                }
            }
        }
        impl<T> $tr<Self> for &Complex<T>
        where
            for<'a> &'a T: $tr<&'a T, Output = T>,
        {
            type Output = Complex<T>;
            fn $f(self, rhs: Self) -> Self::Output {
                Complex {
                    re: $tr::$f(&self.re, &rhs.re),
                    im: $tr::$f(&self.im, &rhs.im),
                }
            }
        }
        impl<T: $tra<T>> $tra<Self> for Complex<T> {
            fn $fa(&mut self, rhs: Self) {
                $tra::$fa(&mut self.re, rhs.re);
                $tra::$fa(&mut self.im, rhs.im);
            }
        }
        impl<T: for<'a> $tra<&'a T>> $tra<&Self> for Complex<T> {
            fn $fa(&mut self, rhs: &Self) {
                $tra::$fa(&mut self.re, &rhs.re);
                $tra::$fa(&mut self.im, &rhs.im);
            }
        }
    };
}
impl<T: Add<T, Output = T> + Sub<T, Output = T> + Mul<T, Output = T>> Mul<Self> for Complex<T>
where
    for<'a> &'a T: Mul<&'a T, Output = T>,
{
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            re: &self.re * &rhs.re - &self.im * &rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }
}
impl<T: Add<T, Output = T> + Sub<T, Output = T> + for<'a> Mul<&'a T, Output = T>> Mul<&Self>
    for Complex<T>
where
    for<'a> &'a T: Mul<&'a T, Output = T>,
{
    type Output = Self;
    fn mul(self, rhs: &Self) -> Self::Output {
        Self {
            re: &self.re * &rhs.re - &self.im * &rhs.im,
            im: self.re * &rhs.im + self.im * &rhs.re,
        }
    }
}
impl<T: Add<T, Output = T> + Sub<T, Output = T>> Mul<Complex<T>> for &Complex<T>
where
    for<'a> &'a T: Mul<&'a T, Output = T> + Mul<T, Output = T>,
{
    type Output = Complex<T>;
    fn mul(self, rhs: Complex<T>) -> Self::Output {
        Complex {
            re: &self.re * &rhs.re - &self.im * &rhs.im,
            im: &self.re * rhs.im + &self.im * rhs.re,
        }
    }
}
impl<T: Add<T, Output = T> + Sub<T, Output = T>> Mul<Self> for &Complex<T>
where
    for<'a> &'a T: Mul<&'a T, Output = T>,
{
    type Output = Complex<T>;
    fn mul(self, rhs: Self) -> Self::Output {
        Complex {
            re: &self.re * &rhs.re - &self.im * &rhs.im,
            im: &self.re * &rhs.im + &self.im * &rhs.re,
        }
    }
}
impl<T: Add<T, Output = T> + Sub<T, Output = T>> MulAssign<Self> for Complex<T>
where
    for<'a> &'a T: Mul<&'a T, Output = T> + Mul<T, Output = T>,
{
    fn mul_assign(&mut self, rhs: Self) {
        (self.re, self.im) = (
            &self.re * &rhs.re - &self.im * &rhs.im,
            &self.re * rhs.im + &self.im * rhs.re,
        );
    }
}
impl<T: Add<T, Output = T> + Sub<T, Output = T>> MulAssign<&Self> for Complex<T>
where
    for<'a> &'a T: Mul<&'a T, Output = T>,
{
    fn mul_assign(&mut self, rhs: &Self) {
        (self.re, self.im) = (
            &self.re * &rhs.re - &self.im * &rhs.im,
            &self.re * &rhs.im + &self.im * &rhs.re,
        );
    }
}
impl<
    T: Add<T, Output = T>
        + Sub<T, Output = T>
        + Div<T, Output = T>
        + Mul<T, Output = T>
        + for<'a> Div<&'a T, Output = T>,
> Div<Self> for Complex<T>
where
    for<'a> &'a T: Mul<&'a T, Output = T>,
{
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        let mul = &rhs.re * &rhs.re + &rhs.im * &rhs.im;
        Self {
            re: (&self.re * &rhs.re - &self.im * &rhs.im) / &mul,
            im: (self.re * rhs.im + self.im * rhs.re) / mul,
        }
    }
}
impl<
    T: Add<T, Output = T>
        + Sub<T, Output = T>
        + Div<T, Output = T>
        + Mul<T, Output = T>
        + for<'a> Mul<&'a T, Output = T>
        + for<'a> Div<&'a T, Output = T>,
> Div<&Self> for Complex<T>
where
    for<'a> &'a T: Mul<&'a T, Output = T>,
{
    type Output = Self;
    fn div(self, rhs: &Self) -> Self::Output {
        let mul = &rhs.re * &rhs.re + &rhs.im * &rhs.im;
        Self {
            re: (&self.re * &rhs.re - &self.im * &rhs.im) / &mul,
            im: (self.re * &rhs.im + self.im * &rhs.re) / mul,
        }
    }
}
impl<
    T: Add<T, Output = T>
        + Sub<T, Output = T>
        + Div<T, Output = T>
        + Mul<T, Output = T>
        + for<'a> Div<&'a T, Output = T>,
> Div<Complex<T>> for &Complex<T>
where
    for<'a> &'a T: Mul<&'a T, Output = T> + Mul<T, Output = T>,
{
    type Output = Complex<T>;
    fn div(self, rhs: Complex<T>) -> Self::Output {
        let mul = &rhs.re * &rhs.re + &rhs.im * &rhs.im;
        Complex {
            re: (&self.re * &rhs.re - &self.im * &rhs.im) / &mul,
            im: (&self.re * rhs.im + &self.im * rhs.re) / mul,
        }
    }
}
impl<
    T: Add<T, Output = T>
        + Sub<T, Output = T>
        + Div<T, Output = T>
        + Mul<T, Output = T>
        + for<'a> Div<&'a T, Output = T>,
> Div<Self> for &Complex<T>
where
    for<'a> &'a T: Mul<&'a T, Output = T>,
{
    type Output = Complex<T>;
    fn div(self, rhs: Self) -> Self::Output {
        let mul = &rhs.re * &rhs.re + &rhs.im * &rhs.im;
        Complex {
            re: (&self.re * &rhs.re - &self.im * &rhs.im) / &mul,
            im: (&self.re * &rhs.im + &self.im * &rhs.re) / mul,
        }
    }
}
impl<
    T: Add<T, Output = T>
        + Sub<T, Output = T>
        + Div<T, Output = T>
        + Mul<T, Output = T>
        + for<'a> Div<&'a T, Output = T>,
> DivAssign<Self> for Complex<T>
where
    for<'a> &'a T: Mul<&'a T, Output = T> + Mul<T, Output = T>,
{
    fn div_assign(&mut self, rhs: Self) {
        let mul = &rhs.re * &rhs.re + &rhs.im * &rhs.im;
        (self.re, self.im) = (
            (&self.re * &rhs.re - &self.im * &rhs.im) / &mul,
            (&self.re * rhs.im + &self.im * rhs.re) / mul,
        );
    }
}
impl<
    T: Add<T, Output = T>
        + Sub<T, Output = T>
        + Div<T, Output = T>
        + Mul<T, Output = T>
        + for<'a> Div<&'a T, Output = T>,
> DivAssign<&Self> for Complex<T>
where
    for<'a> &'a T: Mul<&'a T, Output = T>,
{
    fn div_assign(&mut self, rhs: &Self) {
        let mul = &rhs.re * &rhs.re + &rhs.im * &rhs.im;
        (self.re, self.im) = (
            (&self.re * &rhs.re - &self.im * &rhs.im) / &mul,
            (&self.re * &rhs.im + &self.im * &rhs.re) / mul,
        );
    }
}
impl_add_operator!(Add, add, AddAssign, add_assign);
impl_add_operator!(Sub, sub, SubAssign, sub_assign);
impl<T: Neg<Output = T>> Neg for Complex<T> {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self {
            re: -self.re,
            im: -self.im,
        }
    }
}
impl<T: NegAssign> NegAssign for Complex<T> {
    fn neg_assign(&mut self) {
        self.re.neg_assign();
        self.im.neg_assign();
    }
}
impl Pow<i64> for Complex<BigFloat> {
    type Output = Self;
    fn pow(self, exp: i64) -> Self::Output {
        let (r, t) = self.to_polar();
        Self::from_polar(r.pow(exp), t * BigFloat::from(exp))
    }
}
impl ComplexFuns<BigFloat> for Complex<BigFloat> {
    fn to_polar(self) -> (BigFloat, BigFloat) {
        match (self.re.is_zero(), self.im.is_zero()) {
            (false, true) if self.re.is_sign_positive() => {
                let prec = self.re.prec;
                (self.re, BigFloat::new_prec(prec))
            }
            (false, true) => {
                let prec = self.re.prec;
                (self.re, BigFloat::pi(prec))
            }
            (true, false) if self.im.is_sign_positive() => {
                let prec = self.re.prec;
                (self.re, BigFloat::pi_over_2(prec))
            }
            (true, false) => {
                let prec = self.re.prec;
                (self.re, -BigFloat::pi_over_2(prec))
            }
            _ => {
                let r = (&self.re * &self.re + &self.im * &self.im).sqrt();
                let t = self.im.atan2(self.re);
                (r, t)
            }
        }
    }
    fn from_polar(r: BigFloat, t: BigFloat) -> Self {
        if t.is_zero() {
            let prec = r.prec;
            return Self {
                re: r,
                im: BigFloat::new_prec(prec),
            };
        }
        let (sin, cos) = t.sin_cos();
        Self {
            re: cos * &r,
            im: sin * r,
        }
    }
}
macro_rules! impl_float {
    ($ty:ty) => {
        impl ComplexFuns<$ty> for Complex<$ty> {
            fn to_polar(self) -> ($ty, $ty) {
                match (self.re.is_zero(), self.im.is_zero()) {
                    (false, true) if self.re.is_sign_positive() => (self.re, 0.0),
                    (false, true) => (self.re, <$ty>::PI),
                    (true, false) if self.im.is_sign_positive() => (self.re, <$ty>::PI_OVER_2),
                    (true, false) => (self.re, -<$ty>::PI_OVER_2),
                    _ => {
                        let r = (&self.re * &self.re + &self.im * &self.im).sqrt();
                        let t = self.im.atan2(self.re);
                        (r, t)
                    }
                }
            }
            fn from_polar(r: $ty, t: $ty) -> Self {
                if t.is_zero() {
                    return Self { re: r, im: 0.0 };
                }
                let (sin, cos) = t.sin_cos();
                Self {
                    re: cos * &r,
                    im: sin * r,
                }
            }
        }
        impl Pow<i64> for Complex<$ty> {
            type Output = Self;
            fn pow(self, exp: i64) -> Self::Output {
                let (r, t) = self.to_polar();
                #[allow(clippy::cast_precision_loss)]
                Self::from_polar(r.pow(exp), t * exp as $ty)
            }
        }
    };
}
impl_float!(f64);
impl_float!(f32);
