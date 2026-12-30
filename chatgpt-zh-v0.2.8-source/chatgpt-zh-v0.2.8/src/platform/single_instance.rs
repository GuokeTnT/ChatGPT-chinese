//! One interactive helper per user session. Gateway restart is destructive to
//! client processes, so two simultaneously open helpers must never race.

use std::ffi::c_void;

const ERROR_ALREADY_EXISTS: u32 = 183;

#[cfg(windows)]
pub struct SingleInstanceGuard(*mut c_void);

#[cfg(windows)]
impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

#[cfg(windows)]
#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn CreateMutexW(attributes: *mut c_void, owner: i32, name: *const u16) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn GetLastError() -> u32;
}

/// Returns `None` when another instance already owns the per-session mutex.
#[cfg(windows)]
pub fn acquire() -> Option<SingleInstanceGuard> {
    let name: Vec<u16> = "Local\\ChatGPTHanHuaZhuShou.SingleInstance"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let handle = unsafe { CreateMutexW(std::ptr::null_mut(), 0, name.as_ptr()) };
    if handle.is_null() {
        // If the mutex cannot be created, do not block the product entirely;
        // the restart code itself has its own per-process guards.
        return Some(SingleInstanceGuard(std::ptr::null_mut()));
    }
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe {
            CloseHandle(handle);
        }
        None
    } else {
        Some(SingleInstanceGuard(handle))
    }
}

#[cfg(not(windows))]
pub struct SingleInstanceGuard;

#[cfg(not(windows))]
pub fn acquire() -> Option<SingleInstanceGuard> {
    Some(SingleInstanceGuard)
}
