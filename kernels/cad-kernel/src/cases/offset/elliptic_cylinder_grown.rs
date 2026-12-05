//! The elliptic cylinder of `geometry/elliptic-cylinder` (x²/25 + y²/9 ≤ 1 from z = 0 to 10)
//! grown by 1: every point within 1 of it.
//!
//! The side is the exact ellipse swept (`ProfileEdge::Exact` of `Curve::Ellipse`), whose offset the
//! kernel reads (`Surface::parallel`), and `offset::grown` moves it along its normal.
use crate::cases::geometry::elliptic_cylinder;
use cad_kernel::offset::{grown, Join};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    Ok(grown(&elliptic_cylinder::build()?, 1., Join::Round)?)
}
