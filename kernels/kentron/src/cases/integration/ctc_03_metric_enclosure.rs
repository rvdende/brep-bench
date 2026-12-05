//! The metric re-authoring of NIST's Complex Test Case 3, a sheet-metal enclosure, modelled anew
//! in kentron from the reference's numbers (read off its STEP file while writing this, nothing
//! read at run time), built as `integration/nist-ctc-03` is: each flat a prism of its outline the
//! sheet's thickness deep, each bend the annulus between its inside and outside radii swept along
//! the bend, all united, and the cut-outs cut.
//!
//! The sheet is 2 thick, bent to inside radii of 6, outside 8.
//!
//! - The channel: its section in a plane x = const, drawn by the pen and extruded from x = −241.3
//!   to −1.3: the deck on top (z = 76.2 to 78.2, y = 58.08726 to 428.08726), bent down 90° at
//!   either side into a wall (y = 50.08726 to 52.08726 in front, 434.08726 to 436.08726 behind),
//!   each wall bent out 90° at its foot into a flange on the floor (z = 0.2 to 2.2) running out to
//!   y = 0.08726 in front and to y = 486.08726 behind.
//! - Bend reliefs: the walls' top corners, with their bends, cut away above z = 57.7 within 9 of
//!   either end.
//! - The flanges on the floor: their outer corners chamfered 12.5, a notch from x = −184.3 to
//!   −58.3, 32 deep, and a hole of diameter 11 at x = −21.3 and −221.3, 19 in from the edge. The
//!   notch's inside corners are arcs of radius 6 from the end of each side, 7 short of the
//!   notch's bottom, to 6 along it: arcs through those two points, not tangent to the sides.
//!   In front the corners of its mouth are rounded to 6 as well.
//! - The deck's openings: four holes of diameter 16 at x = −39.3, 45 apart; two slots 20 wide,
//!   90 long between their ends' centres; holes of diameter 51 and 38.
//! - The side flanges, each bent up 90° off the deck's ends (x = −1.3 and −241.3) along its whole
//!   length. The left one rises to z = 129.2, its top corners chamfered 25. The right one's
//!   outline steps down to z = 101.2 in the middle, by 45° cuts, its top corners rounded to 12.5;
//!   from its middle, a tab 125 wide is bent out 45° at z = 113.2 and runs 61.5 from the bend,
//!   its tip's corners rounded to 12.5, pierced by a hole of diameter 27 and four of diameter 5.
use crate::bench::{p, v};
use crate::shared::integration::{arc_to, drill, plane, prism, slot};
use crate::Refusal;
use kentron::boolean;
use kentron::math::{Direction, Frame, Vector};
use kentron::primitives::Cuboid;
use kentron::sketch::Step;
use kentron::topology::{Model, Shape};

/// The sheet's thickness.
const T: f64 = 2.0;
/// The bends' inside radius, and outside.
const INSIDE: f64 = 6.0;
const OUTSIDE: f64 = INSIDE + T;
/// The deck's underside.
const DECK: f64 = 76.2;
/// The floor flanges' underside.
const FLOOR: f64 = 0.2;
/// The channel's ends.
const LEFT: f64 = -241.3;
const RIGHT: f64 = -1.3;

/// The channel's section, in a plane x = const with u along y and v along z: the front flange's
/// underside from its edge, round the front foot's bend, up the wall, round the top bend, along
/// the deck's underside and so on round, back along the top.
fn channel_section() -> Vec<Step> {
    use Step::{Arc, Start, To};
    let (front_foot, front_top) = (44.08726, 58.08726);
    let (back_top, back_foot) = (428.08726, 442.08726);
    let (foot, top) = (FLOOR + T + INSIDE, DECK - INSIDE);
    vec![
        Start(0.08726, FLOOR),
        To(front_foot, FLOOR),
        Arc { radius: OUTSIDE, angle: 90.0 },
        To(front_foot + OUTSIDE, top),
        Arc { radius: -INSIDE, angle: 90.0 },
        To(back_top, DECK),
        Arc { radius: -INSIDE, angle: 90.0 },
        To(back_top + INSIDE, foot),
        Arc { radius: OUTSIDE, angle: 90.0 },
        To(486.08726, FLOOR),
        To(486.08726, FLOOR + T),
        To(back_foot, FLOOR + T),
        Arc { radius: -INSIDE, angle: 90.0 },
        To(back_foot - INSIDE, top),
        Arc { radius: OUTSIDE, angle: 90.0 },
        To(front_top, DECK + T),
        Arc { radius: OUTSIDE, angle: 90.0 },
        To(front_top - OUTSIDE, foot),
        Arc { radius: -INSIDE, angle: 90.0 },
        To(0.08726, FLOOR + T),
    ]
}

/// The tools cutting a flange on the floor: its two outer corners chamfered 12.5, its notch and
/// its two holes, the flange's edge at y = `edge`, `out` the way out from the wall (±1).
fn floor_cuts(m: &mut Model, edge: f64, out: f64) -> kentron::Result<Vec<Shape>> {
    use Step::{Arc, Heading, Start, To};
    let floor = plane(p(0.0, 0.0, FLOOR - 1.0), Direction::X, Direction::Y);
    let depth = v(0.0, 0.0, T + 2.0);
    let y = |inward: f64| edge - out * inward;
    let mut cuts = Vec::new();
    for (corner, side) in [(RIGHT, 1.0), (LEFT, -1.0)] {
        let triangle = [Start(corner + side, y(13.5)), To(corner + side, y(-1.0)), To(corner - side * 13.5, y(-1.0))];
        cuts.push(prism(m, floor, &triangle, depth)?);
    }
    // The notch from x = −184.3 to −58.3, its sides 25 long from the edge, its bottom 32 in, the
    // arcs of radius 6 between them through their ends. Its outline runs clockwise in front
    // (out = −1) and anticlockwise behind, so the arcs bulge into the notch either way.
    let (side_end, bottom_end) = ((-58.3, y(25.0)), (-64.3, y(32.0)));
    let (far_bottom_end, far_side_end) = ((-178.3, y(32.0)), (-184.3, y(25.0)));
    let anticlockwise = out < 0.0;
    let mut notch = if out < 0.0 {
        // The mouth's corners rounded to 6.
        vec![Start(-52.3, y(-1.0)), To(-52.3, edge), Heading(180.0), Arc { radius: -6.0, angle: 90.0 }]
    } else {
        vec![Start(-58.3, y(-1.0))]
    };
    notch.push(To(side_end.0, side_end.1));
    notch.extend(arc_to(side_end, bottom_end, 6.0, anticlockwise));
    notch.push(To(far_bottom_end.0, far_bottom_end.1));
    notch.extend(arc_to(far_bottom_end, far_side_end, 6.0, anticlockwise));
    if out < 0.0 {
        notch.extend([To(-184.3, y(6.0)), Arc { radius: -6.0, angle: 90.0 }, To(-190.3, y(-1.0))]);
    } else {
        notch.push(To(-184.3, y(-1.0)));
    }
    cuts.push(prism(m, floor, &notch, depth)?);
    for x in [-21.3, -221.3] {
        cuts.push(drill(m, p(x, y(19.0), FLOOR), Direction::Z, 5.5, 3.0)?);
    }
    Ok(cuts)
}

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    use Step::{Arc, Heading, Start, To};
    let (near, far) = (58.08726, 428.08726); // the deck's sides, where the side bends run
    let length = far - near;

    // The channel, its reliefs, the floor flanges' cut-outs and the deck's openings.
    let section = plane(p(LEFT, 0.0, 0.0), Direction::Y, Direction::Z);
    let channel = prism(m, section, &channel_section(), v(RIGHT - LEFT, 0.0, 0.0))?;
    let mut cuts = Vec::new();
    for (x0, x1) in [(LEFT - 10.0, LEFT + 9.0), (RIGHT - 9.0, RIGHT + 10.0)] {
        for (y0, y1) in [(40.0, near), (far, 445.0)] {
            cuts.push(Cuboid::from_corners(p(x0, y0, 57.7), p(x1, y1, 90.0)).build(m)?);
        }
    }
    cuts.extend(floor_cuts(m, 0.08726, -1.0)?);
    cuts.extend(floor_cuts(m, 486.08726, 1.0)?);
    let (deck, up) = (DECK + T / 2.0, Direction::Z);
    for y in [95.58726, 140.58726, 185.58726, 230.58726] {
        cuts.push(drill(m, p(-39.3, y, deck), up, 8.0, 3.0)?);
    }
    for x in [-188.8, -123.8] {
        cuts.push(slot(m, x, 123.08726, 213.08726, 10.0, DECK - 2.0, DECK + T + 2.0)?);
    }
    cuts.push(drill(m, p(-151.3, 358.08726, deck), up, 25.5, 3.0)?);
    cuts.push(drill(m, p(-61.3, 333.08726, deck), up, 19.0, 3.0)?);
    let cuts = boolean::union_all(m, &cuts)?;
    let channel = boolean::difference(m, channel, cuts)?;

    // The side bends, up off the deck's ends: their sections in the plane y = `near` (u along x,
    // v along z), swept to `far`.
    let xz = plane(p(0.0, near, 0.0), Direction::X, Direction::Z);
    let up_to = DECK + T + INSIDE;
    let right_bend = [Start(RIGHT, DECK), To(RIGHT, DECK + T), Heading(0.0), Arc { radius: INSIDE, angle: 90.0 },
        To(RIGHT + OUTSIDE, up_to), Heading(-90.0), Arc { radius: -OUTSIDE, angle: 90.0 }];
    let left_bend = [Start(LEFT, DECK), To(LEFT, DECK + T), Heading(180.0), Arc { radius: -INSIDE, angle: 90.0 },
        To(LEFT - OUTSIDE, up_to), Heading(-90.0), Arc { radius: OUTSIDE, angle: 90.0 }];
    let along = v(0.0, length, 0.0);
    let right_bend = prism(m, xz, &right_bend, along)?;
    let left_bend = prism(m, xz, &left_bend, along)?;

    // The side flanges: their outlines in the plane x = const (u along y, v along z), the sheet
    // deep.
    let left = [Start(near, up_to), To(near, 104.2), To(near + 25.0, 129.2), To(far - 25.0, 129.2), To(far, 104.2),
        To(far, up_to)];
    let left = prism(m, plane(p(LEFT - OUTSIDE, 0.0, 0.0), Direction::Y, Direction::Z), &left, v(T, 0.0, 0.0))?;
    let (tab0, tab1, tab_root) = (180.58726, 305.58726, 113.2);
    let (low, high) = (101.2, 116.2);
    let right = [Start(near, up_to), To(near, high - 12.5), Arc { radius: -12.5, angle: 90.0 }, To(101.58726, high),
        To(101.58726 + high - low, low), To(tab0, low), To(tab0, tab_root), To(tab1, tab_root), To(tab1, low),
        To(369.58726, low), To(369.58726 + high - low, high), To(far - 12.5, high), Arc { radius: -12.5, angle: 90.0 },
        To(far, up_to)];
    let right = prism(m, plane(p(RIGHT + INSIDE, 0.0, 0.0), Direction::Y, Direction::Z), &right, v(T, 0.0, 0.0))?;

    // The tab's bend, 45° out off the right flange's top at z = `tab_root`, and the tab.
    let (s, c) = (45f64.to_radians().sin(), 45f64.to_radians().cos());
    let flange = RIGHT + INSIDE; // the right flange's inside face
    let axis_x = flange + T + INSIDE;
    let tab_bend = [Start(flange, tab_root), To(flange + T, tab_root), Heading(90.0), Arc { radius: -INSIDE, angle: 45.0 },
        To(axis_x - OUTSIDE * c, tab_root + OUTSIDE * s), Heading(225.0), Arc { radius: OUTSIDE, angle: 45.0 }];
    let tab_bend = prism(m, plane(p(0.0, tab0, 0.0), Direction::X, Direction::Z), &tab_bend, v(0.0, tab1 - tab0, 0.0))?;
    // The tab on its inside face (u along it, v along y), from the bend's end.
    let along_tab = Direction::new(c, 0.0, s);
    let normal = Direction::new(-c, 0.0, s);
    let root = p(axis_x - INSIDE * c, tab0, tab_root + INSIDE * s);
    let tab_plane = Frame::new(root, normal, along_tab);
    let (reach, width) = (61.5, tab1 - tab0);
    let outline = [Start(0.0, 0.0), To(reach - 12.5, 0.0), Arc { radius: 12.5, angle: 90.0 }, To(reach, width - 12.5),
        Arc { radius: 12.5, angle: 90.0 }, To(0.0, width)];
    let tab = prism(m, tab_plane, &outline, Vector::from(normal) * T)?;
    let at = |u: f64, w: f64| root + Vector::from(along_tab) * u + v(0.0, w, 0.0);
    let mut holes = vec![drill(m, at(31.0, width / 2.0), normal, 13.5, 3.0)?];
    for u in [17.0, 49.0] {
        for w in [width / 2.0 - 19.0, width / 2.0 + 19.0] {
            holes.push(drill(m, at(u, w), normal, 2.5, 3.0)?);
        }
    }
    let holes = boolean::union_all(m, &holes)?;
    let tab = boolean::difference(m, tab, holes)?;

    Ok(boolean::union_all(m, &[channel, right_bend, left_bend, left, right, tab_bend, tab])?)
}
