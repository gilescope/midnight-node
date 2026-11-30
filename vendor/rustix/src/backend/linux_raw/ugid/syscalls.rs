//! linux_raw syscalls for UIDs and GIDs
//!
//! # Safety
//!
//! See the `rustix::backend` module documentation for details.
#![allow(unsafe_code, clippy::undocumented_unsafe_blocks)]

use crate::backend::c;
use crate::backend::conv::ret_usize_infallible;
use crate::ugid::{Gid, Uid};

#[inline]
#[must_use]
pub(crate) fn getuid() -> Uid { unreachable!() 










}

#[inline]
#[must_use]
pub(crate) fn geteuid() -> Uid { unreachable!() 










}

#[inline]
#[must_use]
pub(crate) fn getgid() -> Gid { unreachable!() 










}

#[inline]
#[must_use]
pub(crate) fn getegid() -> Gid { unreachable!() 










}
