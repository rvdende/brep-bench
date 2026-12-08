//! The plate from the origin to (14, 8, 4), drilled down through by two holes of radius 1.25 about
//! (3.5, 4) and (10.5, 4), then cross-drilled end to end by a bore of radius 1.4 on the line
//! y = 4.5, z = 2, which crosses both holes off centre.
use springrep::boolean::difference;
use springrep::topo::Brep;

use crate::shared::boolean::rod;
use crate::shared::e;
use crate::shared::tangent::between;

pub fn build() -> Result<Brep, String> {
    let plate = between([0., 0., 0.], [14., 8., 4.], "plate")?;
    // each cutter runs 1 past the faces it goes through
    let first = rod([3.5, 4., -1.], [0., 0., 1.], 1.25, 6., "hole_a")?;
    let second = rod([10.5, 4., -1.], [0., 0., 1.], 1.25, 6., "hole_b")?;
    let bore = rod([-1., 4.5, 2.], [1., 0., 0.], 1.4, 16., "bore")?;
    let drilled = difference(&plate, &first).map_err(e)?;
    let drilled = difference(&drilled, &second).map_err(e)?;
    difference(&drilled, &bore).map_err(e)
}
