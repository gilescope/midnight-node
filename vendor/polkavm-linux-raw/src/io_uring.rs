use crate as linux_raw;
use core::sync::atomic::{AtomicU32, Ordering};
use core::time::Duration;

pub struct IoUring {
    submit_head_pointer: *const AtomicU32,
    submit_tail_pointer: *const AtomicU32,
    submit_head: u32,
    submit_tail: u32,
    submit_ring_mask: u32,
    submit_capacity: u32,

    cqes: *const linux_raw::io_uring_cqe,
    completion_head_pointer: *const AtomicU32,
    completion_tail_pointer: *const AtomicU32,
    completion_head: u32,
    completion_tail: u32,
    completion_ring_mask: u32,

    fd: linux_raw::Fd,
    _ring_map: linux_raw::Mmap,
    sqes_map: linux_raw::Mmap,
}

unsafe impl Send for IoUring {}
unsafe impl Sync for IoUring {}

impl IoUring {
    pub fn new(queue_size: u32) -> Result<Self, linux_raw::Error> { unreachable!() 






























































}

    fn append_sqe(&mut self, sqe: linux_raw::io_uring_sqe) { unreachable!() 










}

    #[allow(clippy::field_reassign_with_default)]
    pub fn queue_read(&mut self, user_data: u64, fd: linux_raw::FdRef, buffer: *mut u8, length: u32) -> Result<(), linux_raw::Error> { unreachable!() 














}

    #[allow(clippy::field_reassign_with_default)]
    pub fn queue_timeout(&mut self, user_data: u64, event_count: u32, duration: Duration) -> Result<(), linux_raw::Error> { unreachable!() 


















}

    // Requires Linux 6.7+.
    #[allow(clippy::field_reassign_with_default)]
    pub fn queue_futex_wait(&mut self, user_data: u64, futex: *const AtomicU32, expected_value: u32) -> Result<(), linux_raw::Error> { unreachable!() 














}

    // Requires Linux 6.7+.
    #[allow(clippy::field_reassign_with_default)]
    pub fn queue_futex_wake_one(&mut self, user_data: u64, futex: *const AtomicU32) -> Result<(), linux_raw::Error> { unreachable!() 














}

    // Requires Linux 6.5+.
    #[allow(clippy::field_reassign_with_default)]
    pub fn queue_waitid(
        &mut self,
        user_data: u64,
        id_type: u32,
        id: u32,
        info: *mut crate::siginfo_t,
        options: u32,
    ) -> Result<(), linux_raw::Error> { unreachable!() 














}

    pub fn queue_length(&self) -> usize { unreachable!() 

}

    pub fn queue_capacity(&self) -> usize { unreachable!() 

}

    pub unsafe fn submit_and_wait(&mut self, min_complete: u32) -> Result<(), linux_raw::Error> { unreachable!() 




















}

    pub fn finished_count(&self) -> usize { unreachable!() 

}

    pub fn pop_finished(&mut self) -> Option<linux_raw::io_uring_cqe> { unreachable!() 








}

    pub fn cancel_all_sync(&mut self) -> Result<(), linux_raw::Error> { unreachable!() 
















}
}

impl linux_raw::io_uring_cqe {
    pub fn to_result(&self) -> Result<i32, linux_raw::Error> { unreachable!() 


}
}

#[allow(clippy::unwrap_used)]
#[test]
fn test_io_uring_read() {
    let mut io_uring = IoUring::new(2).unwrap();
    let fd = crate::sys_open(crate::cstr!("/dev/zero"), crate::O_CLOEXEC).unwrap();

    let mut buffer = [0xff; 5];
    assert_eq!(io_uring.queue_length(), 0);
    io_uring.queue_read(0x1234, fd.borrow(), buffer.as_mut_ptr(), 1).unwrap();
    assert_eq!(io_uring.queue_length(), 1);
    io_uring.queue_read(0x1235, fd.borrow(), buffer[2..].as_mut_ptr(), 2).unwrap();
    assert_eq!(io_uring.queue_length(), 2);
    assert_eq!(io_uring.finished_count(), 0);
    unsafe {
        io_uring.submit_and_wait(2).unwrap();
    }
    assert_eq!(io_uring.queue_length(), 0);
    assert_eq!(io_uring.finished_count(), 2);
    assert_eq!(buffer, [0, 0xff, 0, 0, 0xff]);

    let mut completion_1 = io_uring.pop_finished().unwrap();
    let mut completion_2 = io_uring.pop_finished().unwrap();
    let completion_3 = io_uring.pop_finished();
    assert!(completion_3.is_none());

    if completion_1.user_data == 0x1235 {
        core::mem::swap(&mut completion_1, &mut completion_2);
    }

    assert_eq!(completion_1.user_data, 0x1234);
    assert_eq!(completion_1.res, 1);
    assert_eq!(completion_2.user_data, 0x1235);
    assert_eq!(completion_2.res, 2);
}

#[cfg(test)]
fn get_kernel_version() -> Result<(u32, u32), linux_raw::Error> {
    let uname = crate::sys_uname()?;
    let Ok(release) = unsafe { core::ffi::CStr::from_ptr(uname.release.as_ptr().cast()) }.to_str() else {
        return Err(linux_raw::Error::from_str(
            "failed to parse the kernel's release string: not valid UTF-8",
        ));
    };

    let mut iter = release.split('.');
    let Some(major) = iter.next().and_then(|major| major.parse::<u32>().ok()) else {
        return Err(linux_raw::Error::from_str("failed to extract the kernel's major version"));
    };

    let Some(minor) = iter.next().and_then(|minor| minor.parse::<u32>().ok()) else {
        return Err(linux_raw::Error::from_str("failed to extract the kernel's minor version"));
    };

    Ok((major, minor))
}

#[allow(clippy::unwrap_used)]
#[test]
fn test_io_uring_futex_wait() {
    extern crate std;
    use std::sync::Arc;

    // TODO: Check for the feature like liburing does ('io_uring_opcode_supported(ring->probe, IORING_OP_FUTEX_WAIT)')
    let (major, minor) = get_kernel_version().unwrap();
    if !(major > 6 || (major == 6 && minor > 7)) {
        return;
    }

    let futex = Arc::new(AtomicU32::new(0));
    let mut io_uring = IoUring::new(2).unwrap();
    io_uring.queue_futex_wait(0x1234, &*futex, 0).unwrap();

    let futex_clone = Arc::clone(&futex);
    std::thread::spawn(move || {
        std::thread::sleep(core::time::Duration::from_millis(25));
        futex_clone.store(1, Ordering::Relaxed);
        crate::sys_futex_wake_one(&futex_clone).unwrap();
    });

    unsafe {
        io_uring.submit_and_wait(1).unwrap();
    }
    let completion = io_uring.pop_finished().unwrap();
    completion.to_result().unwrap();
    assert_eq!(futex.load(Ordering::Relaxed), 1);
}

#[allow(clippy::unwrap_used)]
#[test]
fn test_io_uring_futex_wake() {
    extern crate std;
    use std::sync::Arc;

    // TODO: Check for the feature like liburing does ('io_uring_opcode_supported(ring->probe, IORING_OP_FUTEX_WAIT)')
    let (major, minor) = get_kernel_version().unwrap();
    if !(major > 6 || (major == 6 && minor > 7)) {
        return;
    }

    let futex = Arc::new(AtomicU32::new(0));
    let futex_clone = Arc::clone(&futex);
    std::thread::spawn(move || {
        std::thread::sleep(core::time::Duration::from_millis(25));
        futex_clone.store(1, Ordering::Relaxed);
        let mut io_uring = IoUring::new(2).unwrap();
        io_uring.queue_futex_wake_one(0x1234, &*futex_clone).unwrap();
        unsafe {
            io_uring.submit_and_wait(1).unwrap();
        }
        let completion = io_uring.pop_finished().unwrap();
        completion.to_result().unwrap();
    });

    linux_raw::sys_futex_wait(&futex, 0, Some(core::time::Duration::from_secs(1))).unwrap();
    assert_eq!(futex.load(Ordering::Relaxed), 1);
}
