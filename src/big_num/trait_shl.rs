use crate::big_num::types::{BigInt, BigUInt};
use std::ops::{Shl, ShlAssign};

impl Shl<u64> for BigInt {
    type Output = BigInt;

    fn shl(self, rhs: u64) -> Self::Output {
        BigInt {
            sign: self.sign,
            data: shl(self.data, rhs),
        }
    }
}

impl ShlAssign<u64> for BigInt {
    fn shl_assign(&mut self, rhs: u64) {
        shl_assign(&mut self.data, rhs);
    }
}

impl Shl<u64> for BigUInt {
    type Output = BigUInt;

    fn shl(self, rhs: u64) -> Self::Output {
        shl(self, rhs)
    }
}

impl ShlAssign<u64> for BigUInt {
    fn shl_assign(&mut self, rhs: u64) {
        shl_assign(self, rhs)
    }
}

/// Perform a left shift on the input by 'shift' bits.
///
/// Creates a new output number and does not change input data.
fn shl(data: BigUInt, shift: u64) -> BigUInt {
    if shift == 0 {
        return data;
    } // Check if there is 0 shift

    // All variables are specified to be usize to allow for length assignment macro. Usize will compile to u64 for all target systems
    let limb_shift: usize = (shift / 64) as usize;
    let bit_shift: usize = (shift % 64) as usize;
    let current_length: usize = data.arms.len();

    // Find the new max length of the number
    let max_length = data.arms.len() + limb_shift + 1;
    let output: BigUInt;

    // Check if the number is shifted by 0 mod 64 (Only arms are shifted not bits)
    if bit_shift == 0 {
        let mut output_arms: Vec<u64> = vec![0u64; limb_shift]; // Create an empty array of length limb_shift
        output_arms.extend_from_slice(&data.arms); // Append the empty array with the previous data
        output = BigUInt { arms: output_arms };
    } else {
        let mut output_arms: Vec<u64> = vec![0u64; max_length]; // Set the new max length
        let mut carry: u64 = 0;

        for i in 0..current_length {
            let new_index = i + limb_shift; // Find the index of the corresponding index in the original data
            let current = data.arms[i];

            output_arms[new_index] = (current << bit_shift) | carry; // Set take the data in at original_index and shift it by the shift and store the remaineder in carry
            carry = current >> (64 - bit_shift);
        }

        if carry > 0 {
            // Check if the carry is empty after the loop finishes
            let top_index = data.arms.len() + limb_shift;
            output_arms[top_index] = carry; // Assign carry to highest arm if left over after loop
        }
        output = BigUInt { arms: output_arms }.normalise();
    }

    return output;
}

/// Perform a right shift on the input by 'shift' bits.
///
/// Allocates a copy of the data and changes the original data
///
/// If the shift is greater than the length of the input, data is set to a single arm with data 0
fn shl_assign(data: &mut BigUInt, shift: u64) {
    if shift == 0 {
        // Check if there is 0 shift
        return;
    }

    // All variables are specified to be usize to allow for length assignment macro. Usize will compile to u64 for all target systems
    let limb_shift: usize = (shift / 64) as usize;
    let bit_shift: usize = (shift % 64) as usize;
    let original_length: usize = data.arms.len();

    // Check if the number is shifted by 0 mod 64 (Only arms are shifted not bits)
    if bit_shift > 0 {
        let mut carry: u64 = 0u64;

        for i in 0..original_length {
            let current: u64 = data.arms[i]; // Find the index of the corresponding index in the original data
            data.arms[i] = (current << bit_shift) | carry; // Set take the data in at original_index and shift it by the shift and store the remaineder in carry
            carry = current >> (64 - bit_shift);
        }

        if carry > 0 {
            data.arms.push(carry);
        }
    }

    if limb_shift > 0 {
        data.arms
            .splice(0..0, std::iter::repeat(0u64).take(limb_shift));
    }

    data.normalise_self();
}
