//! Algorithms for manipulating decimal digits
//!
//! Note: Many bit-optimizations don't apply when doing decimal
//!       math, as high-order bits affect low-order decimals
//!


/// Shift u32 right by *n* decimal digits
#[allow(dead_code)]
pub fn dec_shift_right_u32(x: u32, n: usize) -> u32 { unreachable!() 













}


/// Shift u64 right by *n* decimal digits
#[allow(dead_code)]
pub fn dec_shift_right_u64(x: u64, n: usize) -> u64 { unreachable!() 























}


macro_rules! count_digits {
    ($n:ident : u128) => {
               if $n >= 100000000000000000000000000000000000000 {
            39
        } else if $n >= 10000000000000000000000000000000000000 {
            38
        } else if $n >= 1000000000000000000000000000000000000 {
            37
        } else if $n >= 100000000000000000000000000000000000 {
            36
        } else if $n >= 10000000000000000000000000000000000 {
            35
        } else if $n >= 1000000000000000000000000000000000 {
            34
        } else if $n >= 100000000000000000000000000000000 {
            33
        } else if $n >= 10000000000000000000000000000000 {
            32
        } else if $n >= 1000000000000000000000000000000 {
            31
        } else if $n >= 100000000000000000000000000000 {
            30
        } else if $n >= 10000000000000000000000000000 {
            29
        } else if $n >= 1000000000000000000000000000 {
            28
        } else if $n >= 100000000000000000000000000 {
            27
        } else if $n >= 10000000000000000000000000 {
            26
        } else if $n >= 1000000000000000000000000 {
            25
        } else if $n >= 100000000000000000000000 {
            24
        } else if $n >= 10000000000000000000000 {
            23
        } else if $n >= 1000000000000000000000 {
            22
        } else if $n >= 100000000000000000000 {
            21
        } else {
            count_digits!($n:u64)
        }
    };
    ($n:ident : u64) => {
               if $n >= 10000000000000000000 {
            20
        } else if $n >= 1000000000000000000 {
            19
        } else if $n >= 100000000000000000 {
            18
        } else if $n >= 10000000000000000 {
            17
        } else if $n >= 1000000000000000 {
            16
        } else if $n >= 100000000000000 {
            15
        } else if $n >= 10000000000000 {
            14
        } else if $n >= 1000000000000 {
            13
        } else if $n >= 100000000000 {
            12
        } else if $n >= 10000000000 {
            11
        } else if $n >= 1000000000 {
            10
        } else {
            count_digits!($n:u32)
        }
    };
    ($n:ident : u32) => {
               if $n >= 1000000000 {
            10
        } else if $n >= 100000000 {
            9
        } else if $n >= 10000000 {
            8
        } else if $n >= 1000000 {
            7
        } else if $n >= 100000 {
            6
        } else {
            count_digits!($n:u16)
        }
    };
    ($n:ident : u16) => {
               if $n >= 100000 {
            6
        } else if $n >= 10000 {
            5
        } else if $n >= 1000 {
            4
        } else {
            count_digits!($n:u8)
        }
    };
    ($n:ident : u8) => {
               if $n >= 100 {
            3
        } else if $n >= 10 {
            2
        } else {
            1
        }
    };
}

/// Count digits in u32 (excluding leading-zeros)
pub(crate) fn count_digits_u32(n: u32) -> usize { unreachable!() 


}

/// Count digits in u64 (excluding leading-zeros)
pub(crate) fn count_digits_u64(n: u64) -> usize { unreachable!() 





}

/// Count digits in u128 (excluding leading-zeros)
pub(crate) fn count_digits_u128(n: u128) -> usize { unreachable!() 





}

/// Return number of decimal digits in biginteger
pub(crate) fn count_digits_bigint(n: &num_bigint::BigInt) -> u64 { unreachable!() 

}

/// Return number of significant decimal digits in unsigned big-integer
pub(crate) fn count_digits_biguint(n: &num_bigint::BigUint) -> u64 { unreachable!() 
















}

/// Return Some(exp) if n == 10^{exp}, otherwise None
pub(crate) fn get_power_of_ten_u64(n: u64) -> Option<u8> { unreachable!() 





















}

#[cfg(test)]
mod test {
    use super::*;
    include!("decimal.tests.rs");
}
