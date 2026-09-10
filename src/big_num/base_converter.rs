use crate::big_num::types::{BigInt, Sign};
const MAX_BASE10_DIGITS: usize = 19;

/// Consumes a String input and returns to BigInt Type
/// UNTESTED - Number is positive by default but negative numbers implemented

pub fn denary_to_big_int(str: String) -> BigInt {
    let mut big_int = BigInt::zero();

    let mut str_chunks: Vec<String> = Vec::new();
    let mut remaining_str: &str = &str;
    let mut is_negative = false;

    if str.contains('-') {
        // Check if the input string contains the negative sign - Sign is automatically changed from addition later
        is_negative = true;
    }

    while !remaining_str.is_empty() {
        // Split string into chunks of up to 19 digits (Most digits that can be stored in u64)
        let split_id = std::cmp::min(MAX_BASE10_DIGITS, remaining_str.len());

        let (chunk, rest) = remaining_str.split_at(split_id);
        str_chunks.push(chunk.to_string());
        remaining_str = rest;
    }

    for chunk in str_chunks {
        // Shift over current number by the length of the next chunk and add the new chunk
        let shift = 10u64.pow(chunk.len() as u32);
        big_int = big_int * shift;
        big_int = big_int + chunk.parse::<u64>().unwrap();
    }

    if is_negative {
        // Change sign to negative after string is consumed
        big_int.sign = Sign::Negative;
    }

    big_int
}
