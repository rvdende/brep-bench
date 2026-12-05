//! NIST's Complex Test Case 3, a sheet-metal bracket, modelled anew in kentron from the numbers
//! of NIST's drawing (read off the reference's STEP file while writing this, nothing read at run
//! time), as a CAD user builds sheet metal without a sheet-metal tool: each flat a prism of its
//! outline the sheet's thickness deep, each bend the annulus between its inside and outside
//! radii swept along the bend, all united, and the cut-outs cut.
//!
//! The sheet is 1.90754 thick (0.0751 in), bent to inside radii of 6.35, outside 8.25754.
//!
//! - The channel: its section in a plane x = const, drawn by the pen and extruded from x = −241.3
//!   to 0: the web on top (z = 76.2 to 78.10754, y = 58.08726 to 426.38726), bent down 90° at
//!   either side into a wall (y = 49.82972 to 51.73726 in front, 432.73726 to 434.6448 behind),
//!   each wall bent out 90° at its foot into a flange on the floor (z = 0 to 1.90754) running out
//!   to y = 0 in front and to y = 485.4448 behind.
//! - Bend reliefs: the walls' top corners, with their bends and the web beside them, cut away
//!   above z = 57.27954 within 8.89 of either end, out to where the side bends start
//!   (y = 59.98972 and 425.45508).
//! - The flanges on the floor: their outer corners chamfered 12.7, a notch from x = −184.15 to
//!   −57.15, 31.75 deep (its inside corners rounded to 6.35, and behind, the corners of its mouth
//!   too), and a hole of diameter 11.1252 19.05 in from either end.
//! - The web's holes: four of diameter 15.875 at x = −38.1, 44.45 apart; two slots 19.05 wide,
//!   88.9 long between their ends' centres; one hole of diameter 50.8 and one of 38.1.
//! - The side flanges, each bent up 90° off the web's ends (x = 0 and −241.3) from y = 59.98972 to
//!   425.45508. The left one is 44.45 high from the bend, its top corners chamfered 25.4. The
//!   right one's outline steps down to z = 100.96754 in the middle, by 45° cuts, its top corners
//!   rounded to 12.7; from its middle, a tab 127 wide is bent out 45° at z = 113.56594 and runs
//!   61.214 from the bend, its tip's corners rounded to 12.7, pierced by a hole of diameter 27.051
//!   and four of diameter 4.7625.
use crate::bench::{p, v};
use crate::shared::integration::{drill, plane, prism, slot};
use crate::Refusal;
use kentron::boolean;
use kentron::math::{Direction, Frame, Vector};
use kentron::primitives::Cuboid;
use kentron::sketch::Step;
use kentron::topology::{Model, Shape};

/// The sheet's thickness.
const T: f64 = 1.90754;
/// The bends' inside radius, and outside.
const INSIDE: f64 = 6.35;
const OUTSIDE: f64 = INSIDE + T;

/// The channel's section, in the plane x = 0 with u along y and v along z: the front flange's
/// underside from its edge, round the front foot's bend, up the wall, round the top bend, along
/// the web's underside and so on round, back along the top.
fn channel_section() -> Vec<Step> {
    use Step::{Arc, Start, To};
    let (front_foot, front_top) = (43.47972, 58.08726);
    let (back_top, back_foot) = (426.38726, 440.9948);
    let (foot, top) = (T + INSIDE, 76.2 - INSIDE);
    vec![
        Start(0.0, 0.0),
        To(front_foot, 0.0),
        Arc { radius: OUTSIDE, angle: 90.0 },
        To(front_foot + OUTSIDE, top),
        Arc { radius: -INSIDE, angle: 90.0 },
        To(back_top, 76.2),
        Arc { radius: -INSIDE, angle: 90.0 },
        To(back_top + INSIDE, foot),
        Arc { radius: OUTSIDE, angle: 90.0 },
        To(485.4448, 0.0),
        To(485.4448, T),
        To(back_foot, T),
        Arc { radius: -INSIDE, angle: 90.0 },
        To(back_foot - INSIDE, top),
        Arc { radius: OUTSIDE, angle: 90.0 },
        To(front_top, 76.2 + T),
        Arc { radius: OUTSIDE, angle: 90.0 },
        To(front_top - OUTSIDE, foot),
        Arc { radius: -INSIDE, angle: 90.0 },
        To(0.0, T),
    ]
}

/// The tools cutting a flange on the floor: its two outer corners chamfered 12.7, its notch and
/// its two holes, the flange's edge at y = `edge`, `out` the way out from the wall (±1).
fn floor_cuts(m: &mut Model, edge: f64, out: f64) -> kentron::Result<Vec<Shape>> {
    use Step::{Arc, Heading, Start, To};
    let floor = plane(p(0.0, 0.0, -1.0), Direction::X, Direction::Y);
    let depth = v(0.0, 0.0, T + 2.0);
    let y = |inward: f64| edge - out * inward;
    let mut cuts = Vec::new();
    for (corner, side) in [(0.0, 1.0), (-241.3, -1.0)] {
        let triangle = [Start(corner + side, y(13.7)), To(corner + side, y(-1.0)), To(corner - side * 13.7, y(-1.0))];
        cuts.push(prism(m, floor, &triangle, depth)?);
    }
    // The notch, 31.75 deep, its inside corners rounded; behind (out = +1), its mouth's too.
    let notch = if out < 0.0 {
        vec![Start(-57.15, y(-1.0)), To(-57.15, y(25.4)), Arc { radius: 6.35, angle: 90.0 }, To(-177.8, y(31.75)),
            Arc { radius: 6.35, angle: 90.0 }, To(-184.15, y(-1.0))]
    } else {
        vec![Start(-50.8, y(-1.0)), To(-50.8, edge), Heading(180.0), Arc { radius: 6.35, angle: 90.0 }, To(-57.15, y(25.4)),
            Arc { radius: -6.35, angle: 90.0 }, To(-177.8, y(31.75)), Arc { radius: -6.35, angle: 90.0 },
            To(-184.15, y(6.35)), Arc { radius: 6.35, angle: 90.0 }, To(-190.5, y(-1.0))]
    };
    cuts.push(prism(m, floor, &notch, depth)?);
    for x in [-19.05, -222.25] {
        cuts.push(drill(m, p(x, y(19.05), 0.0), Direction::Z, 5.5626, 2.0)?);
    }
    Ok(cuts)
}

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    use Step::{Arc, Heading, Start, To};
    let (near, far) = (59.98972, 425.45508); // the side bends' ends
    let length = far - near;

    // The channel, its reliefs, the floor flanges' cut-outs and the web's holes.
    let section = plane(p(-241.3, 0.0, 0.0), Direction::Y, Direction::Z);
    let channel = prism(m, section, &channel_section(), v(241.3, 0.0, 0.0))?;
    let mut cuts = Vec::new();
    for (x0, x1) in [(-250.0, -232.41), (-8.89, 10.0)] {
        for (y0, y1) in [(40.0, near), (far, 445.0)] {
            cuts.push(Cuboid::from_corners(p(x0, y0, 57.27954), p(x1, y1, 90.0)).build(m)?);
        }
    }
    cuts.extend(floor_cuts(m, 0.0, -1.0)?);
    cuts.extend(floor_cuts(m, 485.4448, 1.0)?);
    let (web, up) = (77.0, Direction::Z);
    for y in [96.774, 141.224, 185.674, 230.124] {
        cuts.push(drill(m, p(-38.1, y, web), up, 7.9375, 3.0)?);
    }
    for x in [-190.0174, -126.5174] {
        cuts.push(slot(m, x, 122.0724, 210.9724, 9.525, 74.0, 80.0)?);
    }
    cuts.push(drill(m, p(-151.9174, 356.9208, web), up, 25.4, 3.0)?);
    cuts.push(drill(m, p(-63.0174, 331.5208, web), up, 19.05, 3.0)?);
    let cuts = boolean::union_all(m, &cuts)?;
    let channel = boolean::difference(m, channel, cuts)?;

    // The side bends, up off the web's ends: their sections in the plane y = `near` (u along x,
    // v along z), swept to `far`.
    let xz = plane(p(0.0, near, 0.0), Direction::X, Direction::Z);
    let up_to = 76.2 + T + INSIDE;
    let right_bend = [Start(0.0, 76.2), To(0.0, 76.2 + T), Heading(0.0), Arc { radius: INSIDE, angle: 90.0 }, To(OUTSIDE, up_to),
        Heading(-90.0), Arc { radius: -OUTSIDE, angle: 90.0 }];
    let left_bend = [Start(-241.3, 76.2), To(-241.3, 76.2 + T), Heading(180.0), Arc { radius: -INSIDE, angle: 90.0 },
        To(-241.3 - OUTSIDE, up_to), Heading(-90.0), Arc { radius: OUTSIDE, angle: 90.0 }];
    let along = v(0.0, length, 0.0);
    let right_bend = prism(m, xz, &right_bend, along)?;
    let left_bend = prism(m, xz, &left_bend, along)?;

    // The side flanges: their outlines in the plane x = const (u along y, v along z), the sheet
    // deep.
    let left = [Start(near, up_to), To(near, 103.50754), To(near + 25.4, 128.90754), To(far - 25.4, 128.90754), To(far, 103.50754),
        To(far, up_to)];
    let left = prism(m, plane(p(-241.3 - OUTSIDE, 0.0, 0.0), Direction::Y, Direction::Z), &left, v(T, 0.0, 0.0))?;
    let (tab0, tab1, tab_root) = (181.12486, 308.12486, 113.56594);
    let (low, high) = (100.96754, 116.20754);
    let right = [Start(near, up_to), To(near, high - 12.7), Arc { radius: -12.7, angle: 90.0 }, To(102.38486, high),
        To(102.38486 + high - low, low), To(tab0, low), To(tab0, tab_root), To(tab1, tab_root), To(tab1, low),
        To(371.62486, low), To(371.62486 + high - low, high), To(far - 12.7, high), Arc { radius: -12.7, angle: 90.0 },
        To(far, up_to)];
    let right = prism(m, plane(p(INSIDE, 0.0, 0.0), Direction::Y, Direction::Z), &right, v(T, 0.0, 0.0))?;

    // The tab's bend, 45° out off the right flange's top at z = `tab_root`, and the tab.
    let (s, c) = (45f64.to_radians().sin(), 45f64.to_radians().cos());
    let axis_x = INSIDE + T + INSIDE;
    let tab_bend = [Start(INSIDE, tab_root), To(INSIDE + T, tab_root), Heading(90.0), Arc { radius: -INSIDE, angle: 45.0 },
        To(axis_x - OUTSIDE * c, tab_root + OUTSIDE * s), Heading(225.0), Arc { radius: OUTSIDE, angle: 45.0 }];
    let tab_bend = prism(m, plane(p(0.0, tab0, 0.0), Direction::X, Direction::Z), &tab_bend, v(0.0, tab1 - tab0, 0.0))?;
    // The tab on its inside face (u along it, v along y), from the bend's end.
    let along_tab = Direction::new(c, 0.0, s);
    let normal = Direction::new(-c, 0.0, s);
    let root = p(axis_x - INSIDE * c, tab0, tab_root + INSIDE * s);
    let tab_plane = Frame::new(root, normal, along_tab);
    let (reach, width) = (61.214, tab1 - tab0);
    let outline = [Start(0.0, 0.0), To(reach - 12.7, 0.0), Arc { radius: 12.7, angle: 90.0 }, To(reach, width - 12.7),
        Arc { radius: 12.7, angle: 90.0 }, To(0.0, width)];
    let tab = prism(m, tab_plane, &outline, Vector::from(normal) * T)?;
    let at = |u: f64, w: f64| root + Vector::from(along_tab) * u + v(0.0, w, 0.0);
    let mut holes = vec![drill(m, at(30.734, width / 2.0), normal, 13.5255, 3.0)?];
    for u in [16.764, 48.514] {
        for w in [44.45, 82.55] {
            holes.push(drill(m, at(u, w), normal, 2.38125, 3.0)?);
        }
    }
    let holes = boolean::union_all(m, &holes)?;
    let tab = boolean::difference(m, tab, holes)?;

    Ok(boolean::union_all(m, &[channel, right_bend, left_bend, left, right, tab_bend, tab])?)
}
