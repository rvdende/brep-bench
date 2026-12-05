//! A plate machined by a 2.5-axis program of three tools: a pocket round a round island, cleared at
//! three depths by raster passes and finished round its walls at each; a bore in the island's top;
//! and four holes drilled in the plate's corners. The third of the machining cases (`cnc/`), its
//! program nearly 400 moves, most of them in the air between cuts, as a real program's are.
use crate::misc::*;
use crate::prelude::*;
use crate::sweeps::kernel;
use std::f64::consts::TAU;
use workpiece_shape::moved::cut_in_turn;

/// Above the plate, where the tip moves between cuts.
const CLEAR: f64 = 5.0;

/// From where the tip is, at `CLEAR`, to above (`x`, `y`), and down to `z`.
fn down_at(program: &mut Program, x: f64, y: f64, z: f64) {
    program.to(x, y, CLEAR);
    program.to(x, y, z);
}

/// Back up to `CLEAR`.
fn up(program: &mut Program) {
    let at = program.at;
    program.to(at.x, at.y, CLEAR);
}

/// The pocket's program for the flat end mill of radius 5, from above its first pass.
fn pocket() -> Program {
    let mut program = Program::from(32.0 - 13.0_f64.sqrt(), 26.0, CLEAR);
    for z in [-4.0, -8.0, -12.0] {
        // The raster passes over D, each interval left to right.
        for k in 0..15 {
            let y = 26.0 + 4.0 * f64::from(k);
            // The wall path's ends on the line: at its rounded corners below 32 and above 78.
            let corner = (32.0 - y).max(y - 78.0).max(0.0);
            let reach = 7.0 - (49.0 - corner * corner).sqrt();
            let (left, right) = (25.0 + reach, 135.0 - reach);
            let mut runs = vec![(left, right)];
            if (y - 55.0).abs() < 20.0 {
                let half = (400.0 - (y - 55.0) * (y - 55.0)).sqrt();
                runs = vec![(left, 60.0 - half), (60.0 + half, right)];
            }
            for (a, b) in runs {
                down_at(&mut program, a, y, z);
                program.line(b, y);
                up(&mut program);
            }
        }
        // The wall: once round the wall path anticlockwise, from (80, 25).
        down_at(&mut program, 80.0, 25.0, z);
        for (corner, (cx, cy)) in [
            ([135.0 - 7.0, 25.0], (128.0, 32.0)),
            ([135.0, 85.0 - 7.0], (128.0, 78.0)),
            ([25.0 + 7.0, 85.0], (32.0, 78.0)),
            ([25.0, 25.0 + 7.0], (32.0, 32.0)),
        ] {
            program.line(corner[0], corner[1]);
            program.arc(cx, cy, FRAC_PI_2);
        }
        program.line(80.0, 25.0);
        up(&mut program);
        // The island: once round the island path clockwise, from (80, 55).
        down_at(&mut program, 80.0, 55.0, z);
        program.arc(60.0, 55.0, -TAU);
        up(&mut program);
    }
    program
}

/// The bore's program for the flat end mill of radius 3, from above the island's middle.
fn bore() -> Program {
    let mut program = Program::from(60.0, 55.0, CLEAR);
    for z in [-3.0, -6.0] {
        program.to(60.0, 55.0, z);
        program.line(66.0, 55.0);
        program.arc(60.0, 55.0, TAU);
        program.line(60.0, 55.0);
    }
    up(&mut program);
    program
}

/// The holes' program for the drill, pecking at each corner, from above the first.
fn holes() -> Program {
    let mut program = Program::from(8.0, 8.0, CLEAR);
    for (x, y) in [(8.0, 8.0), (152.0, 8.0), (152.0, 102.0), (8.0, 102.0)] {
        program.to(x, y, CLEAR);
        for (down, back) in [(-5.0, 2.0), (-10.0, 2.0), (-14.0, CLEAR)] {
            program.to(x, y, down);
            program.to(x, y, back);
        }
    }
    program
}

pub fn build(s: &mut Scene) -> Built {
    let mut plate = block(s, [0.0, 0.0, -20.0], [160.0, 110.0, 0.0])?;
    // Each tool upright, 30 long from its tip, its tip where its program starts.
    let (pocket, bore, holes) = (pocket(), bore(), holes());
    let at = |p: &Program| [p.start.x, p.start.y];
    let mill = rod(s, 2, at(&pocket), CLEAR, CLEAR + 30.0, 5.0, 0.0)?;
    plate = kernel(cut_in_turn(&plate, &mill, pocket.moves(), "pocket"))?;
    let small = rod(s, 2, at(&bore), CLEAR, CLEAR + 30.0, 3.0, 0.0)?;
    plate = kernel(cut_in_turn(&plate, &small, bore.moves(), "bore"))?;
    // The drill: a cone of 90° from its tip up to its side of radius 4, 4 above it.
    let drill = setup(s.turned(
        [holes.start.x, holes.start.y, CLEAR],
        upright(),
        &[[0.0, 0.0], [4.0, 4.0], [4.0, 30.0], [0.0, 30.0]],
        None,
        None,
    ))?;
    kernel(cut_in_turn(&plate, &drill, holes.moves(), "holes"))
}
