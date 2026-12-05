//! A plate with a groove milled round a six-lobed flower by a bull-nose mill, at three depths. The
//! second of the machining cases (`cnc/`): the path is all arcs, convex and concave, and the mill's
//! rounded corner sweeps tori round them.
use crate::misc::*;
use crate::prelude::*;
use crate::scene::Piece;
use crate::sweeps::kernel;
use workpiece_shape::moved::cut_in_turn;

/// The lap round the flower at the tip's height, from (102, 60) anticlockwise.
fn lap(program: &mut Program) {
    let d = (2500.0 - 1200.0 * 3.0_f64.sqrt()).sqrt();
    let around = |r: f64, degrees: f64| {
        let a = degrees.to_radians();
        [60.0 + r * libm::cos(a), 60.0 + r * libm::sin(a)]
    };
    let lobe = |k: usize| around(30.0, 60.0 * k as f64);
    let valley = |k: usize| around(40.0, 60.0 * k as f64 + 30.0);
    // How far round a circle from the way to `a` to the way to `b`, the way `sign` says.
    let turn = |c: [f64; 2], from: [f64; 2], to: [f64; 2], sign: f64| {
        (sign * (heading(c, to) - heading(c, from))).rem_euclid(std::f64::consts::TAU) * sign
    };
    let mut from = [102.0, 60.0];
    for k in 0..6 {
        let (l, v, next) = (lobe(k), valley(k), lobe((k + 1) % 6));
        // Each lobe anticlockwise to its valley, where the two touch (d apart, 12 and d − 12
        // across), and the valley clockwise to the next lobe.
        let touch = |a: [f64; 2], b: [f64; 2]| {
            let w = 12.0 / d;
            [a[0] + (b[0] - a[0]) * w, a[1] + (b[1] - a[1]) * w]
        };
        let (first, second) = (touch(l, v), touch(next, v));
        program.arc(l[0], l[1], turn(l, from, first, 1.0));
        program.arc(v[0], v[1], turn(v, first, second, -1.0));
        from = second;
    }
    let l = lobe(0);
    program.arc(l[0], l[1], turn(l, from, [102.0, 60.0], 1.0));
}

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [0.0, 0.0, -16.0], [120.0, 120.0, 0.0])?;
    // The mill about its upright axis, its tip where the program starts: its flat end of radius
    // 2.5, the quarter torus of tube 1.5 round to its side of radius 4, 25 up from its tip.
    let mill = setup(s.outlined(
        [102.0, 60.0, 5.0],
        upright(),
        [0.0, 0.0],
        &[
            (Piece::Line, [2.5, 0.0]),
            (
                Piece::Arc {
                    center: [2.5, 1.5],
                    clockwise: false,
                },
                [4.0, 1.5],
            ),
            (Piece::Line, [4.0, 25.0]),
            (Piece::Line, [0.0, 25.0]),
            (Piece::Line, [0.0, 0.0]),
        ],
    ))?;
    let mut program = Program::from(102.0, 60.0, 5.0);
    for z in [-4.0, -8.0, -10.0] {
        program.to(102.0, 60.0, z);
        lap(&mut program);
    }
    program.to(102.0, 60.0, 5.0);
    kernel(cut_in_turn(&plate, &mill, program.moves(), "mill"))
}
