//! `fillet/elliptic-section-cylinder-rim` at a hundredth of its size: a cylinder of radius 0.05
//! from z = 0 to 0.1, the circle where its side meets its top rounded by a quarter ellipse reaching
//! 0.01 across the top and 0.03 down the side.
use springrep::topo::Brep;

use crate::shared::fillet::cylinder_rim_rounded_elliptically;

pub fn build() -> Result<Brep, String> {
    cylinder_rim_rounded_elliptically(0.05, 0.1, 0.01, 0.03)
}
