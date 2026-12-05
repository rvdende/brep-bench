//! The solid prolate spheroid (x² + y²)/9 + z²/36 ≤ 1 hollowed to a closed wall 1 thick: the cavity
//! bounded by the spheroid's surface moved 1 inward along its normals, which is no ellipsoid.
use cad_kernel::build::ellipsoid;
use cad_kernel::offset::{shelled, Join, Side};
use cad_kernel::topo::Brep;

const EQUATOR: f64 = 3.;
const POLE: f64 = 6.;

pub fn build() -> Result<Brep, String> {
    // the kernel's ellipsoid about the origin, its third semi-axis along z: the unit ball stretched
    let spheroid = ellipsoid([0., 0., 0.], [0., 0., 1.], [1., 0., 0.], [EQUATOR, EQUATOR, POLE])?;
    Ok(shelled(&spheroid, &[], 1., Side::In, Join::Round)?)
}
