use malachite::base::num::conversion::string::options::FromSciStringOptions;
use malachite::base::num::logic::traits::SignificantBits as _;
use malachite::float::BigExponentFloat;
pub const DEFAULT_PREC: u64 = 512;
#[derive(Clone, Debug)]
pub struct BigFloat {
    pub float: BigExponentFloat,
    pub prec: u64,
}
impl BigFloat {
    pub fn is_zero(&self) -> bool {
        self.float.is_zero()
    }
    pub fn is_sign_positive(&self) -> bool {
        self.float.is_sign_positive()
    }
    pub fn phi(prec: u64) -> Self {
        Self::new(BigExponentFloat::phi_prec(prec).0, prec)
    }
    pub fn e(prec: u64) -> Self {
        Self::new(BigExponentFloat::e_prec(prec).0, prec)
    }
    pub fn tau(prec: u64) -> Self {
        Self::new(BigExponentFloat::tau_prec(prec).0, prec)
    }
    pub fn pi(prec: u64) -> Self {
        Self::new(BigExponentFloat::pi_prec(prec).0, prec)
    }
    pub fn pi_over_2(prec: u64) -> Self {
        Self::new(BigExponentFloat::pi_over_2_prec(prec).0, prec)
    }
    pub fn pi_over_4(prec: u64) -> Self {
        Self::new(BigExponentFloat::pi_over_4_prec(prec).0, prec)
    }
    #[must_use]
    pub fn sqrt(self) -> Self {
        self.with_prec_unary(|v, p| v.sqrt_prec(p).0)
    }
    #[must_use]
    pub fn atan2(self, other: Self) -> Self {
        self.with_prec(other, |y, x, p| y.atan2_prec(x, p).0)
    }
    #[must_use]
    pub fn exp(self) -> Self {
        self.with_prec_unary(|v, p| v.exp_prec(p).0)
    }
    #[must_use]
    pub fn ln(self) -> Self {
        self.with_prec_unary(|v, p| v.ln_prec(p).0)
    }
    #[must_use]
    pub fn gamma(self) -> Self {
        self.with_prec_unary(|v, p| v.gamma_prec(p).0)
    }
    #[must_use]
    pub fn cos(self) -> Self {
        self.with_prec_unary(|v, p| v.cos_prec(p).0)
    }
    #[must_use]
    pub fn sin(self) -> Self {
        self.with_prec_unary(|v, p| v.sin_prec(p).0)
    }
    #[must_use]
    pub fn sin_cos(self) -> (Self, Self) {
        self.with_prec_unary_tuple(|v, p| {
            let (a, b, _, _) = v.sin_cos_prec(p);
            (a, b)
        })
    }
    pub fn parse(base: u8, prec: u64, str: &str) -> Option<Self> {
        let mut options = FromSciStringOptions::default();
        options.set_base(base);
        let (float, _) = BigExponentFloat::from_sci_string_with_options_prec(
            str,
            options,
            prec.max(16 * u64::try_from(str.len()).unwrap()),
        )?;
        Some(Self::new(float, prec))
    }
    pub fn new(float: BigExponentFloat, prec: u64) -> Self {
        Self { float, prec }.with_new_prec()
    }
    pub fn new_prec(prec: u64) -> Self {
        Self::new(BigExponentFloat::default(), prec)
    }
    pub fn max_prec(&self, other: &Self) -> u64 {
        Self::max_prec_many([self, other])
    }
    pub fn max_bits(&self, other: &Self) -> u64 {
        Self::max_bits_many([self, other])
    }
    pub fn additional_prec(&self, other: &Self) -> u64 {
        Self::additional_prec_many([self, other])
    }
    pub fn max_prec_many<const N: usize>(vals: [&Self; N]) -> u64 {
        vals.iter().map(|v| v.prec).max().unwrap()
    }
    pub fn max_bits_many<const N: usize>(vals: [&Self; N]) -> u64 {
        vals.iter().map(|v| v.bits()).max().unwrap()
    }
    pub fn additional_prec_many<const N: usize>(vals: [&Self; N]) -> u64 {
        Self::max_prec_many(vals) + Self::max_bits_many(vals)
    }
    pub fn unary_prec(&self) -> u64 {
        Self::additional_prec_many([self])
    }
    pub fn bits(&self) -> u64 {
        self.float.significant_bits()
    }
    fn set_new_prec(&mut self) {
        self.prec = self.prec.max(self.float.significant_bits());
    }
    fn with_new_prec(mut self) -> Self {
        self.set_new_prec();
        self
    }
    #[must_use]
    pub fn with_prec_many<F, const N: usize>(vals: [Self; N], f: F) -> Self
    where
        F: FnOnce([BigExponentFloat; N], u64) -> BigExponentFloat,
    {
        let prec = Self::max_prec_many(vals.each_ref());
        let additional = Self::additional_prec_many(vals.each_ref());
        let float = f(vals.map(|v| v.float), additional);
        Self::new(float, prec).with_new_prec()
    }
    #[must_use]
    pub fn with_prec_ref_many<F, const N: usize>(vals: [&Self; N], f: F) -> Self
    where
        F: FnOnce([&BigExponentFloat; N], u64) -> BigExponentFloat,
    {
        let prec = Self::max_prec_many(vals);
        let additional = Self::additional_prec_many(vals);
        let float = f(vals.map(|v| &v.float), additional);
        Self::new(float, prec).with_new_prec()
    }
    pub fn with_prec_mut_many<F, const N: usize>(&mut self, vals: [Self; N], f: F)
    where
        F: FnOnce(&mut BigExponentFloat, [BigExponentFloat; N], u64),
    {
        let prec = self.prec.max(Self::max_prec_many(vals.each_ref()));
        let additional = prec + self.bits().max(Self::max_bits_many(vals.each_ref()));
        f(&mut self.float, vals.map(|v| v.float), additional);
        self.prec = prec;
        self.set_new_prec();
    }
    pub fn with_prec_mut_ref_many<F, const N: usize>(&mut self, vals: [&Self; N], f: F)
    where
        F: FnOnce(&mut BigExponentFloat, [&BigExponentFloat; N], u64),
    {
        let prec = self.prec.max(Self::max_prec_many(vals));
        let additional = prec + self.bits().max(Self::max_bits_many(vals));
        f(&mut self.float, vals.map(|v| &v.float), additional);
        self.prec = prec;
        self.set_new_prec();
    }
    #[must_use]
    pub fn with_prec<F>(self, rhs: Self, f: F) -> Self
    where
        F: FnOnce(BigExponentFloat, BigExponentFloat, u64) -> BigExponentFloat,
    {
        Self::with_prec_many([self, rhs], |[a, b], p| f(a, b, p))
    }
    #[must_use]
    pub fn with_prec_ref<F>(self, rhs: &Self, f: F) -> Self
    where
        F: FnOnce(BigExponentFloat, &BigExponentFloat, u64) -> BigExponentFloat,
    {
        let prec = self.max_prec(rhs);
        let additional = self.additional_prec(rhs);
        let float = f(self.float, &rhs.float, additional);
        Self::new(float, prec).with_new_prec()
    }
    #[must_use]
    pub fn with_prec_ref_ref<F>(&self, rhs: &Self, f: F) -> Self
    where
        F: FnOnce(&BigExponentFloat, &BigExponentFloat, u64) -> BigExponentFloat,
    {
        Self::with_prec_ref_many([self, rhs], |[a, b], p| f(a, b, p))
    }
    #[must_use]
    pub fn with_prec_ref_val<F>(&self, rhs: Self, f: F) -> Self
    where
        F: FnOnce(&BigExponentFloat, BigExponentFloat, u64) -> BigExponentFloat,
    {
        let prec = self.max_prec(&rhs);
        let additional = self.additional_prec(&rhs);
        let float = f(&self.float, rhs.float, additional);
        Self::new(float, prec).with_new_prec()
    }
    pub fn with_prec_mut_ref<F>(&mut self, rhs: &Self, f: F)
    where
        F: FnOnce(&mut BigExponentFloat, &BigExponentFloat, u64),
    {
        self.with_prec_mut_ref_many([rhs], |a, [b], p| f(a, b, p));
    }
    pub fn with_prec_mut_val<F>(&mut self, rhs: Self, f: F)
    where
        F: FnOnce(&mut BigExponentFloat, BigExponentFloat, u64),
    {
        self.with_prec_mut_many([rhs], |a, [b], p| f(a, b, p));
    }
    #[must_use]
    pub fn with_prec_unary<F>(self, f: F) -> Self
    where
        F: FnOnce(BigExponentFloat, u64) -> BigExponentFloat,
    {
        let prec = self.prec;
        let additional = self.unary_prec();
        let float = f(self.float, additional);
        Self::new(float, prec).with_new_prec()
    }
    #[must_use]
    pub fn with_prec_ref_unary<F>(&self, f: F) -> Self
    where
        F: FnOnce(&BigExponentFloat, u64) -> BigExponentFloat,
    {
        let prec = self.prec;
        let additional = self.unary_prec();
        let float = f(&self.float, additional);
        Self::new(float, prec).with_new_prec()
    }
    pub fn with_prec_mut_unary<F>(&mut self, f: F)
    where
        F: FnOnce(&mut BigExponentFloat, u64),
    {
        let additional = self.unary_prec();
        f(&mut self.float, additional);
        self.set_new_prec();
    }
    #[must_use]
    pub fn with_prec_unary_tuple<F>(self, f: F) -> (Self, Self)
    where
        F: FnOnce(BigExponentFloat, u64) -> (BigExponentFloat, BigExponentFloat),
    {
        let prec = self.prec;
        let additional = self.unary_prec();
        let (a, b) = f(self.float, additional);
        (
            Self::new(a, prec).with_new_prec(),
            Self::new(b, prec).with_new_prec(),
        )
    }
}
