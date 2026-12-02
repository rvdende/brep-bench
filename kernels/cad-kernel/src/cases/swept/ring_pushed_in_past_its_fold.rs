//! A block, the box (−8, −8, −8)–(8, 8, 0), with a hole bored into its top by a ring — the torus
//! centred at (0, 0, 4) about (sin 65°, 0, cos 65°), of radii 3 and 1 — slid straight down 8
//! without turning, stopping wholly inside the block. The ring leans 65° from upright,
//! past tan² β = (R − r)/r, so its inner outline folds.
//!
//! Leaning past tan² β = (R − r)/r the apparent contour of the ring's inner contact cusps, and the
//! sheet it sweeps doubles back on itself. The kernel's closed sweep refused that by name
//! (`Unbuilt::Folded`) until 0.14.0, which takes a folded sheet the contact's road, as it does a
//! curved one: its trim keeps of each folded sheet what bounds the sweep.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::torus;
use cad_kernel::geom::{tolerance, V};
use cad_kernel::swept::sweep;
use cad_kernel::topo::Brep;
use cad_kernel::trajectory::{Screw, Trajectory};
use std::f64::consts::TAU;

const CENTRE: V = [0., 0., 4.];
const LEAN: f64 = 65f64.to_radians();
const MAJOR: f64 = 3.;
const MINOR: f64 = 1.;
const PUSH: f64 = 8.;

pub fn build() -> Result<Brep, String> {
    let stock = block([-8., -8., -8.], [8., 8., 0.])?;
    let ring = torus(CENTRE, [LEAN.sin(), 0., LEAN.cos()], MAJOR, MINOR)?;
    // the push down: a screw that does not turn, advancing its whole length over a roll of τ
    let path = Trajectory::Twist(Screw {
        origin: CENTRE, axis: [0., 0., -1.], ratio: 0., advance: PUSH,
    });
    // the kernel's swept solid alone (`swept::sweep`), then cut from the block by the Boolean: a
    // whole ring slid at a lean to its axis, each of its two contacts swept along the push into the
    // cylinder over its apparent contour
    let size = stock.size().max(ring.size());
    let tol = tolerance(size);
    let swept = sweep(&ring, &path, [0., TAU], tol)
        .map_err(|why| format!("the ring's sweep not built: {why:?}"))?;
    Ok(combined(&stock, &swept, Op::Cut, tol)?)
}
