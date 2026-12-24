//! Moon calculations shared by the iPhone app, its widget and the browser version.
//!
//! Times are Unix seconds (UTC). Angles are degrees. East longitudes are positive.
//! Method: Jean Meeus, "Astronomical Algorithms", 2nd edition.

mod ffi;
mod planets;
mod tables;

pub use ffi::*;
pub use planets::{
    moon_direction, orbit, planet_events, planet_state, OrbitPoint, PlanetState, ORBIT_POINTS,
};

const DAY: f64 = 86_400.0;
/// Average time from one new moon to the next, in days.
const SYNODIC_MONTH: f64 = 29.530_588_861;
const EARTH_RADIUS_KM: f64 = 6378.14;
const AU_KM: f64 = 149_597_870.7;
/// Bending of light by the air at the horizon.
const HORIZON_REFRACTION: f64 = 34.0 / 60.0;
/// Height of the Sun's centre when its top edge touches the horizon.
const SUN_AT_HORIZON: f64 = -50.0 / 60.0;
/// The Moon's radius divided by the Earth's.
const MOON_EARTH_RATIO: f64 = 0.272_5;

#[derive(Clone, Copy)]
struct Equatorial {
    ra: f64,
    dec: f64,
}

struct Sky {
    moon: Equatorial,
    sun: Equatorial,
    moon_distance_km: f64,
    sun_distance_km: f64,
    /// Moon's ecliptic longitude minus the Sun's, 0 to 360. 0 is new, 180 is full.
    elongation: f64,
    obliquity: f64,
}

/// What the Moon looks like at one moment from one place.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct MoonState {
    /// 0 to 360: 0 new, 90 first quarter, 180 full, 270 last quarter.
    pub elongation: f64,
    /// Lit part of the disc, 0 to 1.
    pub illumination: f64,
    /// Days since the last new moon.
    pub age_days: f64,
    /// Distance between the centres of the Earth and the Moon.
    pub distance_km: f64,
    /// Height above the horizon, without the bending of light by the air.
    pub altitude: f64,
    /// Compass direction, clockwise from north.
    pub azimuth: f64,
    /// 1 when any part of the Moon is above a flat horizon, otherwise 0.
    pub is_up: f64,
    /// Direction of the middle of the lit edge, anticlockwise from straight up.
    pub bright_limb_angle: f64,
    /// Direction of the Moon's north pole, anticlockwise from straight up.
    pub north_angle: f64,
    /// 0 new, 1 waxing crescent, 2 first quarter, 3 waxing gibbous, 4 full,
    /// 5 waning gibbous, 6 last quarter, 7 waning crescent.
    /// A main phase (0, 2, 4, 6) lasts from 12 hours before to 12 hours after its exact time.
    pub phase_index: f64,
}

/// First rise, set and highest point in a stretch of time, for the Moon, Sun or a planet.
/// NaN when there is none.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MoonEvents {
    pub rise: f64,
    pub set: f64,
    pub transit: f64,
}

fn norm(deg: f64) -> f64 {
    deg.rem_euclid(360.0)
}

/// Same angle, moved into -180 to 180.
fn signed(deg: f64) -> f64 {
    (deg + 180.0).rem_euclid(360.0) - 180.0
}

fn sin(d: f64) -> f64 {
    d.to_radians().sin()
}

fn cos(d: f64) -> f64 {
    d.to_radians().cos()
}

/// Terrestrial minus universal time, in seconds. The slope is a slow estimate:
/// a few seconds' error moves the Moon by a few arcseconds.
fn delta_t(unix: f64) -> f64 {
    let year = 1970.0 + unix / (365.2425 * DAY);
    69.2 + 0.1 * (year - 2026.0)
}

/// Centuries since noon on 1 January 2000, in the even time that orbits keep.
fn centuries(unix: f64) -> f64 {
    ((unix + delta_t(unix)) / DAY + 2_440_587.5 - 2_451_545.0) / 36_525.0
}

fn sky(unix: f64) -> Sky {
    let t = centuries(unix);
    let (t2, t3, t4) = (t * t, t * t * t, t * t * t * t);

    let lp = norm(218.316_447_7 + 481_267.881_234_21 * t - 0.001_578_6 * t2 + t3 / 538_841.0
        - t4 / 65_194_000.0);
    let d = norm(297.850_192_1 + 445_267.111_403_4 * t - 0.001_881_9 * t2 + t3 / 545_868.0
        - t4 / 113_065_000.0);
    let m = norm(357.529_109_2 + 35_999.050_290_9 * t - 0.000_153_6 * t2 + t3 / 24_490_000.0);
    let mp = norm(134.963_396_4 + 477_198.867_505_5 * t + 0.008_741_4 * t2 + t3 / 69_699.0
        - t4 / 14_712_000.0);
    let f = norm(93.272_095_0 + 483_202.017_523_3 * t - 0.003_653_9 * t2 - t3 / 3_526_000.0
        + t4 / 863_310_000.0);
    let e = 1.0 - 0.002_516 * t - 0.000_007_4 * t2;
    let eccentricity = |m_factor: i8| match m_factor.abs() {
        1 => e,
        2 => e * e,
        _ => 1.0,
    };
    let argument = |a: i8, b: i8, c: i8, g: i8| {
        f64::from(a) * d + f64::from(b) * m + f64::from(c) * mp + f64::from(g) * f
    };

    let (mut sum_l, mut sum_r, mut sum_b) = (0.0, 0.0, 0.0);
    for &(a, b, c, g, l, r) in &tables::LONGITUDE_DISTANCE {
        let arg = argument(a, b, c, g);
        sum_l += l * eccentricity(b) * sin(arg);
        sum_r += r * eccentricity(b) * cos(arg);
    }
    for &(a, b, c, g, v) in &tables::LATITUDE {
        sum_b += v * eccentricity(b) * sin(argument(a, b, c, g));
    }
    let a1 = 119.75 + 131.849 * t;
    let a2 = 53.09 + 479_264.290 * t;
    let a3 = 313.45 + 481_266.484 * t;
    sum_l += 3958.0 * sin(a1) + 1962.0 * sin(lp - f) + 318.0 * sin(a2);
    sum_b += -2235.0 * sin(lp) + 382.0 * sin(a3) + 175.0 * sin(a1 - f) + 175.0 * sin(a1 + f)
        + 127.0 * sin(lp - mp)
        - 115.0 * sin(lp + mp);

    // Sun (Meeus chapter 25).
    let sun_l0 = 280.466_46 + 36_000.769_83 * t + 0.000_303_2 * t2;
    let ecc = 0.016_708_634 - 0.000_042_037 * t;
    let centre = (1.914_602 - 0.004_817 * t) * sin(m)
        + (0.019_993 - 0.000_101 * t) * sin(2.0 * m)
        + 0.000_289 * sin(3.0 * m);
    let sun_r = 1.000_001_018 * (1.0 - ecc * ecc) / (1.0 + ecc * cos(m + centre));

    // Nutation, short form (Meeus chapter 22).
    let node = 125.044_52 - 1934.136_261 * t;
    let nutation = (-17.20 * sin(node) - 1.32 * sin(2.0 * sun_l0) - 0.23 * sin(2.0 * lp)
        + 0.21 * sin(2.0 * node))
        / 3600.0;
    let obliquity = 23.439_291_1 - 0.013_004_2 * t
        + (9.20 * cos(node) + 0.57 * cos(2.0 * sun_l0) + 0.10 * cos(2.0 * lp)) / 3600.0;

    let moon_lon = lp + sum_l * 1e-6 + nutation;
    let moon_lat = sum_b * 1e-6;
    let sun_lon = sun_l0 + centre - 0.005_69 + nutation;

    Sky {
        moon: to_equatorial(moon_lon, moon_lat, obliquity),
        sun: to_equatorial(sun_lon, 0.0, obliquity),
        moon_distance_km: 385_000.56 + sum_r / 1000.0,
        sun_distance_km: sun_r * AU_KM,
        elongation: norm(moon_lon - sun_lon),
        obliquity,
    }
}

fn to_equatorial(lon: f64, lat: f64, obliquity: f64) -> Equatorial {
    let (sl, cl) = (sin(lon), cos(lon));
    let (sb, cb) = (sin(lat), cos(lat));
    let (se, ce) = (sin(obliquity), cos(obliquity));
    Equatorial {
        ra: norm((sl * cb * ce - sb * se).atan2(cl * cb).to_degrees()),
        dec: (sb * ce + cb * se * sl).asin().to_degrees(),
    }
}

/// Greenwich sidereal time in degrees.
fn sidereal(unix: f64) -> f64 {
    let days = unix / DAY + 2_440_587.5 - 2_451_545.0;
    let t = days / 36_525.0;
    norm(280.460_618_37 + 360.985_647_366_29 * days + 0.000_387_933 * t * t)
}

/// Direction of `target` seen from `from`, anticlockwise from celestial north.
fn position_angle(from: Equatorial, target: Equatorial) -> f64 {
    let dra = target.ra - from.ra;
    (cos(target.dec) * sin(dra))
        .atan2(sin(target.dec) * cos(from.dec) - cos(target.dec) * sin(from.dec) * cos(dra))
        .to_degrees()
}

/// Altitude seen from the Earth's centre, and the hour angle.
fn altitude_of(eq: Equatorial, unix: f64, lat: f64, lon: f64) -> (f64, f64) {
    let hour_angle = sidereal(unix) + lon - eq.ra;
    let alt = (sin(lat) * sin(eq.dec) + cos(lat) * cos(eq.dec) * cos(hour_angle)).asin();
    (alt.to_degrees(), signed(hour_angle))
}

/// Compass direction, clockwise from north.
fn azimuth_of(eq: Equatorial, hour_angle: f64, lat: f64) -> f64 {
    norm(
        sin(hour_angle)
            .atan2(cos(hour_angle) * sin(lat) - eq.dec.to_radians().tan() * cos(lat))
            .to_degrees()
            + 180.0,
    )
}

/// Above zero when any part of the Moon shows over a flat horizon; and the hour angle.
fn height_over_horizon(unix: f64, lat: f64, lon: f64) -> (f64, f64) {
    let s = sky(unix);
    let (alt, hour_angle) = altitude_of(s.moon, unix, lat, lon);
    let parallax = (EARTH_RADIUS_KM / s.moon_distance_km).asin().to_degrees();
    let threshold = parallax * (1.0 - MOON_EARTH_RATIO) - HORIZON_REFRACTION;
    (alt - threshold, hour_angle)
}

/// The same for the Sun.
fn sun_over_horizon(unix: f64, lat: f64, lon: f64) -> (f64, f64) {
    let (alt, hour_angle) = altitude_of(sky(unix).sun, unix, lat, lon);
    (alt - SUN_AT_HORIZON, hour_angle)
}

/// Height of the Sun's centre above the horizon, without the bending of light by the air.
pub fn sun_altitude(unix: f64, lat: f64, lon: f64) -> f64 {
    altitude_of(sky(unix).sun, unix, lat, lon).0
}

/// Narrows down when `f` crosses zero between `a` and `b`, to well under a second.
fn bisect(mut a: f64, mut b: f64, f: impl Fn(f64) -> f64) -> f64 {
    let rising = f(a) < f(b);
    for _ in 0..40 {
        let mid = 0.5 * (a + b);
        if (f(mid) < 0.0) == rising {
            a = mid;
        } else {
            b = mid;
        }
        if b - a < 0.05 {
            break;
        }
    }
    0.5 * (a + b)
}

/// The time nearest to `guess` when the elongation is `target`.
fn refine_phase(guess: f64, target: f64) -> f64 {
    let mut t = guess;
    for _ in 0..30 {
        let step = signed(target - sky(t).elongation) / 360.0 * SYNODIC_MONTH * DAY;
        t += step;
        if step.abs() < 0.5 {
            break;
        }
    }
    t
}

/// First time after `unix` of a main phase: 0 new, 1 first quarter, 2 full, 3 last quarter.
pub fn next_phase(unix: f64, quarter: i32) -> f64 {
    let target = f64::from(quarter.rem_euclid(4)) * 90.0;
    let ahead = norm(target - sky(unix).elongation) / 360.0 * SYNODIC_MONTH * DAY;
    let found = refine_phase(unix + ahead, target);
    if found > unix {
        found
    } else {
        refine_phase(found + SYNODIC_MONTH * DAY, target)
    }
}

/// Last time at or before `unix` of a main phase.
pub fn previous_phase(unix: f64, quarter: i32) -> f64 {
    let target = f64::from(quarter.rem_euclid(4)) * 90.0;
    let behind = norm(sky(unix).elongation - target) / 360.0 * SYNODIC_MONTH * DAY;
    let found = refine_phase(unix - behind, target);
    if found <= unix {
        found
    } else {
        refine_phase(found - SYNODIC_MONTH * DAY, target)
    }
}

fn phase_index(unix: f64, elongation: f64) -> f64 {
    let quarter = (elongation / 90.0).round();
    let exact = refine_phase(
        unix + signed(quarter * 90.0 - elongation) / 360.0 * SYNODIC_MONTH * DAY,
        norm(quarter * 90.0),
    );
    if (exact - unix).abs() <= DAY / 2.0 {
        (quarter * 2.0) % 8.0
    } else {
        (elongation / 90.0).floor() * 2.0 + 1.0
    }
}

pub fn state(unix: f64, lat: f64, lon: f64) -> MoonState {
    let s = sky(unix);
    let (alt, hour_angle) = altitude_of(s.moon, unix, lat, lon);
    let ratio = EARTH_RADIUS_KM / s.moon_distance_km;
    let topocentric = (sin(alt) - ratio).atan2(cos(alt)).to_degrees();

    // Lit fraction (Meeus chapter 48).
    let cos_psi = sin(s.sun.dec) * sin(s.moon.dec)
        + cos(s.sun.dec) * cos(s.moon.dec) * cos(s.sun.ra - s.moon.ra);
    let sin_psi = (1.0 - cos_psi * cos_psi).max(0.0).sqrt();
    let phase_angle =
        (s.sun_distance_km * sin_psi).atan2(s.moon_distance_km - s.sun_distance_km * cos_psi);

    // The Moon's axis stays within 1.6 degrees of the ecliptic pole, close enough to draw.
    let ecliptic_pole = Equatorial { ra: 270.0, dec: 90.0 - s.obliquity };
    let parallactic = sin(hour_angle)
        .atan2(lat.to_radians().tan() * cos(s.moon.dec) - sin(s.moon.dec) * cos(hour_angle))
        .to_degrees();

    MoonState {
        elongation: s.elongation,
        illumination: (1.0 + phase_angle.cos()) / 2.0,
        age_days: (unix - previous_phase(unix, 0)) / DAY,
        distance_km: s.moon_distance_km,
        altitude: topocentric,
        azimuth: azimuth_of(s.moon, hour_angle, lat),
        is_up: if height_over_horizon(unix, lat, lon).0 > 0.0 { 1.0 } else { 0.0 },
        bright_limb_angle: signed(position_angle(s.moon, s.sun) - parallactic),
        north_angle: signed(position_angle(s.moon, ecliptic_pole) - parallactic),
        phase_index: phase_index(unix, s.elongation),
    }
}

/// First rise, set and highest point from `start` up to `end`. Pass local midnight to
/// local midnight for a calendar day. Some days have no rise or no set.
pub fn events(start: f64, end: f64, lat: f64, lon: f64) -> MoonEvents {
    find_events(start, end, |t| height_over_horizon(t, lat, lon))
}

/// First sunrise, sunset and midday from `start` up to `end`.
pub fn sun_events(start: f64, end: f64, lat: f64, lon: f64) -> MoonEvents {
    find_events(start, end, |t| sun_over_horizon(t, lat, lon))
}

/// `height` gives the height over the horizon and the hour angle at a time.
fn find_events(start: f64, end: f64, height: impl Fn(f64) -> (f64, f64)) -> MoonEvents {
    const STEP: f64 = 600.0;
    let mut out = MoonEvents { rise: f64::NAN, set: f64::NAN, transit: f64::NAN };
    let mut t0 = start;
    let (mut h0, mut a0) = height(t0);
    while t0 < end {
        let t1 = (t0 + STEP).min(end);
        let (h1, a1) = height(t1);
        if (h0 <= 0.0) != (h1 <= 0.0) {
            let crossing = bisect(t0, t1, |t| height(t).0);
            let slot = if h1 > h0 { &mut out.rise } else { &mut out.set };
            if slot.is_nan() {
                *slot = crossing;
            }
        }
        if a0 < 0.0 && a1 >= 0.0 && a1 - a0 < 90.0 && out.transit.is_nan() {
            out.transit = bisect(t0, t1, |t| height(t).1);
        }
        (t0, h0, a0) = (t1, h1, a1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Meeus example 47.a: 1992 April 12, 0h TD.
    #[test]
    fn meeus_example_position() {
        let td = 703_036_800.0;
        let s = sky(td - delta_t(td));
        assert!((s.moon.ra - 134.688_470).abs() < 0.001, "{}", s.moon.ra);
        assert!((s.moon.dec - 13.768_368).abs() < 0.001, "{}", s.moon.dec);
        assert!((s.moon_distance_km - 368_409.7).abs() < 1.0);
    }

    #[test]
    fn phases_come_in_order() {
        let mut t = 1_798_000_000.0;
        for i in 0..200 {
            let q = i % 4;
            let from = if i == 0 { next_phase(t, 0) - 1.0 } else { t };
            let next = next_phase(from, q);
            assert!(next > from);
            if i > 0 {
                assert!((5.5..9.0).contains(&((next - from) / DAY)));
            }
            assert!((previous_phase(next + 60.0, q) - next).abs() < 2.0);
            t = next;
        }
    }

    #[test]
    fn main_phase_is_named_for_one_day() {
        let full = next_phase(1_798_000_000.0, 2);
        assert_eq!(state(full, 0.0, 0.0).phase_index, 4.0);
        assert_eq!(state(full - 13.0 * 3600.0, 0.0, 0.0).phase_index, 3.0);
        assert_eq!(state(full + 13.0 * 3600.0, 0.0, 0.0).phase_index, 5.0);
        let new = next_phase(1_798_000_000.0, 0);
        assert_eq!(state(new - 3600.0, 0.0, 0.0).phase_index, 0.0);
        assert_eq!(state(new + 3600.0, 0.0, 0.0).phase_index, 0.0);
        assert_eq!(state(new - 50_000.0, 0.0, 0.0).phase_index, 7.0);
    }

    #[test]
    fn no_rise_or_set_near_the_pole() {
        let e = events(1_798_000_000.0, 1_798_086_400.0, 89.9, 0.0);
        assert!(e.rise.is_nan() && e.set.is_nan());
    }
}
