//! An oblate spheroid about z: the ellipse x²/36 + z²/9 ≤ 1 of the xz plane turned once about z.
use cad_kernel::build::ellipsoid;
use cad_kernel::topo::Brep;

const EQUATOR: f64 = 6.;
const POLE: f64 = 3.;

pub fn build() -> Result<Brep, String> {
    // the kernel's ellipsoid about the origin, its third semi-axis along z: the unit ball stretched
    Ok(ellipsoid([0., 0., 0.], [0., 0., 1.], [1., 0., 0.], [EQUATOR, EQUATOR, POLE])?)
}
