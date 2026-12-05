//! The elliptic cylinder of `geometry/elliptic-cylinder` (x²/25 + y²/9 ≤ 1 from z = 0 to 10)
//! shrunk by 1: every point of it at least 1 inside it.
//!
//! The side is the exact ellipse swept (`ProfileEdge::Exact` of `Curve::Ellipse`), whose offset the
//! kernel reads (`Surface::parallel`), and `offset::shrunk` moves it along its normal.
use crate::cases::geometry::elliptic_cylinder;
use cad_kernel::offset::{shrunk, Join};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    Ok(shrunk(&elliptic_cylinder::build()?, 1., Join::Round)?)
}
