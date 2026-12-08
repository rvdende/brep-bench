//! An M8 shank, plain at radius 4 to z = 7.5, its core running out to the minor radius r₁ by
//! z = 10.625 and on to z = 18.125, united with its external thread of pitch 1.25 (the metric
//! basic profile, right-handed) from z = 6.25 to 15.625: over the turn below the runout the
//! thread's crest lies on the shank's wall.
use crate::solids::*;
use solidcraft_kernel::sweep_helix;

const PITCH: f64 = 1.25;
const MAJOR: f64 = 4.0;
const FROM: f64 = 6.25;
const TO: f64 = 15.625;

pub fn build() -> R<Body> {
    let minor = MAJOR - 5.0 * 3f64.sqrt() * PITCH / 16.0;
    let shank = revolve_z(
        polygon(&[(0.0, 0.0), (MAJOR, 0.0), (MAJOR, 7.5), (minor, 10.625), (minor, 18.125), (0.0, 18.125)]),
        360.0,
    )?;
    // the ridge's trapezoid in the half-plane y = 0, centred on z = 5, reaching 0.1 pitch inside
    // the core, screwed (right-handed, rising a pitch a turn) from a turn below the thread's start
    // to a turn past its end
    let w = |r: f64| PITCH / 8.0 + (MAJOR - r) * 2.0 / 3f64.sqrt();
    let (base, z) = (minor - 0.1 * PITCH, FROM - PITCH);
    let section = polygon(&[
        (base, z - w(base) / 2.0),
        (MAJOR, z - w(MAJOR) / 2.0),
        (MAJOR, z + w(MAJOR) / 2.0),
        (base, z + w(base) / 2.0),
    ]);
    let turns = (TO - FROM + 2.0 * PITCH) / PITCH;
    let ridge = sweep_helix(&xz(), &section, Vec3::ZERO, Vec3::Z, PITCH, turns)?;
    // cut square at the thread's ends
    let ridge = common(&ridge, &zcyl(0.0, 0.0, MAJOR + 1.0, FROM, TO)?)?;
    union(&shank, &ridge)
}
