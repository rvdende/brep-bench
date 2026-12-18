//! The spiroid's tapered worm thread between x = 30 and x = 40 on the line through (0, 30, 6)
//! along x, and everything it passes through as it turns once about that line while the gear's
//! frame turns a thirtieth as far about z the other way.
//!
//! The thread is the spiroid case's own (`tapered_thread`); the solid is cadrs's sweep of a
//! solid under the two turns at once (`Kernel::sweep_solid` with a rigid motion of two steps).
use super::spiroid_face_gear_hobbed_by_its_worm::tapered_thread;
use crate::bench::{p3, v3};
use crate::shared::swept::z_axis;
use crate::Refusal;
use cadrs_kernel::{Axis, BodyId, DefaultKernel, Kernel, RigidStep, SolidMotion};
use std::f64::consts::TAU;

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let at = p3(0.0, 30.0, 6.0);
    let thread = tapered_thread(k, at, 30.0, 40.0)?;
    let motion = SolidMotion::Rigid {
        steps: vec![
            RigidStep::Turn { axis: Axis::new(at, v3(1.0, 0.0, 0.0)), from: 0.0, to: TAU },
            RigidStep::Turn { axis: z_axis(), from: 0.0, to: -TAU / 30.0 },
        ],
    };
    Ok(k.sweep_solid(thread, &motion)?.first()?)
}
