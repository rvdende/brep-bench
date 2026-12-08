//! A face gear's 30 teeth cut from the ring between radii 40 and 52 (z from −6 to 2) by a worm
//! thread on the line through (0, 30, 10) along x, turning in mesh.
//!
//! The ring is the disc of radius 52 less that of radius 40. The thread is the trapezoid of its
//! section by the half-plane through the worm's axis toward +y (π wide at radius 10, from radius
//! 7.5 to 12.5, its sides 20° from square to the axis), screwed about the axis at a lead of 2π
//! (`sweep::helix`) far enough to cover x = 0..52, and cut there.
//!
//! A whole turn of the worm carries the thread onto itself, so the worm at t + 2π stands as it did
//! at t, turned on by −2π/30 about the z axis: what it passes through over thirty turns is what it
//! passes through over one (springrep's sweep of a solid, `sweep::solid`, under the turn about the
//! worm's axis carried by the turn about the z axis) turned by each thirtieth of a turn about the
//! z axis. Each of those is cut from the ring in turn.
use std::f64::consts::{PI, TAU};

use springrep::boolean::{difference, intersection};
use springrep::math::{Frame, Point3, Vec3};
use springrep::primitive::cylinder;
use springrep::sweep::{Helix, Motion, helix, solid};
use springrep::topo::Brep;

use crate::shared::e;
use crate::shared::swept::{boxed, polygon, turned, v3};

pub fn build() -> Result<Brep, String> {
    let axis = v3(0.0, 30.0, 10.0);
    let base = crate::shared::at([0.0, 0.0, -6.0]);
    let outer = cylinder(&base, 52.0, 8.0, "rim").map_err(e)?;
    let inner = cylinder(&base, 40.0, 8.0, "bore").map_err(e)?;
    let ring = difference(&outer, &inner).map_err(e)?;
    let thread = thread(axis, 0.0, 52.0)?;
    // Turned by t about the worm's axis, then by −t/30 about the z axis, t from 0 to 2π.
    let motion = Motion::Then(
        Box::new(Motion::Turn {
            origin: axis,
            axis: Vec3::X,
            from: 0.0,
            to: TAU,
        }),
        Box::new(Motion::Turn {
            origin: Point3::ZERO,
            axis: Vec3::Z,
            from: 0.0,
            to: -TAU / 30.0,
        }),
    );
    let once = solid(&thread, &motion, "hob").map_err(e)?;
    let mut gear = ring;
    for k in 0..30 {
        let cut = turned(&once, -TAU * f64::from(k) / 30.0);
        gear = difference(&gear, &cut).map_err(e)?;
    }
    Ok(gear)
}

/// The single-start right-hand thread of lead 2π about the line through `axis` along x, from x =
/// `x0` to `x1`: its section by the half-plane toward +y is a row of trapezoids centred on the
/// multiples of 2π, each π wide at radius 10, from radius 7.5 to 12.5, sides 20° from square to
/// the axis.
fn thread(axis: Vec3, x0: f64, x1: f64) -> Result<Brep, String> {
    let lean = 20f64.to_radians().tan();
    let (root, tip) = (PI / 2.0 + 2.5 * lean, PI / 2.0 - 2.5 * lean);
    // The first trapezoid centred on a multiple of 2π wholly short of x0, the screw on to one
    // wholly past x1.
    let first = ((x0 - root) / TAU).floor() * TAU;
    let last = ((x1 + root) / TAU).ceil() * TAU;
    // Sketch x along the axis, y out toward +y.
    let sketch = Frame::new(axis, Vec3::Z, Vec3::X).map_err(e)?;
    let section = polygon(
        &[
            (first - root, 7.5),
            (first + root, 7.5),
            (first + tip, 12.5),
            (first - tip, 12.5),
        ],
        "thread",
    );
    let screw = Helix {
        origin: axis,
        axis: Vec3::X,
        rise: 1.0,
        sign: 1.0,
    };
    let long = helix(&section, &sketch, &screw, last - first, "thread").map_err(e)?;
    let (y, z) = (axis.y, axis.z);
    let slab = boxed([x0, y - 13.0, z - 13.0], [x1, y + 13.0, z + 13.0], "ends")?;
    intersection(&long, &slab).map_err(e)
}
