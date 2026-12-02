//! A rod, the cylinder of radius 5 about z from z = 0 to 20, with a square thread cut along it by
//! the bar 4 ≤ x ≤ 12, −8 ≤ y ≤ 8, −1 ≤ z ≤ 1 screwed about z — right-handed, rising 6 a turn —
//! from a turn of −90° to 1350°.
//!
//! Built by the kernel's closed sweep (`swept::sweep`), cut from the rod by the Boolean: it takes
//! the bar (its edges run along the screw's axis or square to it) over all four turns, as it does
//! stopped after two (`square-bar-screwed-partway-up-rod`).
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::geom::tolerance;
use cad_kernel::swept::sweep;
use cad_kernel::topo::Brep;
use cad_kernel::trajectory::{Screw, Trajectory};

const ROD_RADIUS: f64 = 5.;
const ROD_LENGTH: f64 = 20.;
const LEAD: f64 = 6.;
const ROLL: [f64; 2] = [-90f64.to_radians(), 1350f64.to_radians()];

pub fn build() -> Result<Brep, String> {
    let up = [0., 0., 1.];
    let rod = prism(&disc([0., 0., 0.], up, ROD_RADIUS), 0., ROD_LENGTH)?;
    let bar = block([4., -8., -1.], [12., 8., 1.])?;
    // the screw about z: a radian a radian of the roll, rising the lead a turn
    let path = Trajectory::Twist(Screw {
        origin: [0., 0., 0.], axis: up, ratio: 1., advance: LEAD,
    });
    // the kernel's swept solid alone (`swept::sweep`), then cut from the rod by the Boolean: the
    // bar's edges along the axis and square to it, screwed into cylinders and helicoidal sheets (a
    // box's flat faces mesh exactly, at any bar)
    let size = rod.size().max(bar.size());
    let tol = tolerance(size);
    let swept = sweep(&bar, &path, ROLL, tol)
        .map_err(|why| format!("the bar's sweep not built: {why:?}"))?;
    Ok(combined(&rod, &swept, Op::Cut, tol)?)
}
