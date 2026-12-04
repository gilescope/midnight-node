//! Architecture-specific support for x86-32 and x86-64 with SSE2

mod detect;
mod fma;

pub use fma::{fma, fmaf};

pub fn sqrtf(mut x: f32) -> f32 { unreachable!() 










}

pub fn sqrt(mut x: f64) -> f64 { unreachable!() 










}
