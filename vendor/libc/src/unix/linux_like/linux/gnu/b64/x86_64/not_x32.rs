use crate::prelude::*;

pub const __SIZEOF_PTHREAD_MUTEX_T: usize = 40;
pub const __SIZEOF_PTHREAD_RWLOCK_T: usize = 56;
pub const __SIZEOF_PTHREAD_BARRIER_T: usize = 32;

// Syscall table

pub const SYS_read: c_long = 0;
pub const SYS_write: c_long = 1;
pub const SYS_open: c_long = 2;
pub const SYS_close: c_long = 3;



































pub const SYS_getpid: c_long = 39;
pub const SYS_sendfile: c_long = 40;



















pub const SYS_exit: c_long = 60;

















































































































// 174 was SYS_create_module


// 177 was SYS_get_kernel_syms
// 178 was SYS_query_module























pub const SYS_futex: c_long = 202;


















pub const SYS_fadvise64: c_long = 221;



































pub const SYS_openat: c_long = 257;

























pub const SYS_timerfd_create: c_long = 283;


pub const SYS_timerfd_settime: c_long = 286;
pub const SYS_timerfd_gettime: c_long = 287;







pub const SYS_preadv: c_long = 295;
pub const SYS_pwritev: c_long = 296;





pub const SYS_prlimit64: c_long = 302;













pub const SYS_renameat2: c_long = 316;

pub const SYS_getrandom: c_long = 318;
pub const SYS_memfd_create: c_long = 319;




pub const SYS_membarrier: c_long = 324;


pub const SYS_preadv2: c_long = 327;
pub const SYS_pwritev2: c_long = 328;



pub const SYS_statx: c_long = 332;











pub const SYS_pidfd_open: c_long = 434;









pub const SYS_landlock_create_ruleset: c_long = 444;
pub const SYS_landlock_add_rule: c_long = 445;
pub const SYS_landlock_restrict_self: c_long = 446;


pub const SYS_futex_waitv: c_long = 449;


pub const SYS_mseal: c_long = 462;

extern "C" {
    pub fn sysctl(
        name: *mut c_int,
        namelen: c_int,
        oldp: *mut c_void,
        oldlenp: *mut size_t,
        newp: *mut c_void,
        newlen: size_t,
    ) -> c_int;
}
