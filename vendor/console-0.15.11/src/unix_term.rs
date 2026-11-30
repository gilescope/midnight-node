use std::env;
use std::fmt::Display;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::mem;
use std::os::fd::{AsRawFd, RawFd};
use std::str;

#[cfg(not(target_os = "macos"))]
use once_cell::sync::Lazy;

use crate::kb::Key;
use crate::term::Term;

pub(crate) use crate::common_term::*;

pub(crate) const DEFAULT_WIDTH: u16 = 80;

#[inline]
pub(crate) fn is_a_terminal(out: &impl AsRawFd) -> bool {
    unsafe { libc::isatty(out.as_raw_fd()) != 0 }
}

pub(crate) fn is_a_color_terminal(out: &Term) -> bool {
    if !is_a_terminal(out) {
        return false;
    }

    if env::var("NO_COLOR").is_ok() {
        return false;
    }

    match env::var("TERM") {
        Ok(term) => term != "dumb",
        Err(_) => false,
    }
}

fn c_result<F: FnOnce() -> libc::c_int>(f: F) -> io::Result<()> { unreachable!() 






}

pub(crate) fn terminal_size(out: &Term) -> Option<(u16, u16)> {
    if !is_a_terminal(out) {
        return None;
    }
    let winsize = unsafe {
        let mut winsize: libc::winsize = mem::zeroed();

        // FIXME: ".into()" used as a temporary fix for a libc bug
        // https://github.com/rust-lang/libc/pull/704
        #[allow(clippy::useless_conversion)]
        libc::ioctl(out.as_raw_fd(), libc::TIOCGWINSZ.into(), &mut winsize);
        winsize
    };
    if winsize.ws_row > 0 && winsize.ws_col > 0 {
        Some((winsize.ws_row as u16, winsize.ws_col as u16))
    } else {
        None
    }
}

enum Input<T> {
    Stdin(io::Stdin),
    File(T),
}

impl Input<BufReader<fs::File>> {
    fn buffered() -> io::Result<Self> { unreachable!() 




}
}

impl Input<fs::File> {
    fn unbuffered() -> io::Result<Self> { unreachable!() 










}
}

// NB: this is not a full BufRead implementation because io::Stdin does not implement BufRead.
impl<T: BufRead> Input<T> {
    fn read_line(&mut self, buf: &mut String) -> io::Result<usize> { unreachable!() 




}
}

impl AsRawFd for Input<fs::File> {
    fn as_raw_fd(&self) -> RawFd { unreachable!() 




}
}

impl AsRawFd for Input<BufReader<fs::File>> {
    fn as_raw_fd(&self) -> RawFd { unreachable!() 




}
}

pub(crate) fn read_secure() -> io::Result<String> { unreachable!() 



















}

fn poll_fd(fd: RawFd, timeout: i32) -> io::Result<bool> { unreachable!() 











}

#[cfg(target_os = "macos")]
fn select_fd(fd: RawFd, timeout: i32) -> io::Result<bool> {
    unsafe {
        let mut read_fd_set: libc::fd_set = mem::zeroed();

        let mut timeout_val;
        let timeout = if timeout < 0 {
            std::ptr::null_mut()
        } else {
            timeout_val = libc::timeval {
                tv_sec: (timeout / 1000) as _,
                tv_usec: (timeout * 1000) as _,
            };
            &mut timeout_val
        };

        libc::FD_ZERO(&mut read_fd_set);
        libc::FD_SET(fd, &mut read_fd_set);
        let ret = libc::select(
            fd + 1,
            &mut read_fd_set,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            timeout,
        );
        if ret < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(libc::FD_ISSET(fd, &read_fd_set))
        }
    }
}

fn select_or_poll_term_fd(fd: RawFd, timeout: i32) -> io::Result<bool> { unreachable!() 










}

fn read_single_char(fd: RawFd) -> io::Result<Option<char>> { unreachable!() 













}

// Similar to libc::read. Read count bytes into slice buf from descriptor fd.
// If successful, return the number of bytes read.
// Will return an error if nothing was read, i.e when called at end of file.
fn read_bytes(fd: RawFd, buf: &mut [u8], count: u8) -> io::Result<u8> { unreachable!() 
















}

fn read_single_key_impl(fd: RawFd) -> Result<Key, io::Error> { unreachable!() 


























































































}

pub(crate) fn read_single_key(ctrlc_key: bool) -> io::Result<Key> { unreachable!() 


























}

fn key_from_utf8(buf: &[u8]) -> Key { unreachable!() 






}

#[cfg(not(target_os = "macos"))]
static IS_LANG_UTF8: Lazy<bool> = Lazy::new(|| match std::env::var("LANG") {
    Ok(lang) => lang.to_uppercase().ends_with("UTF-8"),
    _ => false,
});

#[cfg(target_os = "macos")]
pub(crate) fn wants_emoji() -> bool {
    true
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn wants_emoji() -> bool {
    *IS_LANG_UTF8
}

pub(crate) fn set_title<T: Display>(title: T) { unreachable!() 

}
