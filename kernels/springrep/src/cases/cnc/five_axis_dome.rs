//! A cylinder blank of radius 50 and height 45 machined into a dome of radius 40 by a five-axis
//! program of four cutters: roughing rings, 180 meridian and 15 polar finishing passes with a
//! ball-end mill held square to the dome, twelve spot faces and twelve drilled holes.
//!
//! springrep's sweep of a solid takes one motion, so each cutting move is swept on its own and the
//! blank cut by each in turn. Only the moves that reach the blank are built: every move the program
//! makes 70 or more from the origin, or at z = 50 with the axis upright, stays clear of it (its
//! farthest point is 67.3 out). A cutter slid along its own axis from there to where it cuts sweeps
//! only itself there and its shank carried on out along its axis, past 80 from the origin wherever
//! it reaches beyond the cutter itself; the roughing mill, 40 long, already spans the blank's
//! height above each level, so its plunge and rise cut nothing its ring does not. The spot faces
//! and holes are each the cutter with its side carried up its axis (a solid of revolution). The
//! finishing program is the same about the z axis from one meridian to the next and from one seat
//! to the next, so one meridian's turn and one seat's face and hole are swept and turned into
//! place.
//!
//! Workarounds, each exact: the sweep of the whole ball-end mill turned round the z axis is refused
//! from latitude 76° ("the 3 faces round the edge … do not pair off"), so its ball and its shank are
//! swept apart, the union of their sweeps being the mill's. From 85° the ball reaches across the z
//! axis, which springrep's sweep cannot turn; each point of the ball or shank beyond the plane
//! through the z axis square to the mill's lean has its mirror image in that plane in the tool
//! (nearer the axis of each, and for the shank more than 79 from the origin where the mirror runs
//! past its top), and a whole turn carries a point and its mirror image round the same circle, so
//! the tool's near half is swept instead. Each is swept a half turn at a time. The blank is cut by
//! the polar passes, from the pole down, before the meridians (the other ways its boolean fails).
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use springrep::boolean::{difference, intersection};
use springrep::math::{Frame, Point3, Vec3};
use springrep::primitive::{block, cylinder, sphere};
use springrep::profile::Profile;
use springrep::sweep::{Motion, solid};
use springrep::topo::Brep;

use crate::shared::cnc::Cutter;
use crate::shared::swept::{arc, deg, line, outline, revolved, turned, v3};
use crate::shared::{at, e};

/// The dome's outward normal at latitude `lat` and longitude `lon` (radians).
fn normal(lat: f64, lon: f64) -> Vec3 {
    v3(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin())
}

/// A straight cutter, `meridian` its half section from its tip, its tip at `near` along the normal
/// at latitude `lat` and longitude `lon`, and its axis along the normal.
fn square_to_dome(
    meridian: &Profile,
    lat: f64,
    lon: f64,
    near: f64,
    feature: &str,
) -> Result<Brep, String> {
    let n = normal(lat, lon);
    revolved(
        meridian,
        n * near,
        n,
        v3(lon.sin(), -lon.cos(), 0.0),
        feature,
    )
}

/// The ball-end mill of radius 4, 40 long, its tip at `40 n(lat, lon)`.
fn ball_end(lat: f64, lon: f64) -> Result<Brep, String> {
    let meridian = outline(vec![
        arc((0.0, 4.0), 4.0, -FRAC_PI_2, FRAC_PI_2, "ball"),
        line((4.0, 4.0), (4.0, 40.0), "side"),
        line((4.0, 40.0), (0.0, 40.0), "top"),
        line((0.0, 40.0), (0.0, 0.0), "axis"),
    ]);
    square_to_dome(&meridian, lat, lon, 40.0, "ball-end")
}

/// The whole turn about the z axis.
fn about_z() -> Motion {
    Motion::Turn {
        origin: Point3::ZERO,
        axis: Vec3::Z,
        from: 0.0,
        to: TAU,
    }
}

/// What the ball-end mill sweeps held square to the dome at latitude `lat` (degrees) and turned
/// once round the z axis: its ball's sweep and its shank's, each of the tool's near half from 85°.
fn round_the_pole(lat: u32) -> Result<Vec<Brep>, String> {
    let n = normal(deg(lat as f64), 0.0);
    let base = Frame::from_axis(n * 44.0, n).map_err(e)?;
    let mut ball = sphere(&base, 4.0, "ball").map_err(e)?;
    let mut shank = cylinder(&base, 4.0, 36.0, "shank").map_err(e)?;
    if lat >= 85 {
        let near = block(&at([0.0, -10.0, 0.0]), v3(20.0, 20.0, 100.0), "near").map_err(e)?;
        ball = intersection(&ball, &near).map_err(e)?;
        shank = intersection(&shank, &near).map_err(e)?;
    }
    let mut swept = Vec::new();
    for piece in [ball, shank] {
        for half in [0.0, 1.0] {
            let motion = Motion::Turn {
                origin: Point3::ZERO,
                axis: Vec3::Z,
                from: PI * half,
                to: PI * (half + 1.0),
            };
            swept.push(solid(&piece, &motion, "pole").map_err(e)?);
        }
    }
    Ok(swept)
}

pub fn build() -> Result<Brep, String> {
    let blank = cylinder(&at([0.0, 0.0, 0.0]), 50.0, 45.0, "blank").map_err(e)?;
    let mut cuts = Vec::new();

    // 1. Roughing: each ring a whole turn about the z axis at its level.
    let bull = Cutter::BullNose {
        radius: 8.0,
        corner: 2.0,
        length: 40.0,
    };
    for z in [41.0, 36.0, 31.0, 26.0, 21.0, 16.0, 11.0, 6.0] {
        let rho = (1600.0f64 - z * z).max(0.0).sqrt();
        let mut radius = rho + 9.0;
        while radius < 58.0 {
            let at_depth = bull.at(v3(radius, 0.0, z))?;
            cuts.push(solid(&at_depth, &about_z(), "rough").map_err(e)?);
            radius += 12.0;
        }
    }

    // 2. Finishing round the pole (cut from the pole down), the touch at the pole, and along the
    // meridians: the turn about the level line from latitude 3° to 75°.
    for lat in (75..90).rev() {
        cuts.extend(round_the_pole(lat)?);
    }
    cuts.push(ball_end(FRAC_PI_2, 0.0)?);
    let climb = Motion::Turn {
        origin: Point3::ZERO,
        axis: v3(0.0, -1.0, 0.0),
        from: 0.0,
        to: deg(72.0),
    };
    let meridian = solid(&ball_end(deg(3.0), 0.0)?, &climb, "meridian").map_err(e)?;
    for k in 0..180 {
        cuts.push(turned(&meridian, deg(2.0 * k as f64)));
    }

    // 3 and 4. The spot faces and holes, each its cutter carried in from 70 along the normal.
    let face = outline(vec![
        line((0.0, 0.0), (5.0, 0.0), "end"),
        line((5.0, 0.0), (5.0, 71.5), "side"),
        line((5.0, 71.5), (0.0, 71.5), "top"),
        line((0.0, 71.5), (0.0, 0.0), "axis"),
    ]);
    let drill = outline(vec![
        line((0.0, 0.0), (2.5, 2.5), "point"),
        line((2.5, 2.5), (2.5, 80.0), "side"),
        line((2.5, 80.0), (0.0, 80.0), "top"),
        line((0.0, 80.0), (0.0, 0.0), "axis"),
    ]);
    let seat = square_to_dome(&face, deg(40.0), 0.0, 38.5, "spot-face")?;
    let hole = square_to_dome(&drill, deg(40.0), 0.0, 30.0, "hole")?;
    for tool in [&seat, &hole] {
        for k in 0..12 {
            cuts.push(turned(tool, deg(15.0 + 30.0 * k as f64)));
        }
    }

    let mut part = blank;
    for (i, cut) in cuts.iter().enumerate() {
        part = difference(&part, cut).map_err(|why| format!("cut {i}: {}", e(why)))?;
    }
    Ok(part)
}
