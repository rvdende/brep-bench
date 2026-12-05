//! The prism from z = 0 to z = 6 on the periodic uniform cubic B-spline whose eight control points,
//! in order round it, are (−10, −5), (0, −7), (10, −5), (12, 4), (4, 7), (0, 3), (−4, 7), (−12, 4),
//! a bean dented at the top, the spline where its side meets its top chamfered by 1 on both faces:
//! 1 in from the rim across the top, square to it, and 1 down the side. The chamfer is the ruled
//! surface of constant slope 45° between the spline's inner parallel curve at distance 1 on the top
//! and the spline at z = 5 on the side.
//!
//! Refused, by the kernel: "the meeting of `side` with `near` does not close". `fillet::flat_along`
//! reads each leg where one face meets the other's offset by the leg (a spline extrusion's offset
//! is read now), but a flat runs whole round a loop no vertex stops only where the faces' meeting
//! has a period, and the plane across the sweep meets the side on the profile's own B-spline,
//! whose parameter stops at its seam (`Curve::period` is none for a B-spline, closed or not). Read
//! as a closed trace instead, the meeting runs round, but the side swept from the spline has no
//! period either, so the flat's strip on it cannot be seamed where its loop winds round. The
//! ellipse of `elliptic-cylinder-rim` passes as the kernel's exact `Curve::Ellipse`; a bean has
//! no such curve. Nor is there another road: `build::drafted` (a 45° draft from z = 5 would be
//! this chamfer) and `build::offset` refuse a spline, and the solid a 90° cone sweeps with its tip
//! riding the spline at z = 5 (`sweeps::cut_from` along `trajectory::Along`) is refused by
//! the sweep's own judge (`Unbuilt::Wrong`).
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::fillet::flat_along;
use cad_kernel::geom::tolerance;
use cad_kernel::nurbs::BSpline;
use cad_kernel::topo::Brep;
use std::sync::Arc;

const POLES: [[f64; 2]; 8] = [
    [-10., -5.], [0., -7.], [10., -5.], [12., 4.], [4., 7.], [0., 3.], [-4., 7.], [-12., 4.],
];
const HEIGHT: f64 = 6.;
const DISTANCE: f64 = 1.;

pub fn build() -> Result<Brep, String> {
    // the periodic curve written the way cad-kernel holds a B-spline: its eight control points with
    // the first three repeated after the last, on uniform knots, so its domain [3, 11] runs once
    // round
    let poles: Vec<_> = (0..POLES.len() + 3).map(|i| {
        let [x, y] = POLES[i % POLES.len()];
        [x, y, 0.]
    }).collect();
    let knots: Vec<f64> = (0..poles.len() + 4).map(|i| i as f64).collect();
    let outline = BSpline::new(3, knots, poles)?;
    // a point on the rim: the curve's, where its first and second segments join, lifted to the top
    let [x, y, _] = outline.point(4.);
    let floor = Profile { origin: [0., 0., 0.], normal: [0., 0., 1.],
                          loops: vec![vec![ProfileEdge::Spline(Arc::new(outline))]],
                          names: vec![vec!["side".into()]] };
    let boss = prism(&floor, 0., HEIGHT)?;
    // the top rim picked by that point; the kernel would cut the flat between the leg 1 in across
    // the top and the leg 1 down the side
    let piece = flat_along(&boss, [x, y, HEIGHT], [DISTANCE, DISTANCE], None,
                           tolerance(boss.size()))?;
    // the rim is convex: its piece is taken away
    Ok(combined(&boss, &piece, Op::Cut, 0.)?)
}
