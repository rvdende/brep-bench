//! The part common to two cylinders of radius 3.5 and length 14 crossed at right angles: one along
//! the x axis, one parallel to y about the line x = 0, z = 0.0002, their axes a hair apart.
use springrep::boolean::intersection;
use springrep::topo::Brep;

use crate::shared::e;
use crate::shared::tangent::rod;

pub fn build() -> Result<Brep, String> {
    let along_x = rod([-7., 0., 0.], [1., 0., 0.], [0., 1., 0.], 3.5, 14., "along_x")?;
    let along_y = rod([0., -7., 0.0002], [0., 1., 0.], [1., 0., 0.], 3.5, 14., "along_y")?;
    intersection(&along_x, &along_y).map_err(e)
}
