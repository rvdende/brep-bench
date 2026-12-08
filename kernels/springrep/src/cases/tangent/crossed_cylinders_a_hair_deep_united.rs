//! Two cylinders 26 long crossed at right angles, united: radius 2 along the x axis, and radius
//! 5.5 parallel to y about the line x = 0, z = 7.499995, overlapping only 5·10⁻⁶ deep.
use springrep::boolean::union;
use springrep::topo::Brep;

use crate::shared::e;
use crate::shared::tangent::rod;

pub fn build() -> Result<Brep, String> {
    let along_x = rod([-13., 0., 0.], [1., 0., 0.], [0., 0., -1.], 2., 26., "along_x")?;
    let along_y = rod([0., -13., 7.499995], [0., 1., 0.], [0., 0., 1.], 5.5, 26., "along_y")?;
    union(&along_x, &along_y).map_err(e)
}
