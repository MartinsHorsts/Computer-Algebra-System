use crate::{big_num::types::*, parser::driver::Number};

impl BigRational {
    pub fn check_if_int(self) -> Number {
        if self.denominator == BigInt::one() {
            match self.sign {
                Sign::Positive => {
                    return Number::Int(BigInt {
                        sign: Sign::Positive,
                        data: self.numerator.data,
                    });
                }
                Sign::Negative => {
                    return Number::Int(BigInt {
                        sign: Sign::Negative,
                        data: self.numerator.data,
                    });
                }
                Sign::Zero => return Number::Int(BigInt::zero()),
            }
        }
        return Number::Rational(self);
    }

    pub fn is_zero(&self) -> bool {
        if self.sign == Sign::Zero {
            return true;
        } else {
            if self.numerator.data == BigUInt::zero() {
                return true;
            }
        }
        return false;
    }

    pub fn is_one(&self) -> bool {
        if self.numerator == self.denominator {
            return true;
        }
        return false;
    }

    pub fn is_negative(&self) -> bool {
        if self.sign == Sign::Negative {
            return true;
        }
        return false;
    }

    pub fn negate_self(mut self) {
        match self.sign {
            Sign::Positive => {
                self.sign = Sign::Negative;
            }
            Sign::Negative => self.sign = Sign::Positive,
            Sign::Zero => return,
        }
    }

    pub fn negate(&self) -> BigRational {
        let sign;
        match self.sign {
            Sign::Positive => {
                sign = Sign::Negative;
            }
            Sign::Negative => {
                sign = Sign::Positive;
            }
            Sign::Zero => {
                sign = Sign::Zero;
            }
        }
        BigRational {
            sign,
            numerator: self.numerator.clone(),
            denominator: self.denominator.clone(),
        }
    }

    pub fn cast_signed(num: i64) -> BigRational {
        if num > 0 {
            Self {
                sign: Sign::Positive,
                numerator: BigInt::cast_unsigned(num.unsigned_abs()),
                denominator: BigInt::one(),
            }
        } else if num < 0 {
            Self {
                sign: Sign::Negative,
                numerator: BigInt::cast_unsigned(num.unsigned_abs()),
                denominator: BigInt::one(),
            }
        } else {
            BigRational::zero()
        }
    }

    pub fn cast_unsigned(num: u64) -> BigRational {
        if num != 0 {
            Self {
                sign: Sign::Positive,
                numerator: BigInt::cast_unsigned(num),
                denominator: BigInt::one(),
            }
        } else {
            BigRational::zero()
        }
    }

    pub fn pow_u32(&self, exp: u32) -> Self {
        if exp == 0 {
            return Self::one();
        }

        if self.sign == Sign::Zero {
            return Self::zero();
        }

        let sign = if self.sign == Sign::Negative && exp % 2 == 1 {
            Sign::Negative
        } else {
            Sign::Positive
        };

        return Self {
            sign,
            numerator: self.numerator.pow_u32(exp),
            denominator: self.denominator.pow_u32(exp),
        };
    }

    pub fn nth_root_exact(&self, n: u32) -> Option<Self> {
        if n == 0 {
            return None;
        }

        if n == 1 || self.sign == Sign::Zero {
            return Some(self.clone());
        }

        if self.sign == Sign::Negative && n % 2 == 0 {
            return None;
        }

        let numerator_root = self.numerator.nth_root_exact(n)?;
        let denominator_root = self.denominator.nth_root_exact(n)?;

        return Some(Self {
            sign: self.sign,
            numerator: numerator_root,
            denominator: denominator_root,
        });
    }
}

impl BigInt {
    pub fn pow_u32(&self, mut exp: u32) -> Self {
        if exp == 0 {
            return Self::one();
        }
        let mut base = self.clone();
        let mut result = Self::one();
        while exp > 0 {
            if exp % 2 == 1 {
                result = result * base.clone();
            }
            base = base.clone() * base;
            exp = exp / 2;
        }
        result
    }

    pub fn nth_root_exact(&self, n: u32) -> Option<Self> {
        if n == 0 {
            return None;
        }
        if n == 1 || self.sign == Sign::Zero {
            return Some(self.clone());
        }
        // Even root of a negative integer has no real solution
        if self.sign == Sign::Negative && n % 2 == 0 {
            return None;
        }

        let target = BigInt {
            sign: Sign::Positive,
            data: self.data.clone(),
        };
        let two = Self::cast_unsigned(2);
        let mut low = Self::one();
        let mut high = target.clone();

        while low <= high {
            let (mid, _) = (low.clone() + high.clone()) / two.clone();
            let mid_pow = mid.pow_u32(n);

            if mid_pow == target {
                return Some(BigInt {
                    sign: self.sign,
                    data: mid.data,
                });
            } else if mid_pow < target {
                low = mid + Self::one();
            } else {
                high = mid - Self::one();
            }
        }

        None
    }
}
