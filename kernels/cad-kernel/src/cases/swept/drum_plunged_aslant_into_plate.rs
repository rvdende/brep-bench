//! A plate, the box (0, −5, 0)–(20, 5, 4), with a pocket cut into its underside by a drum — the
//! cylinder of radius 2 about the line y = 0, z = −5 from x = 6 to 14, its ends flat — slid without
//! turning by 8 along (0.3, 0, √(1 − 0.3²)), stopping inside the plate.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::geom::{tolerance, V};
use cad_kernel::swept::sweep;
use cad_kernel::topo::Brep;
use cad_kernel::trajectory::{Screw, Trajectory};
use std::f64::consts::TAU;

const PLATE_LO: V = [0., -5., 0.];
const PLATE_HI: V = [20., 5., 4.];
/// The middle of the drum's near end, its radius and its length along x.
const END: V = [6., 0., -5.];
const RADIUS: f64 = 2.;
const LENGTH: f64 = 8.;
/// The push's lean toward +x from straight up (its direction's x), and its length.
const LEAN: f64 = 0.3;
const PUSH: f64 = 8.;

pub fn build() -> Result<Brep, String> {
    let plate = block(PLATE_LO, PLATE_HI)?;
    let drum = prism(&disc(END, [1., 0., 0.], RADIUS), 0., LENGTH)?;
    // the slide: a screw that does not turn, advancing its whole length over a roll of τ
    let along = [LEAN, 0., (1. - LEAN * LEAN).sqrt()];
    let path = Trajectory::Twist(Screw { origin: END, axis: along, ratio: 0., advance: PUSH });
    // the kernel's closed swept solid alone (`swept::sweep`), then cut from the plate by the
    // Boolean: the side's rulings at y = ±2 swept into the planes tangent along them, each rim,
    // leaning to the push, into an oblique cylinder, the drum at its last pose ending the pocket
    let size = plate.size().max(drum.size());
    let tol = tolerance(size);
    let swept = sweep(&drum, &path, [0., TAU], tol)
        .map_err(|why| format!("the drum's sweep not built: {why:?}"))?;
    Ok(combined(&plate, &swept, Op::Cut, tol)?)
}
