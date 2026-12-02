use crate::big_num::gcd::lcm;
use crate::big_num::types::*;
use crate::parser::driver::Number;
use std::cmp::Ordering;
use std::ops::{Add, AddAssign};

impl BigUInt {
    pub fn add_magnitude(&self, other: &BigUInt) -> BigUInt {
        let mut carry: u64 = 0;
        let max_length = std::cmp::max(self.arms.len(), other.arms.len());
        let mut result_arms = vec![0u64; max_length + 1];

        for i in 0..max_length {
            let a = self.arms.get(i).copied().unwrap_or(0);
            let b = other.arms.get(i).copied().unwrap_or(0);

            let sum = a as u128 + b as u128 + carry as u128;

            result_arms[i] = sum as u64;

            carry = (sum >> 64) as u64;
        }

        if carry > 0 {
            result_arms[max_length] = carry;
        }

        BigUInt { arms: result_arms }
    }

    pub fn add_assign_magnitude(&mut self, other: &BigUInt) {
        let mut carry: u64 = 0;
        let max_length = std::cmp::max(self.arms.len(), other.arms.len()) + 1;
        let capacity = self.arms.capacity();
        if capacity < max_length {
            self.arms.reserve(max_length - capacity);
        }

        for i in 0..max_length {
            let a = self.arms.get(i).copied().unwrap_or(0);
            let b = other.arms.get(i).copied().unwrap_or(0);

            let sum = a as u128 + b as u128 + carry as u128;
            self.arms[i] = sum as u64;
            carry = (sum >> 64) as u64;
        }
    }

    pub fn add_u64(mut self, num: u64) -> BigUInt {
        let mut carry = num as u128;

        for arm in self.arms.iter_mut() {
            if carry == 0 {
                break;
            }

            let sum = *arm as u128 + carry;
            *arm = sum as u64;
            carry = sum >> 64;
        }

        if carry > 0 {
            self.arms.push(carry as u64);
        }

        self
    }
}

impl Add<BigInt> for BigInt {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        match (&self.sign, &rhs.sign) {
            (Sign::Zero, _) => rhs,
            (_, Sign::Zero) => self,
            (Sign::Positive, Sign::Positive) | (Sign::Negative, Sign::Negative) => BigInt {
                sign: self.sign.clone(),
                data: self.data.add_magnitude(&rhs.data).normalise(),
            },
            (Sign::Positive, Sign::Negative) => {
                self - BigInt {
                    sign: Sign::Positive,
                    data: rhs.data,
                }
            }
            (Sign::Negative, Sign::Positive) => {
                rhs - BigInt {
                    sign: Sign::Positive,
                    data: self.data,
                }
            }
        }
    }
}

impl Add<u64> for BigInt {
    type Output = BigInt;

    fn add(mut self, rhs: u64) -> Self::Output {
        if rhs == 0 {
            return self;
        }
        match self.sign {
            Sign::Zero => {
                self.sign = Sign::Positive;
                self.data.arms.clear();
                self.data.arms.push(rhs);
                self
            }
            Sign::Positive => {
                self.data = self.data.add_u64(rhs);
                self
            }
            Sign::Negative => self - rhs,
        }
    }
}

impl AddAssign for BigInt {
    fn add_assign(&mut self, mut rhs: BigInt) {
        match (&self.sign, &rhs.sign) {
            (Sign::Zero, _) => {
                *self = rhs;
            }
            (_, Sign::Zero) => return,
            (Sign::Positive, Sign::Positive) => {
                self.data.add_assign_magnitude(&rhs.data);
            }
            (Sign::Negative, Sign::Positive) => match self.data.cmp(&rhs.data) {
                Ordering::Less => {
                    self.sign = Sign::Positive;
                    rhs.data.sub_assing_magnitudes(&self.data);
                    *self = rhs;
                }
                Ordering::Equal => {
                    *self = BigInt::zero();
                }
                Ordering::Greater => {
                    self.data.sub_assing_magnitudes(&rhs.data);
                }
            },
            (Sign::Positive, Sign::Negative) => match self.data.cmp(&rhs.data) {
                Ordering::Less => {
                    self.sign = Sign::Negative;
                    rhs.data.sub_assing_magnitudes(&self.data);
                    self.data = rhs.data;
                }
                Ordering::Equal => {
                    *self = BigInt::zero();
                }
                Ordering::Greater => {
                    self.data.sub_assing_magnitudes(&rhs.data);
                }
            },
            (Sign::Negative, Sign::Negative) => {
                self.data.add_assign_magnitude(&rhs.data);
            }
        }
    }
}

impl Add for BigRational {
    type Output = BigRational;

    fn add(self, rhs: Self) -> Self::Output {
        let denominator_lcm = lcm(self.denominator.clone(), rhs.denominator.clone());
        let (factor1, _) = denominator_lcm.clone() / self.denominator.clone();
        let (factor2, _) = denominator_lcm.clone() / rhs.denominator.clone();
        let numerator1 = self.numerator.clone() * factor1;
        let numerator2 = rhs.numerator.clone() * factor2;

        match (&self.sign, &rhs.sign) {
            (Sign::Zero, _) => {
                return rhs;
            }
            (_, Sign::Zero) => {
                return self;
            }
            (Sign::Positive, Sign::Positive) => BigRational {
                sign: Sign::Positive,
                numerator: numerator1 + numerator2,
                denominator: denominator_lcm,
            }
            .normalise(),
            (Sign::Positive, Sign::Negative) => {
                let sign;
                let difference;
                match numerator1.cmp(&numerator2) {
                    Ordering::Less => {
                        sign = Sign::Negative;
                        difference = numerator2 - numerator1;
                    }
                    Ordering::Equal => return BigRational::zero(),
                    Ordering::Greater => {
                        sign = Sign::Positive;
                        difference = numerator1 - numerator2;
                    }
                }
                BigRational {
                    sign,
                    numerator: difference,
                    denominator: denominator_lcm,
                }
                .normalise()
            }
            (Sign::Negative, Sign::Positive) => {
                let sign;
                let difference;
                match numerator1.cmp(&numerator2) {
                    Ordering::Less => {
                        sign = Sign::Positive;
                        difference = numerator2 - numerator1;
                    }
                    Ordering::Equal => return BigRational::zero(),
                    Ordering::Greater => {
                        sign = Sign::Negative;
                        difference = numerator1 - numerator2;
                    }
                }
                BigRational {
                    sign,
                    numerator: difference,
                    denominator: denominator_lcm,
                }
                .normalise()
            }
            (Sign::Negative, Sign::Negative) => BigRational {
                sign: Sign::Negative,
                numerator: numerator1 + numerator2,
                denominator: denominator_lcm,
            }
            .normalise(),
        }
    }
}

impl Add for Number {
    type Output = Number;

    fn add(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Number::Int(num1), Number::Int(num2)) => return Number::Int(num1 + num2),
            (Number::Rational(num1), Number::Rational(num2)) => {
                return Number::Rational((num1 + num2).normalise());
            }
            (Number::Rational(num1), Number::Int(int)) => {
                let num2 = BigRational {
                    sign: int.sign.clone(),
                    numerator: int.clone(),
                    denominator: BigInt::one(),
                };

                return Number::Rational((num1 + num2).normalise());
            }
            (Number::Int(int), Number::Rational(num2)) => {
                let num1 = BigRational {
                    sign: int.sign.clone(),
                    numerator: int.clone(),
                    denominator: BigInt::one(),
                };

                return Number::Rational((num1 + num2).normalise());
            }
        }
    }
}
