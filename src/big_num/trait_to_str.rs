use std::fmt::Display as Display;

use crate::big_num::{base_converter::denary_to_big_int, types::BigInt};

impl Display for BigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        while self != &BigInt::zero() {
            let mut big_int_div_10: (BigInt, BigInt) = (self.clone(), BigInt::zero());
            big_int_div_10 = big_int_div_10.0 / denary_to_big_int("10".to_string());
           
        }
        todo!()
    }
    
}