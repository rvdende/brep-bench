//! The block from the origin to (20, 10, 10), the edge where its top z = 10 meets its end x = 20
//! blended curvature-continuously by the quartic Bézier with control points (17, 10), (18.5, 10),
//! (20, 10), (20, 8.5), (20, 7) in each plane y = c.
use springrep::math::Vec2;
use springrep::profile::{NamedSegment, Profile, Segment};
use springrep::sweep::extrude;
use springrep::topo::Brep;

use crate::shared::{e, frame};

pub fn build() -> Result<Brep, String> {
    // Workaround: springrep's curvature-continuous blend, fillet_g2, has a section of its own (a
    // rational quintic set by the ball's contacts and the radius at its middle), not this quartic:
    // it takes 6.23 from the block where the quartic takes 9. The blend is the same section in
    // every plane y = c, so the blended block is its section, the quartic in place of the corner,
    // extruded along y.
    let xz = frame([0., 0., 0.], [0., 1., 0.], [1., 0., 0.])?;
    let p = |x: f64, z: f64| Vec2::new(x, -z); // the frame's y is −z
    let line = |a: Vec2, b: Vec2, name: &str| NamedSegment::new(Segment::Line { a, b }, name);
    let quartic = Segment::Bezier {
        ctrl: vec![p(20., 7.), p(20., 8.5), p(20., 10.), p(18.5, 10.), p(17., 10.)],
        weights: vec![1.; 5],
    };
    let section = Profile::outline(vec![
        line(p(0., 0.), p(20., 0.), "bottom"),
        line(p(20., 0.), p(20., 7.), "end"),
        NamedSegment::new(quartic, "blend"),
        line(p(17., 10.), p(0., 10.), "top"),
        line(p(0., 10.), p(0., 0.), "back"),
    ]);
    extrude(&section, &xz, 10., "block").map_err(e)
}
