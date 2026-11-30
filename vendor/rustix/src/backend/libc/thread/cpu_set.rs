//! Rust implementation of the `CPU_*` macro API.

#![allow(non_snake_case)]

use super::types::{RawCpuSet, CPU_SETSIZE};
use crate::backend::c;

#[inline]
pub(crate) fn CPU_SET(cpu: usize, cpuset: &mut RawCpuSet) { unreachable!() 







}

#[inline]
pub(crate) fn CPU_ZERO(cpuset: &mut RawCpuSet) { unreachable!() 

}

#[inline]
pub(crate) fn CPU_CLR(cpu: usize, cpuset: &mut RawCpuSet) { unreachable!() 







}

#[inline]
pub(crate) fn CPU_ISSET(cpu: usize, cpuset: &RawCpuSet) -> bool { unreachable!() 







}

#[cfg(linux_kernel)]
#[inline]
pub(crate) fn CPU_COUNT(cpuset: &RawCpuSet) -> u32 { unreachable!() 

}

#[inline]
pub(crate) fn CPU_EQUAL(this: &RawCpuSet, that: &RawCpuSet) -> bool { unreachable!() 














}
