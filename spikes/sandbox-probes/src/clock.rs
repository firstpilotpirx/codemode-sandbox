//! Clocks of the Mac, and noticing that it slept.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Result, ensure};

/// A shorter pause of the clock that stops in sleep is only a late tick.
const SHORTEST_SLEEP: Duration = Duration::from_secs(3);

/// Two clocks nobody can set by hand: one goes on while the Mac sleeps, the
/// other stops. So a change of the date is never taken for a sleep.
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub always: Duration,
    pub awake: Duration,
}

impl Reading {
    pub fn now() -> Result<Self> {
        Ok(Self {
            always: read(libc::CLOCK_MONOTONIC_RAW)?,
            awake: read(libc::CLOCK_UPTIME_RAW)?,
        })
    }

    /// How long the Mac slept between `earlier` and this reading.
    pub fn slept_since(self, earlier: Self) -> Option<Duration> {
        let always = self.always.saturating_sub(earlier.always);
        let awake = self.awake.saturating_sub(earlier.awake);
        let slept = always.saturating_sub(awake);
        (slept >= SHORTEST_SLEEP).then_some(slept)
    }
}

/// Seconds since 1970 by the Mac's wall clock.
pub fn wall_seconds() -> Result<f64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs_f64())
}

fn read(clock: libc::clockid_t) -> Result<Duration> {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `time` is a valid timespec that outlives the call.
    let code = unsafe { libc::clock_gettime(clock, &raw mut time) };
    ensure!(code == 0, "clock_gettime({clock}) failed");
    Ok(Duration::new(
        time.tv_sec.try_into()?,
        time.tv_nsec.try_into()?,
    ))
}
