use alloc::vec::Vec;
use core::ops::{Mul, Neg};
use ff::{Field, PrimeField};
use rand::SeedableRng;
use rand_xorshift::XorShiftRng;

use crate::{
    prime::{PrimeCurve, PrimeCurveAffine},
    wnaf::WnafGroup,
    GroupEncoding, UncompressedEncoding,
};









