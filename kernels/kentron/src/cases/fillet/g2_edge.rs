//! The box from the origin to (20, 10, 10), the edge where its top meets its end x = 20 blended
//! curvature-continuously by the quartic Bézier on (17, c, 10), (18.5, c, 10), (20, c, 10),
//! (20, c, 8.5) and (20, c, 7) in every plane y = c: kentron's blend by a given section
//! (`blend::fillet_section`), the quartic in the edge's frame (3 into the top, 1.5, the edge's
//! corner, 1.5 and 3 down the end) swept along the edge.
use crate::bench::{edge_through, p};
use crate::Refusal;
use kentron::blend;
use kentron::geometry::curve2::{BSplineCurve2, Curve2};
use kentron::math::Point2;
use kentron::primitives::Cuboid;
use kentron::topology::{Model, NodeKind, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let block = Cuboid::from_corners(p(0.0, 0.0, 0.0), p(20.0, 10.0, 10.0)).build(m)?;
    let edge = edge_through(m, block, p(20.0, 5.0, 10.0))?;
    let top = m
        .unique_subshapes(block, NodeKind::Face)
        .into_iter()
        .find(|&f| kentron::properties::bounding_box(m, f).min.z > 9.999)
        .ok_or("the box has no top")?;
    let poles = [(3.0, 0.0), (1.5, 0.0), (0.0, 0.0), (0.0, 1.5), (0.0, 3.0)].map(|(s, t)| Point2::new(s, t)).to_vec();
    let quartic = BSplineCurve2::try_new(poles, vec![0.0, 1.0], vec![5, 5], 4)?;
    Ok(blend::fillet_section(m, block, edge, top, &Curve2::BSpline(quartic))?)
}
