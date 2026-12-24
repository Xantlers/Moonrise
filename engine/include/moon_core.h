#ifndef MOON_CORE_H
#define MOON_CORE_H

#include <stdint.h>

// Times are Unix seconds. Angles are degrees. See engine/src/lib.rs for each field.

typedef struct {
    double elongation;
    double illumination;
    double age_days;
    double distance_km;
    double altitude;
    double azimuth;
    double is_up;
    double bright_limb_angle;
    double north_angle;
    double phase_index;
} MoonState;

typedef struct {
    double rise;
    double set;
    double transit;
} MoonEvents;

// Seen from above the Sun's north pole.
typedef struct {
    double angle;
    double distance;
} OrbitPoint;

typedef struct {
    double altitude;
    double azimuth;
    double is_up;
    double earth_distance_km;
    double sun_distance_km;
    double illumination;
} PlanetState;

#define ORBIT_POINTS 120

void moon_state(double unix_time, double lat, double lon, MoonState *out);
void moon_events(double start, double end, double lat, double lon, MoonEvents *out);
void sun_events(double start, double end, double lat, double lon, MoonEvents *out);
double sun_altitude(double unix_time, double lat, double lon);
// Planet 0 is Mercury and 8 is Pluto. Writes ORBIT_POINTS points, the first one for now.
void planet_orbit(double unix_time, int32_t planet, OrbitPoint *out);
// How a planet looks from a place on Earth. Planet 2, the Earth, only has a Sun distance.
void planet_state(double unix_time, int32_t planet, double lat, double lon, PlanetState *out);
void planet_events(double start, double end, int32_t planet, double lat, double lon,
                   MoonEvents *out);
double moon_direction(double unix_time);
double moon_next_phase(double unix_time, int32_t quarter);

#endif
