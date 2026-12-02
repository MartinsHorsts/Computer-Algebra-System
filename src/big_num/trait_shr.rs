use crate::big_num::types::*;
use std::ops::{Shr, ShrAssign};

impl Shr<u64> for BigInt {
    type Output = BigInt;

    fn shr(self, rhs: u64) -> Self::Output {
        let data = shr(self.data, rhs).normalise();
        let sign = if data.is_zero() {
            Sign::Zero
        } else {
            self.sign
        };
        BigInt { sign, data }
    }
}

impl ShrAssign<u64> for BigInt {
    fn shr_assign(&mut self, rhs: u64) {
        shr_assign(&mut self.data, rhs);
        if self.data.is_zero() {
            self.sign = Sign::Zero;
        }
    }
}

impl Shr<u64> for BigUInt {
    type Output = BigUInt;
    fn shr(self, rhs: u64) -> Self::Output {
        shr(self, rhs as u64).normalise()
    }
}

impl ShrAssign<u64> for BigUInt {
    fn shr_assign(&mut self, rhs: u64) {
        shr_assign(self, rhs);
    }
}

/// Perform a right shift on the input by 'shift' bits.
///
/// Creates a new output number and does not change input data.
///
/// If the shift is greater than the length of the input, BigUInt::zero() returned
fn shr(data: BigUInt, shift: u64) -> BigUInt {
    if shift == 0 {
        return data;
    } // Check if there is 0 shift

    // All variables are specified to be usize to allow for length assignment macro. Usize will compile to u64 for all target systems
    let limb_shift: usize = (shift / 64) as usize;
    let bit_shift: usize = (shift % 64) as usize;
    let current_length: usize = data.arms.len();

    // Check if the shift will shift all current bits out of the number and return 0 if it does
    if current_length <= limb_shift as usize {
        return BigUInt::zero();
    }

    // Set the new max length of the data to the difference between the current length and shift mod 64
    let max_length = data.arms.len() - limb_shift;
    let mut output = BigUInt {
        arms: vec![0u64; max_length],
    };

    // Check if the number is shifted by 0 mod 64 (Only arms are shifted not bits)
    if bit_shift == 0 {
        output.arms.copy_from_slice(&data.arms[limb_shift..])
    } else {
        let mut carry: u64 = 0;
        for i in (0..max_length).rev() {
            let original_index = i + limb_shift; // Find the index of the corresponding index in the original data
            output.arms[i] = (data.arms[original_index] >> bit_shift) | carry; // Set take the data in at original_index and shift it by the shift and store the remaineder in carry
            carry = data.arms[original_index] << (64 - bit_shift);
        }
    }

    return output;
}

/// Perform a left shift on the input by 'shift' bits.
///
/// Allocates a copy of the data and changes the original data
///
/// If the shift is greater than the length of the input, data is set to a single arm with data 0
fn shr_assign(data: &mut BigUInt, shift: u64) {
    if shift == 0 {
        // Check if there is 0 shift
        return;
    }

    // All variables are specified to be usize to allow for length assignment macro. Usize will compile to u64 for all target systems
    let limb_shift: usize = (shift / 64) as usize;
    let bit_shift: usize = (shift % 64) as usize;
    let current_length: usize = data.arms.len();

    // Check if the shift will shift all current bits out of the number and return 0 if it does
    if current_length <= limb_shift as usize {
        *data = BigUInt::zero();
        return;
    }

    // Set the new max length of the data to the difference between the current length and shift mod 64
    if limb_shift > 0 {
        data.arms.drain(0..limb_shift);
    }

    let new_length = data.arms.len();

    // Check if the number is shifted by 0 mod 64 (Only arms are shifted not bits)
    if bit_shift > 0 {
        let mut carry: u64 = 0u64;
        for i in (0..new_length).rev() {
            let current = data.arms[i]; // Find the index of the corresponding index in the original data
            data.arms[i] = (current >> bit_shift) | carry; // Set take the data in at original_index and shift it by the shift and store the remaineder in carry
            carry = current << (64 - bit_shift);
        }
    }

    data.normalise_self();
}
