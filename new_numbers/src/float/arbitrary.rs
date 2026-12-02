use malachite::base::num::logic::traits::SignificantBits as _;
use malachite::float::BigExponentFloat;
#[derive(Clone, Debug)]
pub struct BigFloat {
    pub float: BigExponentFloat,
    pub prec: u64,
}
impl BigFloat {
    pub fn max_prec(&self, other: &Self) -> u64 {
        self.prec.max(other.prec)
    }
    pub fn max_bits(&self, other: &Self) -> u64 {
        self.bits().max(other.bits())
    }
    pub fn additional_prec(&self, other: &Self) -> u64 {
        self.max_prec(other) + self.max_bits(other)
    }
    pub fn bits(&self) -> u64 {
        self.float.significant_bits()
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
        self.prec = prec;
        f(&mut self.float, &rhs.float, additional);
    }
    pub fn with_prec_mut_val<F>(&mut self, rhs: Self, f: F)
    where
        F: FnOnce(&mut BigExponentFloat, BigExponentFloat, u64),
    {
        let prec = self.max_prec(&rhs);
        let additional = self.additional_prec(&rhs);
        self.prec = prec;
        f(&mut self.float, rhs.float, additional);
    }
}
