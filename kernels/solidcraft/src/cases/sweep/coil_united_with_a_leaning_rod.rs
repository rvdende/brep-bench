//! The coil the disk of radius 0.5 about (7, 0, 0.75) in the plane y = 0 sweeps along two
//! right-handed turns of the screw about the z axis rising 2.5 a turn, united with the rod of
//! radius 2 whose axis runs 15 from (2.5, −6.5, 0.5) along (−1, 2.5, 1).
use crate::solids::*;
use solidcraft_kernel::{cylinder, sweep_helix};

pub fn build() -> R<Body> {
    // the disk on `xz`, where a point (x, z) of the section is (x, 0, z); the screw keeps it in
    // its half-plane through the z axis as it turns
    let coil = sweep_helix(&xz(), &disc((7.0, 0.75), 0.5), Vec3::ZERO, Vec3::Z, 2.5, 2.0)?;
    let rod = cylinder(v3(2.5, -6.5, 0.5), v3(-1.0, 2.5, 1.0), 2.0, 15.0)?;
    union(&coil, &rod)
}
