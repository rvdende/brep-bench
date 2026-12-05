//! The elliptic cylinder x²/100 + y²/4 ≤ 1 from z = 0 to z = 10, grown by 1: the ellipse curves
//! more tightly at the ends of its long axis (radius 0.4) than the distance grown.
use crate::sketch::elliptic_prism;
use cad_kernel::offset::{grown, Join};
use cad_kernel::topo::Brep;

const A: f64 = 10.;
const B: f64 = 2.;
const HEIGHT: f64 = 10.;

pub fn build() -> Result<Brep, String> {
    Ok(grown(&elliptic_prism(A, B, 0., HEIGHT)?, 1., Join::Round)?)
}
