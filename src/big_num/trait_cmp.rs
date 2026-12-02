use std::cmp::Ordering;

use crate::{
    big_num::{gcd::lcm, types::*},
    parser::driver::Number,
};

impl Eq for BigInt {}

impl PartialEq for BigInt {
    fn eq(&self, other: &Self) -> bool {
        self.sign == other.sign && self.data == other.data
    }
}

impl Ord for BigInt {
    fn cmp(&self, other: &Self) -> Ordering {
        self.sign.cmp(&other.sign).then(self.data.cmp(&other.data))
    }
}

impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.sign.partial_cmp(&other.sign) {
            Some(Ordering::Equal) => {}
            ord => return ord,
        }
        self.data.partial_cmp(&other.data)
    }
}

impl Eq for BigUInt {}

impl PartialEq for BigUInt {
    fn eq(&self, other: &Self) -> bool {
        self.arms == other.arms
    }
}

impl Ord for BigUInt {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.arms.len() > other.arms.len() {
            return Ordering::Greater;
        }
        if self.arms.len() < other.arms.len() {
            return Ordering::Less;
        }

        for i in (0..self.arms.len()).rev() {
            let a = *self.arms.get(i).clone().unwrap();
            let b = *other.arms.get(i).clone().unwrap();
            if a != b {
                if a > b {
                    return Ordering::Greater;
                } else {
                    return Ordering::Less;
                }
            }
        }

        return Ordering::Equal;
    }
}

impl PartialOrd for BigUInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Eq for BigRational {}

impl PartialEq for BigRational {
    fn eq(&self, other: &Self) -> bool {
        self.sign == other.sign
            && self.numerator == other.numerator
            && self.denominator == other.denominator
    }
}

impl Ord for BigRational {
    fn cmp(&self, other: &Self) -> Ordering {
        let lcm = lcm(self.denominator.clone(), other.denominator.clone());
        let (factor1, _) = lcm.clone() / self.denominator.clone();
        let (factor2, _) = lcm / other.denominator.clone();
        self.sign
            .cmp(&other.sign)
            .then((&self.numerator.clone() * &factor1).cmp(&(other.numerator.clone() * factor2)))
    }
}

impl PartialOrd for BigRational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Eq for Number {}

impl PartialEq for Number {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Number::Int(int1), Number::Int(int2)) => {
                return int1 == int2;
            }
            (Number::Int(int1), Number::Rational(num2)) => {
                let int = num2.clone().check_if_int();
                match int {
                    Number::Int(int2) => {
                        return int1 == &int2;
                    }
                    Number::Rational(_) => {
                        return false;
                    }
                }
            }
            (Number::Rational(num1), Number::Int(int2)) => {
                let int = num1.clone().check_if_int();
                match int {
                    Number::Int(int1) => {
                        return &int1 == int2;
                    }
                    Number::Rational(_) => {
                        return false;
                    }
                }
            }
            (Number::Rational(num1), Number::Rational(num2)) => {
                return num1 == num2;
            }
        }
    }
}

impl Ord for Number {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Number::Int(num1), Number::Int(num2)) => {
                return num1.cmp(num2);
            }
            (Number::Int(int), Number::Rational(num2)) => {
                let num1 = BigRational {
                    sign: int.sign,
                    numerator: int.clone(),
                    denominator: BigInt::one(),
                };

                return num1.cmp(num2);
            }
            (Number::Rational(num1), Number::Int(int)) => {
                let num2 = BigRational {
                    sign: int.sign,
                    numerator: int.clone(),
                    denominator: BigInt::one(),
                };

                return num1.cmp(&num2);
            }
            (Number::Rational(num1), Number::Rational(num2)) => {
                return num1.cmp(num2);
            }
        }
    }
}

impl PartialOrd for Number {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
