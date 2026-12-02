use crate::big_num::types::*;
/// Calculates the Greatest Common Denominator of 2 BigInts (Consumes both inputs)
pub fn gcd(mut u: BigInt, mut v: BigInt) -> BigInt {
    // Base cases: gcd(n, 0) = gcd(0, n) = n
    if u == BigInt::zero() {
        return v;
    } else if v == BigInt::zero() {
        return u;
    }

    // Using identities 2 and 3:
    // gcd(2^k u, 2^j v) = 2^k gcd(u, v) with u, v odd and k = min(i, j)
    // 2^k is the greatest power of two that divides both 2^i u and 2^j v
    let i: u64 = u.trailing_zeros();
    u >>= i;
    let j: u64 = v.trailing_zeros();
    v >>= j;
    let k: u64 = i.min(j);

    loop {
        // u and v are odd at the start of the loop
        debug_assert!(
            (u.clone() % BigInt::cast_unsigned(2)).data == BigUInt::one(),
            "u = {} should be odd",
            u
        );
        debug_assert!(
            (v.clone() % BigInt::cast_unsigned(2)).data == BigUInt::one(),
            "v = {} should be odd",
            v
        );

        // Swap if necessary so u ≤ v
        if &u > &v {
            (u, v) = (v, u);
        }

        // Identity 4: gcd(u, v) = gcd(u, v-u) as u ≤ v and u, v are both odd
        v -= u.clone();
        // v is now even

        if v == BigInt::zero() {
            // Identity 1: gcd(u, 0) = u
            // The shift by k is necessary to add back the 2^k factor that was removed before the loop
            return u << k;
        }

        // Identity 3: gcd(u, 2ʲ v) = gcd(u, v) as u is odd
        v >>= v.trailing_zeros();
    }
}

/// Calculates the Lowest Common Multiple of 2 BigInts
pub fn lcm(u: BigInt, v: BigInt) -> BigInt {
    let gcd = gcd(u.clone(), v.clone());
    let product = u * v;
    let (lcm, rem) = product / gcd;
    debug_assert!(rem == BigInt::zero(), "lcm = {}, rem = {}", lcm, rem);
    return lcm;
}

impl BigInt {
    pub fn trailing_zeros(&self) -> u64 {
        let mut zero_count: u64 = 0;
        for &arm in self.data.arms.iter() {
            // Iterate over all arms starting from least significant
            if arm == 0 {
                // If the entire arm is 0 add 64 to the 0 count
                zero_count += 64;
            } else {
                // Arm is not 0 so we end loop and add remaining trailing_zeros to zero count
                zero_count += arm.trailing_zeros() as u64;
                return zero_count;
            }
        }
        return zero_count;
    }
}
