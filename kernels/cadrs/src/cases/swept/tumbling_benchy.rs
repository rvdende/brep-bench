//! The solid #3DBenchy (`integration/benchy`'s boat) fills as it rolls a turn about x, pitches
//! half a turn about y and yaws a quarter turn about z, each through o = (0, 0, 15), while o is
//! carried along the cubic Bézier curve (0, 0, 15), (80, 0, 15), (120, 80, 75), (200, 80, 75).
//!
//! The boat is built as `integration/benchy` builds it. cadrs's `Kernel::sweep_solid` with the
//! rigid motion of the three turns and the slide along the curve (`RigidStep::Glide`) gives what
//! it fills: for a body and a motion of this kind not exactly but as a mesh made solid, the
//! level set of the least distance from the boat over the motion on a grid of a hundredth of
//! the sweep's reach.
use crate::bench::{p3, v3};
use crate::Refusal;
use cadrs_kernel::{Axis, BodyId, DefaultKernel, Kernel, RigidStep, SolidMotion};
use std::f64::consts::PI;

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let boat = crate::cases::integration::benchy::assemble(k)?;
    let o = p3(0.0, 0.0, 15.0);
    let turn = |x: f64, y: f64, z: f64, to: f64| RigidStep::Turn { axis: Axis::new(o, v3(x, y, z)), from: 0.0, to };
    let motion = SolidMotion::Rigid {
        steps: vec![
            turn(1.0, 0.0, 0.0, 2.0 * PI),
            turn(0.0, 1.0, 0.0, PI),
            turn(0.0, 0.0, 1.0, PI / 2.0),
            RigidStep::Glide { poles: [v3(0.0, 0.0, 0.0), v3(80.0, 0.0, 0.0), v3(120.0, 80.0, 60.0), v3(200.0, 80.0, 60.0)] },
        ],
    };
    let swept = k.sweep_solid(boat, &motion)?;
    swept.bodies.first().copied().ok_or_else(|| Refusal::from("the sweep made no body"))
}
