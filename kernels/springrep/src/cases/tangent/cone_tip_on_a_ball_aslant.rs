//! The cone with its apex at the origin and its base of radius 5 8 along the axis (1, −0.3, 6),
//! united with the ball of radius 2 about (0, 0, −2): they touch only at the origin.
use springrep::boolean::union;
use springrep::math::{Frame, Vec3};
use springrep::primitive::cone;
use springrep::topo::Brep;

use crate::shared::boolean::ball;
use crate::shared::e;

pub fn build() -> Result<Brep, String> {
    let axis = Frame::from_axis(Vec3::ZERO, Vec3::new(1., -0.3, 6.)).map_err(e)?;
    // the apex (radius 0) at the frame's origin, radius 5 at 8 along its axis
    let tip = cone(&axis, 0., 5., 8., "cone").map_err(e)?;
    let ball = ball([0., 0., -2.], 2., "ball")?;
    union(&tip, &ball).map_err(e)
}
