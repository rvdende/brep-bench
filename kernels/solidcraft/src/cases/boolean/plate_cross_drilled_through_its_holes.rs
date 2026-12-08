//! A plate from the origin to (14, 8, 4) drilled down through by two holes of radius 1.25 at
//! (3.5, 4) and (10.5, 4), then cross-drilled along its length by a bore of radius 1.4 on the line
//! y = 4.5, z = 2, which crosses each hole off centre.
use crate::solids::*;

pub fn build() -> R<Body> {
    let mut plate = block((0.0, 0.0, 0.0), (14.0, 8.0, 4.0))?;
    for x in [3.5, 10.5] {
        plate = cut(&plate, &zcyl(x, 4.0, 1.25, -1.0, 5.0)?)?;
    }
    // the bore runs a unit past the plate at both ends
    let bore = solidcraft_kernel::cylinder(v3(-1.0, 4.5, 2.0), Vec3::X, 1.4, 16.0)?;
    cut(&plate, &bore)
}
