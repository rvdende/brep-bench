//! The rod and groove of `swept/torus-screwed-through-rod`, turned rigidly about the origin so that
//! the rod's axis is no longer a coordinate axis. Write u = (2, −2, 1)/3, v = (2, 1, −2)/3 and w =
//! (1, 2, 2)/3: three unit vectors square to one another, right-handed (u × v = w). The point that
//! case puts at (x, y, z) is here at x·u + y·v + z·w.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::Motion;

pub fn build(s: &mut Scene) -> Built {
    let (u, v, w) = (
        Point3::new(2.0, -2.0, 1.0) / 3.0,
        Point3::new(2.0, 1.0, -2.0) / 3.0,
        Point3::new(1.0, 2.0, 2.0) / 3.0,
    );
    let tilt = |p: Point3| u * p.x + v * p.y + w * p.z;
    let rod = placed(&rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?, &tilt)?;
    // The wheel of that case: the torus of radii 6 and 2 about (11.5, 0, 0), its axis
    // (0, cos h, −sin h) at the helix angle h = atan(2π·5.5 / 30).
    let h = (std::f64::consts::TAU * 5.5 / 30.0).atan();
    let lean = rotation_x(-(FRAC_PI_2 + h));
    let ring = torus(s, 6.0, 2.0, 0.0)?;
    let wheel = placed(&ring, &|p| tilt(lean * p + Point3::new(11.5, 0.0, 0.0)))?;
    // Right-handed about w, rising 30 a turn along it, from a turn of −108° to one of +348°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: w,
        from: (-108f64).to_radians(),
        to: 348f64.to_radians(),
        rise: 30.0 / std::f64::consts::TAU,
    };
    let groove = swept_whole(&wheel, &screw, "groove")?;
    apply(Op::Cut, &rod, &groove)
}
