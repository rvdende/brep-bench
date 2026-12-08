//! The block from (−10, −10, −4) to (10, 10, 0) united with the cone with its apex at the origin
//! and its base of radius 3 3 along the axis (1, 0.3, 3): they touch only at the origin.
use springrep::boolean::union;
use springrep::math::{Frame, Vec3};
use springrep::primitive::cone;
use springrep::topo::Brep;

use crate::shared::e;
use crate::shared::tangent::between;

pub fn build() -> Result<Brep, String> {
    let block = between([-10., -10., -4.], [10., 10., 0.], "block")?;
    let axis = Frame::from_axis(Vec3::ZERO, Vec3::new(1., 0.3, 3.)).map_err(e)?;
    // the apex (radius 0) at the frame's origin, radius 3 at 3 along its axis
    let tip = cone(&axis, 0., 3., 3., "cone").map_err(e)?;
    union(&block, &tip).map_err(e)
}
