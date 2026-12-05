//! The ellipse x²/25 + y²/9 ≤ 1 in the plane z = 0 extruded up to z = 10.
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::geom::{Curve, Frame};
use cad_kernel::topo::Brep;

const A: f64 = 5.;
const B: f64 = 3.;
const HEIGHT: f64 = 10.;

pub fn build() -> Result<Brep, String> {
    // the floor's one edge the ellipse itself, so the side swept from it is closed round it
    let end = Profile { origin: [0., 0., 0.], normal: [0., 0., 1.],
                        loops: vec![vec![ProfileEdge::Exact(Curve::Ellipse(Frame::WORLD, A, B))]],
                        names: Vec::new() };
    Ok(prism(&end, 0., HEIGHT)?)
}
