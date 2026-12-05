//! A plate with a groove milled round a cross, as a CNC program cuts it: a flat end mill taken
//! round the cross's outline at three depths, each lap a little deeper than the last. The first and
//! easiest of the machining cases (`cnc/`), which grow to a five-axis program of hundreds of
//! passes; each takes the plate less **everything its cutters pass through**.
use crate::misc::*;
use crate::prelude::*;
use crate::sweeps::kernel;
use workpiece_shape::moved::cut_in_turn;

/// The lap round the rounded cross at the tip's height, from (60, 10) along +x.
fn lap(program: &mut Program) {
    let corners = [
        [45.0, 10.0],
        [75.0, 10.0],
        [75.0, 30.0],
        [100.0, 30.0],
        [100.0, 60.0],
        [75.0, 60.0],
        [75.0, 80.0],
        [45.0, 80.0],
        [45.0, 60.0],
        [20.0, 60.0],
        [20.0, 30.0],
        [45.0, 30.0],
    ];
    for k in 1..=12 {
        let (before, at, after) = (corners[k - 1], corners[k % 12], corners[(k + 1) % 12]);
        let (a, b) = (heading(before, at), heading(at, after));
        let (din, dout) = ([libm::cos(a), libm::sin(a)], [libm::cos(b), libm::sin(b)]);
        // The quarter circle of radius 6 tangent to both sides.
        program.line(at[0] - 6.0 * din[0], at[1] - 6.0 * din[1]);
        let turn = (b - a + 3.0 * std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
            - std::f64::consts::PI;
        program.arc(
            at[0] - 6.0 * din[0] + 6.0 * dout[0],
            at[1] - 6.0 * din[1] + 6.0 * dout[1],
            turn,
        );
    }
    program.line(60.0, 10.0);
}

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [0.0, 0.0, -15.0], [120.0, 90.0, 0.0])?;
    // The mill, radius 3 and 20 long, its tip where the program starts.
    let mill = rod(s, 2, [60.0, 10.0], 5.0, 25.0, 3.0, 0.0)?;
    let mut program = Program::from(60.0, 10.0, 5.0);
    for z in [-3.0, -6.0, -9.0] {
        program.to(60.0, 10.0, z);
        lap(&mut program);
    }
    program.to(60.0, 10.0, 5.0);
    kernel(cut_in_turn(&plate, &mill, program.moves(), "mill"))
}
