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

enum ParseError {
    InvalidDigit,
    EmptyString,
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
