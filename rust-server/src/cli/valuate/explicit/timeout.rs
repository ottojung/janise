use std::time::Duration;

pub fn set(duration: Duration) -> Result<(), String> {
    let timer = libc::itimerval {
        it_interval: libc::timeval {
            tv_sec: 0,
            tv_usec: 0,
        },
        it_value: libc::timeval {
            tv_sec: duration.as_secs().min(i64::MAX as u64) as _,
            tv_usec: duration.subsec_micros() as _,
        },
    };
    // SIGALRM terminates this valuation process even if a host call blocks.
    if unsafe { libc::setitimer(libc::ITIMER_REAL, &timer, std::ptr::null_mut()) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error().to_string())
    }
}
