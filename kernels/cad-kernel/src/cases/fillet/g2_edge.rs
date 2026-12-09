//! The box from the origin to (20, 10, 10), the edge where its top z = 10 meets its end x = 20
//! blended curvature-continuously: in every plane y = c the quartic Bézier through (17, c, 10),
//! (18.5, c, 10), (20, c, 10), (20, c, 8.5) and (20, c, 7), tangent to the top and the end each 3
//! from the edge with no curvature there.
//!
//! Built round the kernel's lack of a curvature-continuous blend: cad-kernel blends an edge only by
//! a ball (`fillet::roll`, a circular section) or a flat (`fillet::flat_along`). So the piece the
//! blend takes off is drawn from what the case says it is: in each plane y = c the region between
//! the edge's two legs and the quartic, a profile edge the kernel holds exactly, swept along the
//! edge and cut from the block.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::nurbs::BSpline;
use cad_kernel::topo::Brep;
use std::sync::Arc;

const LENGTH: f64 = 20.;
const WIDTH: f64 = 10.;
const HEIGHT: f64 = 10.;
/// How far the blend runs back along the top and down the end from the edge.
const LEG: f64 = 3.;

pub fn build() -> Result<Brep, String> {
    let solid = block([0., 0., 0.], [LENGTH, WIDTH, HEIGHT])?;
    // in the plane y = 0: where the blend touches the top, the edge's point, where it touches the
    // end, and the control points halfway between
    let edge = [LENGTH, 0., HEIGHT];
    let (top, end) = ([LENGTH - LEG, 0., HEIGHT], [LENGTH, 0., HEIGHT - LEG]);
    let poles = vec![top, [LENGTH - LEG / 2., 0., HEIGHT], edge, [LENGTH, 0., HEIGHT - LEG / 2.], end];
    let quartic = BSpline::of(4, vec![0., 0., 0., 0., 0., 1., 1., 1., 1., 1.], poles, None,
        false);
    // the piece's section: the two legs and the quartic between their ends, swept along +y
    let section = Profile { origin: edge, normal: [0., 1., 0.], names: vec![], loops: vec![vec![
        ProfileEdge::Line { a: top, b: edge },
        ProfileEdge::Line { a: edge, b: end },
        ProfileEdge::Spline(Arc::new(quartic)),
    ]] };
    let piece = prism(&section, 0., WIDTH)?;
    Ok(combined(&solid, &piece, Op::Cut, 0.)?)
}
