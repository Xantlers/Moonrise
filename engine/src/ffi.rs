//! Plain C functions. Swift calls them directly, and WebAssembly exports the same ones.

use crate::{MoonEvents, MoonState, OrbitPoint, PlanetState, ORBIT_POINTS};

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
/// `planet` must be 0 to 8, and `out` must point to writable memory for `ORBIT_POINTS`
/// points.
#[no_mangle]
pub unsafe extern "C" fn planet_orbit(unix: f64, planet: i32, out: *mut OrbitPoint) {
    out.cast::<[OrbitPoint; ORBIT_POINTS]>().write(crate::orbit(unix, planet as usize));
}

#[no_mangle]
pub extern "C" fn moon_direction(unix: f64) -> f64 {
    crate::moon_direction(unix)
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

/// # Safety
/// `planet` must be 0 to 8, and `out` must point to writable memory for one `PlanetState`.
#[no_mangle]
pub unsafe extern "C" fn planet_state(
    unix: f64,
    planet: i32,
    lat: f64,
    lon: f64,
    out: *mut PlanetState,
) {
    out.write(crate::planet_state(unix, planet as usize, lat, lon));
}

/// # Safety
/// `planet` must be 0 to 8, and `out` must point to writable memory for one `MoonEvents`.
#[no_mangle]
pub unsafe extern "C" fn planet_events(
    start: f64,
    end: f64,
    planet: i32,
    lat: f64,
    lon: f64,
    out: *mut MoonEvents,
) {
    out.write(crate::planet_events(start, end, planet as usize, lat, lon));
}
