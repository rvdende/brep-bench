//! The kernel's curvature-continuous blend (`fillet_g2`) has a section of its own, which takes
//! the area a round of 3 takes, and no layer's blend takes the case's quartic, so the block is cut
//! by the corner outside the quartic instead: the quartic Bézier through (17, 10), (18.5, 10),
//! (20, 10), (20, 8.5) and (20, 7) in x and z, closed round the corner outside the block and
//! extruded along y past both ends.
use crate::solids::*;
use solidcore_record::Seg2;

pub fn build() -> R<Body> {
    let block = block((0.0, 0.0, 0.0), (20.0, 10.0, 10.0))?;
    let (on_top, on_end) = (v2(17.0, 10.0), v2(20.0, 7.0));
    // the quartic's five control points; a Bézier segment's unused tail is zero
    let mut p = [Vec2::ZERO; 10];
    p[..5].copy_from_slice(&[on_top, v2(18.5, 10.0), v2(20.0, 10.0), v2(20.0, 8.5), on_end]);
    let mut segs = vec![Seg2::Bezier { n: 4, p }];
    let around = [on_end, v2(21.0, 7.0), v2(21.0, 11.0), v2(17.0, 11.0), on_top];
    segs.extend(around.windows(2).map(|p| Seg2::Line { a: p[0], b: p[1] }));
    let outside = Region2 { outer: Loop2 { segs }, holes: vec![] };
    // the plane of `xz` has its normal along −y: from y = 11 to y = −1
    cut(&block, &extrude(&xz(), outside, -11.0, 1.0)?)
}
