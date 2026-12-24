//! Prints values for a comparison with another astronomy library. Reads lines of
//! "state T LAT LON", "events START END LAT LON" or "sun START END LAT LON", "phase T QUARTER",
//! "planets T", "planet T PLANET LAT LON" or "planetevents START END PLANET LAT LON".
use std::io::BufRead;

fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut parts = line.split_whitespace();
        let kind = parts.next().unwrap();
        let n: Vec<f64> = parts.map(|p| p.parse().unwrap()).collect();
        match kind {
            "state" => {
                let s = moon_core::state(n[0], n[1], n[2]);
                println!(
                    "{} {} {} {} {} {} {}",
                    s.elongation, s.illumination, s.distance_km, s.altitude, s.azimuth,
                    s.bright_limb_angle, s.north_angle
                );
            }
            "events" => {
                let e = moon_core::events(n[0], n[1], n[2], n[3]);
                println!("{} {} {}", e.rise, e.set, e.transit);
            }
            "sun" => {
                let e = moon_core::sun_events(n[0], n[1], n[2], n[3]);
                let height = moon_core::sun_altitude(n[0], n[2], n[3]);
                println!("{} {} {}", e.rise, e.set, height);
            }
            "planets" => {
                for planet in 0..9 {
                    let now = moon_core::orbit(n[0], planet)[0];
                    print!("{} {} ", now.angle, now.distance);
                }
                println!("{}", moon_core::moon_direction(n[0]));
            }
            "planet" => {
                let s = moon_core::planet_state(n[0], n[1] as usize, n[2], n[3]);
                println!(
                    "{} {} {} {} {}",
                    s.altitude, s.azimuth, s.earth_distance_km, s.sun_distance_km, s.illumination
                );
            }
            "planetevents" => {
                let e = moon_core::planet_events(n[0], n[1], n[2] as usize, n[3], n[4]);
                println!("{} {} {}", e.rise, e.set, e.transit);
            }
            _ => println!("{}", moon_core::next_phase(n[0], n[1] as i32)),
        }
    }
}
