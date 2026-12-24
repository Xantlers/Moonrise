//! Plain C functions. Swift calls them directly, and WebAssembly exports the same ones.

use crate::{MoonEvents, MoonState, SolarSystem};

/// # Safety
/// `out` must point to writable memory for one `MoonState`.
#[no_mangle]
pub unsafe extern "C" fn moon_state(unix: f64, lat: f64, lon: f64, out: *mut MoonState) {
    out.write(crate::state(unix, lat, lon));
}

/// # Safety
/// `out` must point to writable memory for one `MoonEvents`.
#[no_mangle]
pub unsafe extern "C" fn moon_events(
    start: f64,
    end: f64,
    lat: f64,
    lon: f64,
    out: *mut MoonEvents,
) {
    out.write(crate::events(start, end, lat, lon));
}

#[no_mangle]
pub extern "C" fn moon_next_phase(unix: f64, quarter: i32) -> f64 {
    crate::next_phase(unix, quarter)
}

/// # Safety
/// `out` must point to writable memory for one `SolarSystem`.
#[no_mangle]
pub unsafe extern "C" fn solar_system_now(unix: f64, out: *mut SolarSystem) {
    out.write(crate::solar_system(unix));
}

/// # Safety
/// `out` must point to writable memory for one `MoonEvents`.
#[no_mangle]
pub unsafe extern "C" fn sun_events(
    start: f64,
    end: f64,
    lat: f64,
    lon: f64,
    out: *mut MoonEvents,
) {
    out.write(crate::sun_events(start, end, lat, lon));
}

#[no_mangle]
pub extern "C" fn sun_altitude(unix: f64, lat: f64, lon: f64) -> f64 {
    crate::sun_altitude(unix, lat, lon)
}
