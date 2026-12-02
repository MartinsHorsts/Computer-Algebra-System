use crate::big_num::gcd::lcm;
use crate::big_num::types::*;
use crate::parser::driver::Number;
use std::cmp::Ordering;
use std::ops::{Sub, SubAssign};

impl BigUInt {
    pub fn sub_magnitude(&self, other: &BigUInt) -> BigUInt {
        let mut borrow: u64 = 0;
        let max_length = std::cmp::max(self.arms.len(), other.arms.len());
        let mut result_arms: Vec<u64> = vec![0u64; max_length];

        for i in 0..max_length {
            let a = self.arms.get(i).copied().unwrap_or(0);
            let b = other.arms.get(i).copied().unwrap_or(0);

            let (arm_diff, underflow) = a.overflowing_sub(b);
            let (borrow_diff, underflow_borrow) = arm_diff.overflowing_sub(borrow);

            result_arms[i] = borrow_diff;

            borrow = if underflow || underflow_borrow { 1 } else { 0 }
        }

        BigUInt { arms: result_arms }
    }

    pub fn sub_u64(&self, other: &u64) -> BigUInt {
        let mut borrow: u64 = 0;
        let max_length = self.arms.len();
        let mut result_arms: Vec<u64> = vec![0u64; max_length];

        let first = self.arms[0];
        let (arm_diff, underflow) = first.overflowing_sub(*other);
        let (borrow_diff, underflow_borrow) = arm_diff.overflowing_sub(borrow);
        result_arms[0] = borrow_diff;
        borrow = 1;

        if underflow || underflow_borrow {
            for i in 1..max_length {
                let a = self.arms.get(i).copied().unwrap_or(0);

                let (arm_diff, underflow) = a.overflowing_sub(0);
                let (borrow_diff, underflow_borrow) = arm_diff.overflowing_sub(borrow);

                result_arms[i] = borrow_diff;

                borrow = if underflow || underflow_borrow { 1 } else { 0 }
            }
        }
        BigUInt { arms: result_arms }.normalise()
    }

    pub fn sub_assing_magnitudes(&mut self, other: &BigUInt) {
        let mut borrow = 0;
        for i in 0..self.arms.len() {
            let a = self.arms[i];
            let b = other.arms.get(i).copied().unwrap_or(0);

            let (diff1, underflow1) = a.overflowing_sub(b);
            let (diff2, underflow2) = diff1.overflowing_sub(borrow);

            self.arms[i] = diff2;
            borrow = if underflow1 || underflow2 { 1 } else { 0 }
        }

        while self.arms.len() > 1 && *self.arms.last().unwrap() == 0 {
            self.arms.pop();
        }
    }
}

impl Sub<BigInt> for BigInt {
    type Output = BigInt;

    fn sub(self, rhs: Self) -> Self::Output {
        match (&self.sign, &rhs.sign) {
            (_, Sign::Zero) => self,
            (Sign::Zero, _) => {
                let inverted_sign = if rhs.sign == Sign::Positive {
                    Sign::Negative
                } else {
                    Sign::Positive
                };

                BigInt {
                    sign: inverted_sign,
                    data: rhs.data,
                }
            }
            (Sign::Positive, Sign::Positive) => match self.data.cmp(&rhs.data) {
                std::cmp::Ordering::Greater => BigInt {
                    sign: Sign::Positive,
                    data: self.data.sub_magnitude(&rhs.data).normalise(),
                },
                std::cmp::Ordering::Equal => BigInt::zero(),
                std::cmp::Ordering::Less => BigInt {
                    sign: Sign::Negative,
                    data: rhs.data.sub_magnitude(&self.data).normalise(),
                },
            },
            (Sign::Positive, Sign::Negative) => {
                self + BigInt {
                    sign: Sign::Positive,
                    data: rhs.data,
                }
            }
            (Sign::Negative, Sign::Positive) => BigInt {
                sign: Sign::Negative,
                data: self.data.add_magnitude(&rhs.data).normalise(),
            },
            (Sign::Negative, Sign::Negative) => match self.data.cmp(&rhs.data) {
                std::cmp::Ordering::Greater => BigInt {
                    sign: Sign::Negative,
                    data: self.data.sub_magnitude(&rhs.data).normalise(),
                },
                std::cmp::Ordering::Less => BigInt {
                    sign: Sign::Positive,
                    data: rhs.data.sub_magnitude(&self.data).normalise(),
                },
                std::cmp::Ordering::Equal => BigInt::zero(),
            },
        }
    }
}

impl Sub<u64> for BigInt {
    type Output = BigInt;

    fn sub(self, rhs: u64) -> Self::Output {
        match &self.sign {
            Sign::Negative => BigInt {
                sign: Sign::Negative,
                data: self.data.add_u64(rhs),
            },
            Sign::Zero => BigInt {
                sign: Sign::Negative,
                data: BigUInt { arms: vec![rhs] },
            },
            Sign::Positive => match self.data.cmp(&BigUInt::cast_unsigned(rhs)) {
                Ordering::Greater => BigInt {
                    sign: Sign::Positive,
                    data: self.data.sub_u64(&rhs),
                },
                Ordering::Equal => BigInt::zero(),
                Ordering::Less => BigInt {
                    sign: Sign::Negative,
                    data: BigUInt::cast_unsigned(rhs).sub_magnitude(&self.data),
                },
            },
        }
    }
}

impl SubAssign for BigInt {
    fn sub_assign(&mut self, mut rhs: BigInt) {
        match (&self.sign, &rhs.sign) {
            (Sign::Zero, Sign::Zero) => {
                self.sign = Sign::Zero;
                self.data.arms.clear();
                self.data.arms.push(0);
            }
            (Sign::Zero, _) => {
                *self = rhs;
                match self.sign {
                    Sign::Zero => return,
                    Sign::Negative => {
                        self.sign = Sign::Positive;
                    }
                    Sign::Positive => {
                        self.sign = Sign::Negative;
                    }
                }
            }
            (_, Sign::Zero) => return,
            (Sign::Positive, Sign::Positive) => match self.data.cmp(&rhs.data) {
                Ordering::Greater => {
                    self.data.sub_assing_magnitudes(&rhs.data);
                }
                Ordering::Equal => {
                    self.sign = Sign::Zero;
                    self.data.arms.clear();
                    self.data.arms.push(0);
                }
                Ordering::Less => {
                    self.sign = Sign::Negative;
                    rhs.data.sub_assing_magnitudes(&self.data);
                    self.data = rhs.data;
                }
            },
            (Sign::Positive, Sign::Negative) => {
                rhs.sign = Sign::Positive;
                *self += rhs;
            }
            (Sign::Negative, Sign::Positive) => {
                self.sign = Sign::Positive;
                *self += rhs;
                self.sign = Sign::Negative;
            }
            (Sign::Negative, Sign::Negative) => match self.data.cmp(&rhs.data) {
                Ordering::Greater => {
                    self.data.sub_assing_magnitudes(&rhs.data);
                }
                Ordering::Equal => {
                    self.sign = Sign::Zero;
                    self.data.arms.clear();
                    self.data.arms.push(0);
                }
                Ordering::Less => {
                    self.sign = Sign::Positive;
                    rhs.data.sub_assing_magnitudes(&self.data);
                    self.data = rhs.data;
                }
            },
        }
    }
}

impl Sub for BigRational {
    type Output = BigRational;

    fn sub(self, rhs: Self) -> Self::Output {
        let denominator_lcm = lcm(self.denominator.clone(), rhs.denominator.clone());
        let (factor1, _) = denominator_lcm.clone() / self.denominator.clone();
        let (factor2, _) = denominator_lcm.clone() / rhs.denominator.clone();
        let numerator1 = self.numerator.clone() * factor1;
        let numerator2 = rhs.numerator.clone() * factor2;

        match (&self.sign, &rhs.sign) {
            (Sign::Positive, Sign::Positive) => {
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
            (Sign::Positive, Sign::Negative) => {
                return (self
                    + BigRational {
                        sign: Sign::Positive,
                        numerator: rhs.numerator,
                        denominator: rhs.denominator,
                    })
                .normalise();
            }
            (Sign::Negative, Sign::Positive) => BigRational {
                sign: Sign::Negative,
                numerator: numerator1 + numerator2,
                denominator: denominator_lcm,
            }
            .normalise(),
            (Sign::Negative, Sign::Negative) => {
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
            (Sign::Zero, _) => {
                let sign;
                match rhs.sign {
                    Sign::Zero => {
                        sign = Sign::Zero;
                    }
                    Sign::Negative => {
                        sign = Sign::Positive;
                    }
                    Sign::Positive => {
                        sign = Sign::Negative;
                    }
                }
                return BigRational {
                    sign,
                    numerator: rhs.numerator,
                    denominator: rhs.denominator,
                }
                .normalise();
            }
            (_, Sign::Zero) => {
                return self;
            }
        }
    }
}

impl Sub for Number {
    type Output = Number;

    fn sub(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Number::Int(num1), Number::Int(num2)) => return Number::Int(num1 - num2),
            (Number::Int(int), Number::Rational(num2)) => {
                let num1 = BigRational {
                    sign: int.sign.clone(),
                    numerator: int.clone(),
                    denominator: BigInt::one(),
                };

                return Number::Rational((num1 - num2).normalise());
            }
            (Number::Rational(num1), Number::Int(int)) => {
                let num2 = BigRational {
                    sign: int.sign.clone(),
                    numerator: int.clone(),
                    denominator: BigInt::one(),
                };

                return Number::Rational((num1 - num2).normalise());
            }
            (Number::Rational(num1), Number::Rational(num2)) => {
                return Number::Rational((num1 - num2).normalise());
            }
        }
    }
}
