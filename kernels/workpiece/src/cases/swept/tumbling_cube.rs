//! The solid a cube fills as it tumbles: it turns about one axis while being watched from a frame
//! that turns about another.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let cube = block(s, [2.4, -0.6, 1.4], [3.6, 0.6, 2.6])?;
    // At t from −75° to 75°: turned by t/4 about the vertical line through (2, 0, 0), and then by
    // −t about the line through (0, 0.5, 0.5) along x.
    let (from, to) = ((-75f64).to_radians(), 75f64.to_radians());
    let tumble = Motion::Both(
        Box::new(Motion::turn(Point3::new(2.0, 0.0, 0.0), Point3::Z, from / 4.0, to / 4.0)),
        Box::new(Motion::turn(Point3::new(0.0, 0.5, 0.5), Point3::X, -from, -to)),
    );
    kernel(passed(&cube, &tumble, "tumbled"))
}
