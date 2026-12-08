//! The shank of an M6 screw 16 long on the z axis, turned from the outline (0, 0), (3, 0),
//! (3, 0.5), (r₁, 3), (r₁, 15.8), (r₁ − 0.2, 16), (0, 16), r₁ = 3 − 5√3/16 the minor radius, joined
//! to its external thread of pitch 1, right-handed, of the metric basic profile: the ridge's
//! trapezoid (1/8 + (3 − ρ)·2/√3 along the axis at radius ρ, centred on z = k + 1/2 + φ/2π) carried
//! along the screw by the kernel's helical sweep, kept from z = 0.5 up to the point's 45° cone.
use crate::solids::*;
use solidcraft_kernel::sweep_helix;

const PITCH: f64 = 1.0;
const LENGTH: f64 = 16.0;
const MAJOR: f64 = 3.0;
const TOP: f64 = 0.5;

pub fn build() -> R<Body> {
    let minor = MAJOR - 5.0 / 16.0 * 3f64.sqrt() * PITCH;
    let tip = minor - 0.2;
    let shank = revolve_z(
        polygon(&[(0.0, 0.0), (MAJOR, 0.0), (MAJOR, TOP), (minor, TOP + 2.5), (minor, LENGTH - 0.2), (tip, LENGTH), (0.0, LENGTH)]),
        360.0,
    )?;
    // the ridge's trapezoid in the half-plane y = 0, centred on z = −0.5, reaching 0.1 inside the
    // core, carried along the screw from a turn below the runout to a turn past the end
    let w = |r: f64| PITCH / 8.0 + (MAJOR - r) * 2.0 / 3f64.sqrt();
    let (base, z) = (minor - 0.1, TOP - PITCH);
    let section = polygon(&[(base, z - w(base) / 2.0), (MAJOR, z - w(MAJOR) / 2.0), (MAJOR, z + w(MAJOR) / 2.0), (base, z + w(base) / 2.0)]);
    let turns = (LENGTH - TOP + 2.0 * PITCH) / PITCH;
    let ridge = sweep_helix(&xz(), &section, Vec3::ZERO, Vec3::Z, PITCH, turns)?;
    // kept from the runout's start up to the point's cone, the 45° cone through (r₁ − 0.2, 16)
    let wide = MAJOR + 1.0;
    let point = revolve_z(polygon(&[(0.0, TOP), (wide, TOP), (wide, LENGTH - (wide - tip)), (tip, LENGTH), (0.0, LENGTH)]), 360.0)?;
    union(&shank, &common(&ridge, &point)?)
}
