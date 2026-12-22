use std::{mem, ptr};

pub fn catch(sig: i32, f: libc::sighandler_t) {
    let mut sa: libc::sigaction = unsafe { mem::zeroed() };

    sa.sa_sigaction = f;
    sa.sa_flags = 0;

    unsafe {
        libc::sigemptyset(&mut sa.sa_mask);
        libc::sigaction(sig, &sa, ptr::null_mut());
    }
}

pub fn uncatch(sig: i32) {
    catch(sig, libc::SIG_DFL); // DFL = Default
}

pub fn block(sig: i32) {
    let mut ss: libc::sigset_t = unsafe { mem::zeroed() };
    unsafe {
        libc::sigemptyset(&mut ss);
        libc::sigaddset(&mut ss, sig);
        libc::sigprocmask(libc::SIG_BLOCK, &ss, ptr::null_mut());
    }
}

pub fn unblock(sig: i32) {
    let mut ss: libc::sigset_t = unsafe { mem::zeroed() };
    unsafe {
        libc::sigemptyset(&mut ss);
        libc::sigaddset(&mut ss, sig);
        libc::sigprocmask(libc::SIG_UNBLOCK, &ss, ptr::null_mut());
    }
}
