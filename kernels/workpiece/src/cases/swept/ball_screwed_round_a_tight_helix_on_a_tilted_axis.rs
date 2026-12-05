//! The solid of `swept/ball-screwed-round-a-tight-helix`, turned rigidly about the origin so that
//! its axis is no longer a coordinate axis. Write u = (2, −2, 1)/3, v = (2, 1, −2)/3 and w = (1, 2,
//! 2)/3: three unit vectors square to one another, right-handed (u × v = w). The point that case
//! puts at (x, y, z) is here at x·u + y·v + z·w.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::Motion;

pub fn build(s: &mut Scene) -> Built {
    let (u, w) = (Point3::new(2.0, -2.0, 1.0) / 3.0, Point3::new(1.0, 2.0, 2.0) / 3.0);
    let at = u * 1.5;
    let ball = ball(s, at.to_array(), 2.0, ID)?;
    // Right-handed about w, rising 3 a turn along it, through two turns.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: w,
        from: 0.0,
        to: 2.0 * std::f64::consts::TAU,
        rise: 3.0 / std::f64::consts::TAU,
    };
    swept_whole(&ball, &screw, "swept")
}
