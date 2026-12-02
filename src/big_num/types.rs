#[derive(Clone, Copy, Ord, Eq, PartialEq, PartialOrd, Debug)]
pub enum Sign {
    Positive = 3,
    Negative = 1,
    Zero = 2,
}

#[derive(Debug, Clone)]
pub struct BigUInt {
    pub arms: Vec<u64>,
}

#[derive(Debug, Clone)]
pub struct BigInt {
    pub sign: Sign,
    pub data: BigUInt,
}

#[derive(Debug, Clone)]
pub struct BigRational {
    pub sign: crate::big_num::types::Sign,
    pub numerator: crate::big_num::types::BigInt,
    pub denominator: crate::big_num::types::BigInt,
}

impl BigInt {
    pub fn one() -> BigInt {
        BigInt {
            sign: Sign::Positive,
            data: BigUInt { arms: vec![1] },
        }
    }
    pub fn zero() -> BigInt {
        BigInt {
            sign: Sign::Zero,
            data: BigUInt { arms: vec![0] },
        }
    }
}

impl BigUInt {
    pub fn one() -> BigUInt {
        BigUInt { arms: vec![1] }
    }

    pub fn zero() -> BigUInt {
        BigUInt { arms: vec![0] }
    }
}

impl BigRational {
    pub fn one() -> BigRational {
        BigRational {
            sign: Sign::Positive,
            numerator: BigInt::one(),
            denominator: BigInt::one(),
        }
    }

    pub fn zero() -> BigRational {
        BigRational {
            sign: Sign::Zero,
            numerator: BigInt::zero(),
            denominator: BigInt::one(),
        }
    }
}
