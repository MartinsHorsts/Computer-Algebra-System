use std::fmt::Display;

use crate::big_num::{base_converter::denary_to_big_int, types::*};

impl Display for BigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sign = self.sign;

        if self.data.is_zero() || self.sign == Sign::Zero {
            return write!(f, "0");
        }

        let sign_str = if sign != Sign::Negative {
            "".to_string()
        } else {
            "-".to_string()
        };
        let mut num_as_str: String = Default::default();
        let mut big_int_div_10: (BigInt, BigInt) = (self.clone(), BigInt::zero());
        while big_int_div_10.0 != BigInt::zero() {
            big_int_div_10 = big_int_div_10.0 / denary_to_big_int("10".to_string());
            let mut remainder_as_string: String = big_int_div_10.1.data.arms[0].to_string(); // Cast Remainder BigInt -> u64 -> String
            remainder_as_string.push_str(&num_as_str);
            num_as_str = remainder_as_string;
            big_int_div_10.0.check_if_zero();
        }
        write!(f, "{}{}", sign_str, num_as_str)
    }
}
