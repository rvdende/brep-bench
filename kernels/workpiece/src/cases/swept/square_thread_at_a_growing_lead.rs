//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by a bar carried
//! along a path whose lead grows as it climbs, as a variable-pitch screw is cut.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Law, Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let bar = block(s, [4.0, -8.0, -1.0], [12.0, 8.0, 1.0])?;
    // Turned by θ from −90° to 1260° about the z axis, and risen 6t + 0.3t², t = θ/360°.
    let (from, to) = (-90.0_f64, 1260.0_f64);
    let turns = move |s: f64| (from + (to - from) * s) / 360.0;
    let rate = (to - from) / 360.0;
    let cut = Motion::Both(
        Box::new(Motion::turn(Point3::ZERO, Point3::Z, from.to_radians(), to.to_radians())),
        Box::new(Motion::Sliding {
            way: Point3::Z,
            distance: Law::new(move |s| {
                let t = turns(s);
                (6.0 * t + 0.3 * t * t, (6.0 + 0.6 * t) * rate)
            }),
        }),
    );
    let groove = kernel(passed(&bar, &cut, "groove"))?;
    apply(Op::Cut, &rod, &groove)
}
