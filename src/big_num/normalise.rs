use crate::big_num::{gcd::gcd, types::*};

impl BigUInt {
    pub fn normalise(mut self) -> BigUInt {
        while self.arms.len() > 1 && self.arms.last() == Some(&0) {
            self.arms.pop();
        }
        self
    }

    pub fn normalise_self(&mut self) {
        while self.arms.len() > 1 && self.arms.last() == Some(&0) {
            self.arms.pop();
        }
    }

    pub fn is_zero(&self) -> bool {
        if self.arms.len() > 1 {
            return false;
        } else if self.arms.len() == 1 {
            if self.arms[0] == 0u64 {
                return true;
            } else {
                return false;
            }
        } else {
            return true;
        }
    }
}

impl BigInt {
    pub fn check_if_zero(&mut self) {
        if self.data.is_zero() {
            self.sign = super::types::Sign::Zero;
        }
    }

    pub fn negate(&self) -> BigInt {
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
        BigInt {
            sign,
            data: self.data.clone(),
        }
    }
}

impl BigRational {
    pub fn normalise(self) -> BigRational {
        let gcd = gcd(self.numerator.clone(), self.denominator.clone());
        let (mut numerator, _) = self.numerator.clone() / gcd.clone();
        let (mut denominator, _) = self.denominator.clone() / gcd;
        let mut sign = self.sign;
        let change_sign: bool;
        match (numerator.sign, denominator.sign) {
            (_, Sign::Zero) => {
                unimplemented!()
            }
            (Sign::Positive, Sign::Positive) => {
                change_sign = false;
            }
            (Sign::Positive, Sign::Negative) => {
                change_sign = true;
                denominator.sign = Sign::Positive;
            }
            (Sign::Negative, Sign::Positive) => {
                change_sign = true;
                numerator.sign = Sign::Positive;
            }
            (Sign::Negative, Sign::Negative) => {
                change_sign = false;
                denominator.sign = Sign::Positive;
                numerator.sign = Sign::Positive;
            }
            (Sign::Zero, Sign::Positive) => {
                change_sign = false;
                sign = Sign::Zero;
                denominator = BigInt::one();
            }
            (Sign::Zero, Sign::Negative) => {
                change_sign = false;
                sign = Sign::Zero;
                denominator = BigInt::one();
            }
        }

        if change_sign && self.sign != Sign::Zero {
            if self.sign == Sign::Positive {
                sign = Sign::Negative;
            } else {
                sign = Sign::Positive;
            }
        }

        BigRational {
            sign,
            numerator,
            denominator,
        }
    }

    pub fn normalise_self(mut self) {
        let gcd = gcd(self.numerator.clone(), self.denominator.clone());
        let change_sign: bool;
        (self.numerator, _) = self.numerator / gcd.clone();
        (self.denominator, _) = self.denominator / gcd;
        match (self.numerator.sign, self.denominator.sign) {
            (_, Sign::Zero) => {
                unimplemented!()
            }
            (Sign::Positive, Sign::Positive) => {
                change_sign = false;
            }
            (Sign::Positive, Sign::Negative) => {
                change_sign = true;
                self.denominator.sign = Sign::Positive;
            }
            (Sign::Negative, Sign::Positive) => {
                change_sign = true;
                self.numerator.sign = Sign::Positive;
            }
            (Sign::Negative, Sign::Negative) => {
                change_sign = false;
            }
            (Sign::Zero, Sign::Positive) => {
                change_sign = false;
            }
            (Sign::Zero, Sign::Negative) => {
                change_sign = true;
                self.denominator.sign = Sign::Positive;
            }
        }
        if change_sign && self.sign != Sign::Zero {
            if self.sign == Sign::Positive {
                self.sign = Sign::Negative;
            } else {
                self.sign = Sign::Positive;
            }
        }
    }
}
