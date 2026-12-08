//! A cylinder of radius 5 from z = 0 to 10, the circle where its side meets its top rounded by a
//! quarter ellipse reaching 1 across the top and 3 down the side.
use springrep::topo::Brep;

use crate::shared::fillet::cylinder_rim_rounded_elliptically;

pub fn build() -> Result<Brep, String> {
    cylinder_rim_rounded_elliptically(5., 10., 1., 3.)
}
