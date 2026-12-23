//! Where the planets are around the Sun, from NASA JPL's "Keplerian elements for
//! approximate positions of the major planets", table 1, valid from 1800 to 2050.

use crate::{delta_t, norm, sky, DAY};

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

/// Directions in degrees, anticlockwise when looking down from the north.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SolarSystem {
    /// Seen from the Sun: Mercury, Venus, Earth, Mars, Jupiter, Saturn, Uranus,
    /// Neptune, Pluto.
    pub planets: [f64; 9],
    /// The Moon, seen from the Earth.
    pub moon: f64,
}

pub fn solar_system(unix: f64) -> SolarSystem {
    let t = ((unix + delta_t(unix)) / DAY + 2_440_587.5 - 2_451_545.0) / 36_525.0;
    let planets = ELEMENTS.map(|e| longitude(e, t));
    // The Sun is directly opposite the direction from the Sun to the Earth.
    let moon = norm(planets[2] + 180.0 + sky(unix).elongation);
    SolarSystem { planets, moon }
}

fn longitude(e: [f64; 10], t: f64) -> f64 {
    let at = |i: usize| e[i] + e[i + 1] * t;
    let (ecc, incl) = (at(0), at(2).to_radians());
    let (mean, perihelion, node) = (at(4), at(6), at(8));

    // Kepler's equation, by Newton's method.
    let mean_anomaly = norm(mean - perihelion).to_radians();
    let mut anomaly = mean_anomaly + ecc * mean_anomaly.sin();
    for _ in 0..8 {
        anomaly -= (anomaly - ecc * anomaly.sin() - mean_anomaly) / (1.0 - ecc * anomaly.cos());
    }
    let true_anomaly =
        ((1.0 - ecc * ecc).sqrt() * anomaly.sin()).atan2(anomaly.cos() - ecc);

    // From the tilted orbit to the plane of the Earth's orbit.
    let from_node = true_anomaly + (perihelion - node).to_radians();
    let along = (from_node.sin() * incl.cos()).atan2(from_node.cos());
    norm(along.to_degrees() + node)
}
