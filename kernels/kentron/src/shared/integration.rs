//! What the integration implementations share: a prism of an outline the pen draws on a plane,
//! a plane given by its two axes, the tools for round holes and obround slots, and an arc of a
//! given radius from one point to another, for outlines whose arcs do not meet their lines
//! tangentially.
use crate::bench::{p, v};
use kentron::math::{Direction, Frame, Point, Vector};
use kentron::primitives::Cylinder;
use kentron::sketch::{self, Outcome, Step};
use kentron::sweep;
use kentron::topology::{Model, Shape};

/// The solid the pen's closed outline `steps` on `plane` sweeps along `by`.
pub fn prism(m: &mut Model, plane: Frame, steps: &[Step], by: Vector) -> kentron::Result<Shape> {
    let face = sketch::profile(m, plane, steps, Outcome::Face)?;
    Ok(sweep::extrude(m, face, by)?.shape)
}

/// The plane at `origin` with u along `u` and v along `v` (its normal u × v).
pub fn plane(origin: Point, u: Direction, v: Direction) -> Frame {
    let normal = Direction::try_from_vector(u.cross(v)).expect("u and v apart");
    Frame::new(origin, normal, u)
}

/// A round hole's tool: the cylinder of `radius` about the line through `centre` along `axis`,
/// reaching `reach` either side of it.
pub fn drill(m: &mut Model, centre: Point, axis: Direction, radius: f64, reach: f64) -> kentron::Result<Shape> {
    let start = centre - Vector::from(axis) * reach;
    Cylinder::new(radius, 2.0 * reach).with_frame(Frame::from_z(start, axis)).build(m)
}

/// An upright obround slot's tool, its ends' centres `(x, y0)` and `(x, y1)`, `radius` round,
/// from z = `z0` up to `z1`.
pub fn slot(m: &mut Model, x: f64, y0: f64, y1: f64, radius: f64, z0: f64, z1: f64) -> kentron::Result<Shape> {
    use Step::{Arc, Start, To};
    let steps = [Start(x + radius, y0), To(x + radius, y1), Arc { radius, angle: 180.0 }, To(x - radius, y0),
        Arc { radius, angle: 180.0 }];
    prism(m, plane(p(0.0, 0.0, z0), Direction::X, Direction::Y), &steps, v(0.0, 0.0, z1 - z0))
}

/// The pen's steps drawing the shorter arc of `radius` from `from` (where the pen is) to `to`,
/// anticlockwise or not: its centre on the arc's inside, `radius` from both, and the pen turned
/// to the arc's tangent at `from` before it.
pub fn arc_to(from: (f64, f64), to: (f64, f64), radius: f64, anticlockwise: bool) -> [Step; 2] {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let chord = dx.hypot(dy);
    let inward = (radius * radius - chord * chord / 4.0).sqrt() / chord;
    let side = if anticlockwise { 1.0 } else { -1.0 }; // the centre left of the chord, or right
    let centre = (from.0 + dx / 2.0 - side * inward * dy, from.1 + dy / 2.0 + side * inward * dx);
    let a = (from.1 - centre.1).atan2(from.0 - centre.0);
    let b = (to.1 - centre.1).atan2(to.0 - centre.0);
    let mut sweep = (b - a).to_degrees() * side;
    if sweep < 0.0 {
        sweep += 360.0;
    }
    let heading = a.to_degrees() + side * 90.0;
    [Step::Heading(heading), Step::Arc { radius: side * radius, angle: sweep }]
}
