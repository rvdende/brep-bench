//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a helical groove
//! ground around it by a wheel carried along a screw, as a thread is ground.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::Motion;

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let groove = groove(s)?;
    apply(Op::Cut, &rod, &groove)
}

/// What the wheel passes through: the torus of radii 6 and 2 about (11.5, 0, 0), its axis
/// (0, cos h, −sin h) at the helix angle h = atan(2π·5.5 / 30), carried right-handed about the z
/// axis, rising 30 a turn, from a turn of −108° to one of +348°.
pub fn groove(s: &mut Scene) -> Built {
    let h = (std::f64::consts::TAU * 5.5 / 30.0).atan();
    let lean = rotation_x(-(FRAC_PI_2 + h));
    let ring = torus(s, 6.0, 2.0, 0.0)?;
    let wheel = placed(&ring, &|p| lean * p + Point3::new(11.5, 0.0, 0.0))?;
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: (-108f64).to_radians(),
        to: 348f64.to_radians(),
        rise: 30.0 / std::f64::consts::TAU,
    };
    swept_whole(&wheel, &screw, "groove")
}
