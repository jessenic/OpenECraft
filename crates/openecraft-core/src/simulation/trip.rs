//! How the protective devices of a running simulation trip: a circuit breaker, a fuse
//! or a motor protection switch carries a current above its rating for the time of
//! its characteristic (`crate::protection`), then it opens.
//!
//! The simulation takes a device between the fastest and the slowest of its kind. What
//! a current has heated stays when the current changes and is gone a while after the
//! overload has ended.

use crate::protection::{Protection, NO_TRIP};

/// A magnetic trip opens within a half wave, s.
pub const MAGNETIC: f64 = 0.01;
/// The heat of an overload is gone after this time, s.
pub const COOLING: f64 = 60.0;

/// A protective device with data.
#[derive(Clone, Debug, PartialEq)]
pub struct Guard {
    pub device: usize,
    pub protection: Protection,
}

/// A protective device that has tripped.
#[derive(Clone, Debug, PartialEq)]
pub struct Trip {
    pub time: f64,
    pub device: usize,
    /// The current that tripped it, A.
    pub current: f64,
}

/// How long the device carries a current before it trips, s; none: for good.
pub fn time(p: &Protection, amps: f64) -> Option<f64> {
    if amps <= f64::from(p.rated) {
        return None;
    }
    let (fast, slow) = p.trip_time(amps as f32);
    if slow >= NO_TRIP || fast >= NO_TRIP {
        return None;
    }
    // Every device of the kind trips without delay.
    if fast <= 0.0 && slow <= 0.1 {
        return Some(MAGNETIC);
    }
    Some((f64::from(fast).max(MAGNETIC) * f64::from(slow).max(MAGNETIC)).sqrt())
}

/// The heat of a device (0: cold, 1: it trips) after `seconds` at a current that
/// trips it after `trip` seconds, or at one it carries for good.
pub fn heated(heat: f64, trip: Option<f64>, seconds: f64) -> f64 {
    match trip {
        Some(t) => (heat + seconds / t.max(1e-9)).min(1.0),
        None => (heat - seconds / COOLING).max(0.0),
    }
}

/// Seconds until a device with this heat trips.
pub fn remaining(heat: f64, trip: Option<f64>) -> Option<f64> {
    trip.map(|t| (1.0 - heat).max(0.0) * t)
}

#[cfg(test)]
mod tests;
