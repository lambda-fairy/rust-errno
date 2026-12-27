//! Implementation of `errno` functionality for WASI.
//!
//! Adapted from `unix.rs`.

// Copyright 2015 The Rust Project Developers. See the COPYRIGHT
// file at the top-level directory of this distribution and at
// http://rust-lang.org/COPYRIGHT.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

use libc::{self, c_int, size_t, strerror_r};

use crate::Errno;

pub fn with_description<F, T>(err: Errno, callback: F) -> T
where
    F: FnOnce(Result<&str, Errno>) -> T,
{
    let mut buf = [0u8; 1024];
    // SAFETY: buf is writable for the supplied number of bytes.
    let rc = unsafe { strerror_r(err.0, buf.as_mut_ptr() as *mut _, buf.len() as size_t) };
    if rc != 0 {
        let fm_err = Errno(rc);
        if fm_err != Errno(libc::ERANGE) {
            return callback(Err(fm_err));
        }
    }
    callback(Ok(crate::description_from_buf(&buf)))
}

pub const STRERROR_NAME: &str = "strerror_r";

pub fn errno() -> Errno {
    unsafe { Errno(*__errno_location()) }
}

pub fn set_errno(Errno(new_errno): Errno) {
    unsafe {
        *__errno_location() = new_errno;
    }
}

extern "C" {
    fn __errno_location() -> *mut c_int;
}
