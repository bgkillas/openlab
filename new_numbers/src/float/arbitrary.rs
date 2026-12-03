use malachite::base::num::logic::traits::SignificantBits as _;
use malachite::float::BigExponentFloat;
#[derive(Clone, Debug)]
pub struct BigFloat {
    pub float: BigExponentFloat,
    pub prec: u64,
}
impl BigFloat {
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
    #[must_use]
    pub fn with_prec_many<F, const N: usize>(vals: [Self; N], f: F) -> Self
    where
        F: FnOnce([BigExponentFloat; N], u64) -> BigExponentFloat,
    {
        let prec = Self::max_prec_many(vals.each_ref());
        let additional = Self::additional_prec_many(vals.each_ref());
        Self {
            float: f(vals.map(|v| v.float), additional),
            prec,
        }
    }
    #[must_use]
    pub fn with_prec_ref_many<F, const N: usize>(vals: [&Self; N], f: F) -> Self
    where
        F: FnOnce([&BigExponentFloat; N], u64) -> BigExponentFloat,
    {
        let prec = Self::max_prec_many(vals);
        let additional = Self::additional_prec_many(vals);
        Self {
            float: f(vals.map(|v| &v.float), additional),
            prec,
        }
    }
    pub fn with_prec_mut_many<F, const N: usize>(&mut self, vals: [Self; N], f: F)
    where
        F: FnOnce(&mut BigExponentFloat, [BigExponentFloat; N], u64),
    {
        let prec = self.prec.max(Self::max_prec_many(vals.each_ref()));
        let additional = prec + self.bits().max(Self::max_bits_many(vals.each_ref()));
        f(&mut self.float, vals.map(|v| v.float), additional);
        self.prec = prec;
    }
    pub fn with_prec_mut_ref_many<F, const N: usize>(&mut self, vals: [&Self; N], f: F)
    where
        F: FnOnce(&mut BigExponentFloat, [&BigExponentFloat; N], u64),
    {
        let prec = self.prec.max(Self::max_prec_many(vals));
        let additional = prec + self.bits().max(Self::max_bits_many(vals));
        f(&mut self.float, vals.map(|v| &v.float), additional);
        self.prec = prec;
    }
    #[must_use]
    pub fn with_prec<F>(self, rhs: Self, f: F) -> Self
    where
        F: FnOnce(BigExponentFloat, BigExponentFloat, u64) -> BigExponentFloat,
    {
        let prec = self.max_prec(&rhs);
        let additional = self.additional_prec(&rhs);
        Self {
            float: f(self.float, rhs.float, additional),
            prec,
        }
    }
    #[must_use]
    pub fn with_prec_ref<F>(self, rhs: &Self, f: F) -> Self
    where
        F: FnOnce(BigExponentFloat, &BigExponentFloat, u64) -> BigExponentFloat,
    {
        let prec = self.max_prec(rhs);
        let additional = self.additional_prec(rhs);
        Self {
            float: f(self.float, &rhs.float, additional),
            prec,
        }
    }
    #[must_use]
    pub fn with_prec_ref_ref<F>(&self, rhs: &Self, f: F) -> Self
    where
        F: FnOnce(&BigExponentFloat, &BigExponentFloat, u64) -> BigExponentFloat,
    {
        let prec = self.max_prec(rhs);
        let additional = self.additional_prec(rhs);
        Self {
            float: f(&self.float, &rhs.float, additional),
            prec,
        }
    }
    #[must_use]
    pub fn with_prec_ref_val<F>(&self, rhs: Self, f: F) -> Self
    where
        F: FnOnce(&BigExponentFloat, BigExponentFloat, u64) -> BigExponentFloat,
    {
        let prec = self.max_prec(&rhs);
        let additional = self.additional_prec(&rhs);
        Self {
            float: f(&self.float, rhs.float, additional),
            prec,
        }
    }
    pub fn with_prec_mut_ref<F>(&mut self, rhs: &Self, f: F)
    where
        F: FnOnce(&mut BigExponentFloat, &BigExponentFloat, u64),
    {
        let prec = self.max_prec(rhs);
        let additional = self.additional_prec(rhs);
        f(&mut self.float, &rhs.float, additional);
        self.prec = prec;
    }
    pub fn with_prec_mut_val<F>(&mut self, rhs: Self, f: F)
    where
        F: FnOnce(&mut BigExponentFloat, BigExponentFloat, u64),
    {
        let prec = self.max_prec(&rhs);
        let additional = self.additional_prec(&rhs);
        f(&mut self.float, rhs.float, additional);
        self.prec = prec;
    }
}
