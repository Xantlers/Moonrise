//! Where the planets are around the Sun, from NASA JPL's "Keplerian elements for
//! approximate positions of the major planets", table 1, valid from 1800 to 2050.

use crate::{
    altitude_of, azimuth_of, centuries, cos, find_events, norm, sin, sky, to_equatorial,
    Equatorial, MoonEvents, AU_KM, HORIZON_REFRACTION,
};

const EARTH: usize = 2;
const LIGHT_SECONDS_PER_AU: f64 = 499.004_784;

/// Average distance from the Sun, in units of the Earth's. It barely changes.
const SIZES: [f64; 9] = [
    0.38709927, 0.72333566, 1.00000261, 1.52371034, 5.20288700, 9.53667594, 19.18916464,
    30.06992276, 39.48211675,
];

/// Eccentricity, inclination, mean longitude, longitude of perihelion and longitude
/// of the ascending node, each followed by its change per century.
const ELEMENTS: [[f64; 10]; 9] = [
    // Mercury
    [0.20563593, 0.00001906, 7.00497902, -0.00594749, 252.25032350, 149472.67411175,
     77.45779628, 0.16047689, 48.33076593, -0.12534081],
    // Venus
    [0.00677672, -0.00004107, 3.39467605, -0.00078890, 181.97909950, 58517.81538729,
     131.60246718, 0.00268329, 76.67984255, -0.27769418],
    // Earth
    [0.01671123, -0.00004392, -0.00001531, -0.01294668, 100.46457166, 35999.37244981,
     102.93768193, 0.32327364, 0.0, 0.0],
    // Mars
    [0.09339410, 0.00007882, 1.84969142, -0.00813131, -4.55343205, 19140.30268499,
     -23.94362959, 0.44441088, 49.55953891, -0.29257343],
    // Jupiter
    [0.04838624, -0.00013253, 1.30439695, -0.00183714, 34.39644051, 3034.74612775,
     14.72847983, 0.21252668, 100.47390909, 0.20469106],
    // Saturn
    [0.05386179, -0.00050991, 2.48599187, 0.00193609, 49.95424423, 1222.49362201,
     92.59887831, -0.41897216, 113.66242448, -0.28867794],
    // Uranus
    [0.04725744, -0.00004397, 0.77263783, -0.00242939, 313.23810451, 428.48202785,
     170.95427630, 0.40805281, 74.01692503, 0.04240589],
    // Neptune
    [0.00859048, 0.00005105, 1.77004347, 0.00035372, -55.12002969, 218.45945325,
     44.96476227, -0.32241464, 131.78422574, -0.00508664],
    // Pluto
    [0.24882730, 0.00005170, 17.14001206, 0.00004818, 238.92903833, 145.20780515,
     224.06891629, -0.04062942, 110.30393684, -0.01183482],
];

/// How many points `orbit` returns.
pub const ORBIT_POINTS: usize = 120;

/// A place seen from above the Sun's north pole.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct OrbitPoint {
    /// Direction from the Sun in degrees, anticlockwise.
    pub angle: f64,
    /// Distance from the Sun, where 1 is the Earth's average distance.
    pub distance: f64,
}

/// One planet's orbit at one moment. Angles are in degrees, apart from `anomaly`.
struct Path {
    size: f64,
    ecc: f64,
    incl: f64,
    perihelion: f64,
    node: f64,
    /// How far along the orbit the planet is: the eccentric anomaly, in radians.
    anomaly: f64,
}

impl Path {
    fn new(unix: f64, planet: usize) -> Path {
        let t = centuries(unix);
        let e = ELEMENTS[planet];
        let at = |i: usize| e[i] + e[i + 1] * t;
        let (ecc, incl) = (at(0), at(2));
        let (mean, perihelion, node) = (at(4), at(6), at(8));

        // Kepler's equation, by Newton's method.
        let mean_anomaly = norm(mean - perihelion).to_radians();
        let mut anomaly = mean_anomaly + ecc * mean_anomaly.sin();
        for _ in 0..8 {
            anomaly -= (anomaly - ecc * anomaly.sin() - mean_anomaly) / (1.0 - ecc * anomaly.cos());
        }
        Path { size: SIZES[planet], ecc, incl, perihelion, node, anomaly }
    }

    /// Position at `anomaly`, from the Sun, in units of the Earth's average distance.
    /// x and y lie in the plane of the Earth's orbit in the year 2000, x to the equinox.
    fn point(&self, anomaly: f64) -> [f64; 3] {
        let radius = self.size * (1.0 - self.ecc * anomaly.cos());
        let true_anomaly = ((1.0 - self.ecc * self.ecc).sqrt() * anomaly.sin())
            .atan2(anomaly.cos() - self.ecc)
            .to_degrees();
        // From the tilted orbit to the plane of the Earth's orbit.
        let from_node = true_anomaly + self.perihelion - self.node;
        let (across, along) = (sin(from_node) * cos(self.incl), cos(from_node));
        [
            radius * (along * cos(self.node) - across * sin(self.node)),
            radius * (along * sin(self.node) + across * cos(self.node)),
            radius * sin(from_node) * sin(self.incl),
        ]
    }
}

/// A planet's whole path. The first point is where the planet is now, and the rest go
/// back the way it came. 0 is Mercury and 8 is Pluto.
pub fn orbit(unix: f64, planet: usize) -> [OrbitPoint; ORBIT_POINTS] {
    let path = Path::new(unix, planet);
    std::array::from_fn(|i| {
        let back = std::f64::consts::TAU * i as f64 / ORBIT_POINTS as f64;
        let [x, y, _] = path.point(path.anomaly - back);
        OrbitPoint { angle: norm(y.atan2(x).to_degrees()), distance: x.hypot(y) }
    })
}

/// What a planet looks like at one moment from one place on Earth.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PlanetState {
    /// Height above the horizon, without the bending of light by the air.
    pub altitude: f64,
    /// Compass direction, clockwise from north.
    pub azimuth: f64,
    /// 1 when the planet is above a flat horizon, otherwise 0.
    pub is_up: f64,
    /// Distance from the Earth.
    pub earth_distance_km: f64,
    /// Distance from the Sun.
    pub sun_distance_km: f64,
    /// Lit part of the disc seen from the Earth, 0 to 1.
    pub illumination: f64,
}

fn length(v: [f64; 3]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// From the Sun to the planet and from the Earth to the planet. Shows the planet where
/// it was when the light that arrives now left it.
fn seen_from_earth(unix: f64, planet: usize) -> ([f64; 3], [f64; 3]) {
    let place = |time: f64, planet: usize| {
        let path = Path::new(time, planet);
        path.point(path.anomaly)
    };
    let earth = place(unix, EARTH);
    let mut from_sun = place(unix, planet);
    let mut from_earth = std::array::from_fn(|i| from_sun[i] - earth[i]);
    for _ in 0..2 {
        from_sun = place(unix - length(from_earth) * LIGHT_SECONDS_PER_AU, planet);
        from_earth = std::array::from_fn(|i| from_sun[i] - earth[i]);
    }
    (from_sun, from_earth)
}

fn planet_position(from_earth: [f64; 3], unix: f64) -> Equatorial {
    let t = centuries(unix);
    let [x, y, z] = from_earth;
    // The equinox has moved since 2000. The tiny tilt of the Earth's orbit is left out.
    let lon = y.atan2(x).to_degrees() + 1.396_971 * t + 0.000_308_6 * t * t;
    let lat = z.atan2(x.hypot(y)).to_degrees();
    to_equatorial(lon, lat, 23.439_291_1 - 0.013_004_2 * t)
}

/// A planet seen from the Earth. 0 is Mercury and 8 is Pluto. For the Earth itself (2)
/// only the distance from the Sun means anything.
pub fn planet_state(unix: f64, planet: usize, lat: f64, lon: f64) -> PlanetState {
    let (from_sun, from_earth) = seen_from_earth(unix, planet);
    let sun_distance = length(from_sun);
    if planet == EARTH {
        return PlanetState { sun_distance_km: sun_distance * AU_KM, ..Default::default() };
    }
    let earth_distance = length(from_earth);
    let position = planet_position(from_earth, unix);
    let (altitude, hour_angle) = altitude_of(position, unix, lat, lon);
    let toward_both: f64 = (0..3).map(|i| from_sun[i] * from_earth[i]).sum();
    PlanetState {
        altitude,
        azimuth: azimuth_of(position, hour_angle, lat),
        is_up: if altitude > -HORIZON_REFRACTION { 1.0 } else { 0.0 },
        earth_distance_km: earth_distance * AU_KM,
        sun_distance_km: sun_distance * AU_KM,
        illumination: (1.0 + toward_both / (sun_distance * earth_distance)) / 2.0,
    }
}

/// First rise, set and highest point of a planet from `start` up to `end`.
/// The Earth never rises or sets, so all three are missing for it.
pub fn planet_events(start: f64, end: f64, planet: usize, lat: f64, lon: f64) -> MoonEvents {
    if planet == EARTH {
        return MoonEvents { rise: f64::NAN, set: f64::NAN, transit: f64::NAN };
    }
    find_events(start, end, |t| {
        let position = planet_position(seen_from_earth(t, planet).1, t);
        let (altitude, hour_angle) = altitude_of(position, t, lat, lon);
        (altitude + HORIZON_REFRACTION, hour_angle)
    })
}

/// Direction of the Moon seen from the Earth, on the same map.
pub fn moon_direction(unix: f64) -> f64 {
    // The Sun is directly opposite the direction from the Sun to the Earth.
    norm(orbit(unix, EARTH)[0].angle + 180.0 + sky(unix).elongation)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The great conjunction of 21 December 2020: Jupiter and Saturn 0.1 degrees apart.
    #[test]
    fn jupiter_met_saturn_in_2020() {
        let time = 1_608_575_400.0;
        let [jupiter, saturn] = [4, 5].map(|p| planet_position(seen_from_earth(time, p).1, time));
        let apart = (norm(jupiter.ra - saturn.ra + 180.0) - 180.0).hypot(jupiter.dec - saturn.dec);
        assert!(apart < 0.3, "{apart}");
    }

    #[test]
    fn the_earth_never_rises() {
        assert!(planet_events(1.8e9, 1.8e9 + 86_400.0, EARTH, 40.0, -74.0).rise.is_nan());
        let distance = planet_state(1.8e9, EARTH, 40.0, -74.0).sun_distance_km / AU_KM;
        assert!((0.98..1.02).contains(&distance));
    }
}
