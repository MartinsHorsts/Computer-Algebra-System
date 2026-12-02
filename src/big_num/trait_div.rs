use crate::big_num::types::*;
use crate::parser::driver::Number;
use std::ops::{Div, Rem};

// Improved Division by invariant Integers - Niels Moller and Torbjorn Granlund
// https://gmplib.org/~tege/division-paper.pdf

impl BigUInt {
    fn div_magnitudes(self, divisor: BigUInt) -> (BigUInt, BigUInt) {
        if self < divisor {
            return (BigUInt { arms: vec![0u64] }, self);
        }

        let divisor_length: usize = divisor.arms.len();

        if divisor_length == 1 {
            let shift: u64 = divisor.arms[0].leading_zeros() as u64;
            let d: u64 = divisor.arms[0] << shift;
            let v: u64 = reciprocal_2by1(d);
            let shifted_num: BigUInt = self << shift;
            let mut q: Vec<u64> = vec![0u64; shifted_num.arms.len()];
            let mut r: u64 = 0u64;
            for j in (0..shifted_num.arms.len()).rev() {
                let (qj, rj) = div_2by1(r, shifted_num.arms[j], d, v);
                q[j] = qj;
                r = rj;
            }
            return (
                BigUInt { arms: q }.normalise(),
                BigUInt {
                    arms: vec![r >> shift],
                },
            );
        } else {
            let shift: u64 = divisor.arms[divisor_length - 1].leading_zeros() as u64;
            let mut d: BigUInt = if shift == 0 {
                divisor
            } else {
                divisor << shift
            };
            d.arms.truncate(divisor_length);
            let original_len: usize = self.arms.len();
            let mut u: BigUInt = self << shift;

            let d1: u64 = d.arms[divisor_length - 1];
            let d0: u64 = d.arms[divisor_length - 2];
            let v: u64 = reciprocal_3by2(d1, d0);

            let total: usize = (original_len + 1).max(divisor_length + 1);
            if u.arms.len() < total {
                u.arms.resize(total, 0);
            }
            let m: usize = u.arms.len() - divisor_length - 1;
            let mut q: Vec<u64> = vec![0u64; m + 1];

            for j in (0..=m).rev() {
                let u2: u64 = u.arms[j + divisor_length];
                let u1: u64 = u.arms[j + divisor_length - 1];
                let mut qhat: u64 = if u2 == d1 && u1 == d0 {
                    u64::MAX
                } else {
                    let u0: u64 = u.arms[j + divisor_length - 2];
                    div3by2(u2, u1, u0, d1, d0, v).0
                };

                let mut carry: u64 = 0u64;
                for i in 0..divisor_length {
                    let prod: u128 = qhat as u128 * d.arms[i] as u128 + carry as u128;
                    let low: u64 = prod as u64;
                    carry = (prod >> 64) as u64;
                    let (diff, borrow) = u.arms[j + i].overflowing_sub(low);
                    u.arms[j + i] = diff;
                    carry += borrow as u64;
                }

                let (diff, borrow) = u.arms[j + divisor_length].overflowing_sub(carry);
                u.arms[j + divisor_length] = diff;

                if borrow {
                    qhat -= 1;
                    let mut c: u64 = 0u64;
                    for i in 0..divisor_length {
                        let (s1, c1) = u.arms[j + i].overflowing_add(d.arms[i]);
                        let (s2, c2) = s1.overflowing_add(c);
                        u.arms[j + i] = s2;
                        c = (c1 as u64) + (c2 as u64);
                    }
                    u.arms[j + divisor_length] = u.arms[j + divisor_length].wrapping_add(c);
                }
                q[j] = qhat;
            }

            let rem_arms: Vec<u64> = u.arms[..divisor_length].to_vec();
            let rem: BigUInt = BigUInt { arms: rem_arms } >> shift as u64;

            (BigUInt { arms: q }.normalise(), rem.normalise())
        }
    }
}

impl Div<BigInt> for BigInt {
    type Output = (BigInt, BigInt);

    fn div(self, rhs: Self) -> Self::Output {
        match (self.sign, rhs.sign) {
            (Sign::Positive, Sign::Positive) | (Sign::Negative, Sign::Negative) => {
                let (ans, rem) = self.data.div_magnitudes(rhs.data);
                (
                    BigInt {
                        sign: if ans.is_zero() { Sign::Zero } else { self.sign },
                        data: ans,
                    },
                    BigInt {
                        sign: if rem.is_zero() {
                            Sign::Zero
                        } else {
                            Sign::Positive
                        },
                        data: if rem.is_zero() {
                            BigUInt { arms: vec![0u64] }
                        } else {
                            rem
                        },
                    },
                )
            }
            (Sign::Positive, Sign::Negative) | (Sign::Negative, Sign::Positive) => {
                let (ans, rem) = self.data.div_magnitudes(rhs.data);
                (
                    BigInt {
                        sign: if ans.is_zero() { Sign::Zero } else { self.sign },
                        data: ans,
                    },
                    BigInt {
                        sign: if rem.is_zero() {
                            Sign::Zero
                        } else {
                            Sign::Positive
                        },
                        data: if rem.is_zero() {
                            BigUInt { arms: vec![0u64] }
                        } else {
                            rem
                        },
                    },
                )
            }
            (Sign::Zero, Sign::Positive) | (Sign::Zero, Sign::Negative) => (
                BigInt {
                    sign: Sign::Zero,
                    data: BigUInt { arms: vec![0u64] },
                },
                BigInt {
                    sign: Sign::Zero,
                    data: BigUInt { arms: vec![0u64] },
                },
            ),
            (Sign::Zero, Sign::Zero) => {
                todo!();
            } // Throw error (Indeterminate form '0/0')
            (_, Sign::Zero) => {
                todo!();
            } // Throw error (Attempted div by 0)
        }
    }
}

fn reciprocal_2by1(d: u64) -> u64 {
    debug_assert!(d >= 1 << 63);
    ((u128::MAX / d as u128) - (1u128 << 64)) as u64
}

fn div_2by1(u1: u64, u0: u64, d: u64, v: u64) -> (u64, u64) {
    let vu1: u128 = v as u128 * u1 as u128;
    let mut q1: u64 = (vu1 >> 64) as u64;
    let q0_low: u64 = vu1 as u64;

    let (q0, carry) = q0_low.overflowing_add(u0);
    q1 = q1.wrapping_add(u1).wrapping_add(carry as u64);

    q1 = q1.wrapping_add(1);
    let mut r: u64 = u0.wrapping_sub(q1.wrapping_mul(d));

    if r > q0 {
        q1 = q1.wrapping_sub(1);
        r = r.wrapping_add(d);
    }

    if r >= d {
        q1 = q1.wrapping_add(1);
        r -= d;
    }

    (q1, r)
}

fn reciprocal_3by2(d1: u64, d0: u64) -> u64 {
    let mut v: u64 = reciprocal_2by1(d1);
    let mut p: u64 = d1.wrapping_mul(v);

    p = p.wrapping_add(d0);
    if p < d0 {
        v -= 1;
        let mask: u64 = if p >= d1 { u64::MAX } else { 0 };
        p = p.wrapping_sub(d1);
        v = v.wrapping_add(mask);
        p = p.wrapping_sub(mask & d1);
    }

    let full: u128 = d0 as u128 * v as u128;
    let t1: u64 = (full >> 64) as u64;
    let t0: u64 = full as u64;

    p = p.wrapping_add(t1);
    if p < t1 {
        v -= 1;
        if p >= d1 && (p > d1 || t0 >= d0) {
            v -= 1;
        }
    }

    v
}

fn div3by2(u2: u64, u1: u64, u0: u64, d1: u64, d0: u64, v: u64) -> (u64, u64, u64) {
    let d: u128 = ((d1 as u128) << 64) | d0 as u128;

    let vu2: u128 = v as u128 * u2 as u128;
    let mut q1: u64 = (vu2 >> 64) as u64;
    let q0_low: u64 = vu2 as u64;

    let (q0, carry) = q0_low.overflowing_add(u1);
    q1 = q1.wrapping_add(u2).wrapping_add(carry as u64);

    let r1_word: u64 = u1.wrapping_sub(q1.wrapping_mul(d1));

    let t: u128 = d0 as u128 * q1 as u128;
    let r1_u0: u128 = ((r1_word as u128) << 64) | u0 as u128;
    let mut r: u128 = r1_u0.wrapping_sub(d).wrapping_sub(t);

    q1 = q1.wrapping_add(1);

    if (r >> 64) as u64 >= q0 {
        q1 = q1.wrapping_sub(1);
        r = r.wrapping_add(d);
    }
    if r >= d {
        q1 = q1.wrapping_add(1);
        r = r.wrapping_sub(d);
    }

    (q1, (r >> 64) as u64, r as u64)
}

impl Rem for BigInt {
    type Output = BigInt;

    fn rem(self, rhs: Self) -> Self::Output {
        if rhs.sign == Sign::Zero {
            panic!(
                "Attempt divide by 0, Check for div by 0 should be done before calling divide function"
            )
        }

        if self.sign == Sign::Zero {
            return self;
        }

        let rem_mag = self.data.rem_magnitudes(rhs.data);

        if rem_mag.is_zero() {
            return BigInt::zero();
        } else {
            BigInt {
                sign: self.sign.clone(),
                data: rem_mag,
            }
        }
    }
}

impl BigUInt {
    fn rem_magnitudes(self, divisor: BigUInt) -> BigUInt {
        if self < divisor {
            return self;
        }

        let mut set_bits: u32 = 0;
        let mut bit_pos: u32 = 0;
        let mut limb_id: u32 = 0;

        for (i, &limb) in divisor.arms.iter().enumerate() {
            let ones = limb.count_ones();
            set_bits += ones;
            if ones > 0 {
                limb_id = i as u32;
                bit_pos = limb.trailing_zeros();
            }
        }

        if set_bits == 1 {
            let mut rem_arms: Vec<u64> = self.arms[0..=(limb_id as usize)].to_vec();
            let mask = (1u64 << bit_pos) - 1;
            rem_arms[limb_id as usize] &= mask;
        }

        if divisor.arms.len() == 1 {
            let d = divisor.arms[0] as u128;
            let mut rem = 0u128;

            for &limb in self.arms.iter().rev() {
                rem = ((rem << 64) | (limb as u128)) % d;
            }

            return BigUInt {
                arms: vec![rem as u64],
            }
            .normalise();
        }

        return BigUInt::zero();
    }
}

impl Div for BigRational {
    type Output = BigRational;

    fn div(self, rhs: Self) -> Self::Output {
        if rhs.numerator == BigInt::zero() {
            panic!(
                "Attempt divide by 0, Check for div by 0 should be done before calling divide function"
            )
        }

        let inverse_rhs = BigRational {
            sign: rhs.sign,
            numerator: rhs.denominator,
            denominator: rhs.numerator,
        };

        return (self * inverse_rhs).normalise();
    }
}

impl Div for Number {
    type Output = Number;

    fn div(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Number::Int(num1), Number::Int(num2)) => {
                let sign;
                match (num1.sign, num2.sign) {
                    (Sign::Positive, Sign::Positive) | (Sign::Negative, Sign::Negative) => {
                        sign = Sign::Positive;
                    }
                    (Sign::Negative, Sign::Positive) | (Sign::Positive, Sign::Negative) => {
                        sign = Sign::Negative;
                    }
                    (Sign::Zero, Sign::Positive) | (Sign::Zero, Sign::Negative) => {
                        return Number::Int(BigInt::zero());
                    }
                    (_, Sign::Zero) => {
                        panic!(
                            "Attempt divide by 0, Check for div by 0 should be done before calling divide function"
                        )
                    }
                }

                let (result, remainder) = num1.clone() / num2.clone();

                if remainder == BigInt::zero() {
                    return Number::Int(result);
                } else {
                    return Number::Rational(
                        BigRational {
                            sign,
                            numerator: num1,
                            denominator: num2,
                        }
                        .normalise(),
                    );
                }
            }
            (Number::Int(int), Number::Rational(num2)) => {
                let num1 = BigRational {
                    sign: int.sign.clone(),
                    numerator: int.clone(),
                    denominator: BigInt::one(),
                };

                return Number::Rational((num1 / num2).normalise());
            }
            (Number::Rational(num1), Number::Int(int)) => {
                let num2 = BigRational {
                    sign: int.sign.clone(),
                    numerator: int.clone(),
                    denominator: BigInt::one(),
                };

                return Number::Rational((num1 / num2).normalise());
            }
            (Number::Rational(num1), Number::Rational(num2)) => {
                return Number::Rational((num1 / num2).normalise());
            }
        }
    }
}
