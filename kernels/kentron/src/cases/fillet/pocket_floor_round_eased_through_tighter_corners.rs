//! A block from (−40, −40, 0) to (40, 40, 16) with a pocket cut 10 deep into its top: the square
//! from (−25, −25) to (25, 25) with its corners rounded to radius 4, drawn with kentron's pen on
//! the floor z = 6 (each side as its two halves, from its middle) and extruded up past the top.
//! The rim of the pocket's floor, its sixteen half sides and four quarter circles in one tangent
//! chain, rounded with kentron's linear fillet (`blend::fillet_linear`): along each half side
//! from 6 at the side's middle to 4 at its end, and 4 round each corner.
use crate::bench::{edge_through, p};
use crate::shared::fillet::plan_prism;
use crate::Refusal;
use kentron::blend;
use kentron::boolean;
use kentron::geometry::ParametricCurve;
use kentron::primitives::Cuboid;
use kentron::sketch::Step::{Arc, Forward, Start};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let block = Cuboid::from_corners(p(-40.0, -40.0, 0.0), p(40.0, 40.0, 16.0)).build(m)?;
    let outline = [
        Start(0.0, -25.0),
        Forward(21.0), Arc { radius: 4.0, angle: 90.0 },
        Forward(21.0), Forward(21.0), Arc { radius: 4.0, angle: 90.0 },
        Forward(21.0), Forward(21.0), Arc { radius: 4.0, angle: 90.0 },
        Forward(21.0), Forward(21.0), Arc { radius: 4.0, angle: 90.0 },
        Forward(21.0),
    ];
    let pocket = plan_prism(m, 6.0, &outline, 20.0)?;
    let block = boolean::difference(m, block, pocket)?;
    let mut edges = Vec::new();
    // Each half side: 6 at the side's middle (an end on an axis), 4 at its corner's end.
    for (x, y) in [(10.5, -25.0), (25.0, -10.5), (25.0, 10.5), (10.5, 25.0), (-10.5, 25.0), (-25.0, 10.5), (-25.0, -10.5), (-10.5, -25.0)] {
        let edge = edge_through(m, block, p(x, y, 6.0))?;
        let (curve, first, _) = m.edge_curve(edge).ok_or("the edge has no curve")?;
        let start = curve.point(first);
        let at_middle = start.x.abs() < 1e-6 || start.y.abs() < 1e-6;
        edges.push(if at_middle { (edge, 6.0, 4.0) } else { (edge, 4.0, 6.0) });
    }
    let c = 21.0 + 4.0 * std::f64::consts::FRAC_1_SQRT_2;
    for (x, y) in [(c, -c), (c, c), (-c, c), (-c, -c)] {
        edges.push((edge_through(m, block, p(x, y, 6.0))?, 4.0, 4.0));
    }
    Ok(blend::fillet_linear(m, block, &edges)?)
}
