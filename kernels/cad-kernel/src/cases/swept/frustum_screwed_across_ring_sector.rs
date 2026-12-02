//! A ring sector (radii 8 to 12 about z, z from −1 to 1, polar angle 0° to 60°) with a helical
//! groove milled through it by a frustum about the vertical line through (10, 0), radius 0.4 at
//! z = −0.6 widening to 1 at z = 1.4, screwed about z — right-handed, rising 2 a turn — from a turn
//! of −140° to +140°.
//!
//! Built by the kernel's swept solid alone (`swept::sweep`), then cut from the sector by the
//! Boolean. Until cad-kernel 0.29.1 it was refused as built wrong (`Unbuilt::Wrong`,
//! its own judge): the sector's end through the axis at polar angle 0 cuts each groove wall — the
//! patch a contact ruling of the frustum, turned a hundredth of a radian off the plane through both
//! axes, screws into — beside that cut's pole, a ten-thousandth of its parameter wide on the patch,
//! and the Boolean read the cut as far from both faces by samples that missed it (and at the other
//! end as shorter than the tolerance by a speed read nought), leaving the walls uncut there.
use crate::sketch::polygon;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{cone, revolve};
use cad_kernel::geom::tolerance;
use cad_kernel::swept::sweep;
use cad_kernel::topo::Brep;
use cad_kernel::trajectory::{Screw, Trajectory};

const SECTOR: f64 = 60f64.to_radians();
const LEAD: f64 = 2.;
const ROLL: [f64; 2] = [-140f64.to_radians(), 140f64.to_radians()];

/// The ring sector about z: radii 8 to 12, heights −1 to 1, polar angles 0° to 60° — its section in
/// the half-plane y = 0, x > 0 turned right-handed about z.
fn sector() -> Result<Brep, String> {
    let section = polygon(&[[8., 0., -1.], [12., 0., -1.], [12., 0., 1.], [8., 0., 1.]]);
    revolve(&section, [0., 0., 0.], [0., 0., 1.], SECTOR)
}

pub fn build() -> Result<Brep, String> {
    let up = [0., 0., 1.];
    let cutter = cone([10., 0., -0.6], up, 0.4, 1., 2.)?;
    // the screw about z: a radian a radian of the roll, rising the lead a turn
    let path = Trajectory::Twist(Screw {
        origin: [0., 0., 0.], axis: up, ratio: 1., advance: LEAD,
    });
    // the kernel's swept solid alone (`swept::sweep`), then cut from the sector by the Boolean: a
    // cone about an axis along the screw's, touching along the two rulings where its normal is
    // square to the screw's velocity, its rims' discs screwed into ramps
    let blank = sector()?;
    let size = blank.size().max(cutter.size());
    let tol = tolerance(size);
    let swept = sweep(&cutter, &path, ROLL, tol)
        .map_err(|why| format!("the cutter's sweep not built: {why:?}"))?;
    Ok(combined(&blank, &swept, Op::Cut, tol)?)
}
