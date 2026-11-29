use crate::ops::ForceAdd as _;
use crate::success::Success;
use crate::yaml::size_t;
use crate::{
    libc, yaml_emitter_t
,
};
use core::ptr::addr_of_mut;

unsafe fn yaml_emitter_set_writer_error(
    emitter: *mut yaml_emitter_t,
    problem: *const libc::c_char,
) -> Success { unreachable!() 




}

/// Flush the accumulated characters to the output.
pub unsafe fn yaml_emitter_flush(emitter: *mut yaml_emitter_t) -> Success { unreachable!() 































































































































}
