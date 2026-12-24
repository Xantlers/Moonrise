# Moonrise

Moon phase lite application, live at https://tooth.horse/Moonrise/.

A light web page that shows the Moon right now: its phase, the next moonrise and moonset, the paths of the Moon and Sun across the sky with sunrise and sunset, and a map of the planets on their real orbits, Pluto included. Point at the Moon, or tap it, to find its seas, big craters and Apollo landing sites. Pick a planet to see it up close, with its distance, facts and rise and set times. No ads and no tracking.

The calculations are written in Rust and run in the browser as WebAssembly. The page asks for your location so the times fit where you are. Your location stays in your browser. If you say no, you can pick a city.

## Files

| Path | What it holds |
| --- | --- |
| `docs` | The finished page. This folder is all a web host needs |
| `docs/planets` | Drawings of the planets |
| `template.html` | The page's design and code. Edit this one |
| `engine` | The Moon and planet calculations, in Rust |
| `zones.json` | The cities in the list, one per time zone |
| `build.py` | Puts everything together into `docs/index.html` |

## Change it

1. Install [Rust](https://rustup.rs), then run `rustup target add wasm32-unknown-unknown`.
2. Edit `template.html` or the files in `engine/src`.
3. Run `python3 build.py`, then open `docs/index.html` to see the result.

Run `cargo test` inside `engine` to test the calculations. The iPhone app uses a copy of the same engine, so make engine changes in both.

## Credits

- Moon image: [Solar System Scope](https://www.solarsystemscope.com/textures/), based on NASA data, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Cropped to a disc and recoloured. `moon-close.webp` adds fine detail from the Moon map by [NASA's Scientific Visualization Studio](https://svs.gsfc.nasa.gov/4720).
- Moon calculations follow Jean Meeus, *Astronomical Algorithms*, 2nd edition.
- Planet positions use NASA JPL's approximate Keplerian elements, valid from 1800 to 2050.
- Apollo landing sites are from NASA's [landing site coordinates](https://nssdc.gsfc.nasa.gov/planetary/lunar/lunar_sites.html). Seas and craters use their official map positions.
- Planet pictures are drawings made for this page. The Earth's coastlines are from [Natural Earth](https://www.naturalearthdata.com), public domain.
- Planet sizes, days, years and moons are from NASA's [planetary fact sheets](https://nssdc.gsfc.nasa.gov/planetary/factsheet/).
- City positions come from the IANA time zone database.
