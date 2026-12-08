//! NIST CTC-04, as NIST drew it, in millimetres: a flange plate 30 thick (z 0 to 30) on a keel 40
//! deep (z −40 to 0), symmetric about x = 0 but for two dowel holes.
//!
//! - The flange: 500 wide from y = 0 to 400, narrowing along slants of 75 across for 130 along
//!   to 350 wide from y = 530 to 780, every corner R25. Thirty Ø14 bolt holes ring it, each
//!   countersunk 3 at 45° from the top; two Ø12.1 dowel holes 15 deep with 118° points go up into
//!   it from the underside at (223.588, 25) and (−148.588, 752.095).
//! - Its top: two pockets 15.811 deep (floor at z = 14.189), x 40 to 180 (and mirrored), y 87.702
//!   to 687.702, the outer side stepping in to x = 115 along the same slant, which passes through
//!   (115, 491.987169669); corners R5 and floor rounded R5.
//! - The keel: 390 wide from y = 55 to 385.272, slanting the same way in to 240 wide from y =
//!   515.272 to 725, corners R13, its lower edge rounded R5 and its root on the flange R5.
//! - Its underside (z = −40):
//!   - a slot 50 wide up the middle from the front, its end round about (0, 205), 25.125 up to
//!     a roof at z = −14.875 rounded R2.5;
//!   - two six-sided cells (x 79 to 154, y 273 to 403, their sides closing in 22 across for 65
//!     along), 26.25 up to a roof at z = −13.75, corners R5, roof rounded R5, mouth chamfered 5;
//!   - two blocks 80 × 150 (y 305 and 505 on), 50 deep to z = −90, corners and root R4, each with
//!     a Ø25 round-topped channel 37.5 up its underside, six Ø6.65 drillings 25 deep (x = ±26.25,
//!     45 apart) and a Ø10 cross bore at z = −78 across it, 97.5 along;
//!   - two lugs about x = ±95, 60 wide with a R30 front end about y = 105, their faces sloping 22°
//!     down from the underside along y = 225, root R5. Each face has four holes square to it,
//!     on its middle line, the last on the round end's axis and the others 30, 65 and 95 up the
//!     slope from it: Ø10.2 by 30 at the two ends, Ø12 by 40 counterbored Ø20 by 20 between, all
//!     with 118° points.
//!
//! Every number is the reference's, read from its STEP file; the file's construction surface beside
//! the solid is no part of it.
use std::f64::consts::PI;

use springrep::blend::{chamfer, fillet};
use springrep::boolean::{difference, difference_all, split, union};
use springrep::math::{Vec2, Vec3};
use springrep::primitive::{cone, cylinder};
use springrep::profile::{NamedSegment, Profile};
use springrep::sweep::extrude;
use springrep::topo::Brep;

use crate::shared::{arc_to, at, e, frame};

/// The slants' run across and rise along.
const RUN: f64 = 75.;
const RISE: f64 = 130.;
/// Where the keel's slant starts.
const KEEL_SLANT: f64 = 385.2722391881;
/// Where the top pockets' slant ends, at x = ±115.
const POCKET_SLANT: f64 = 491.987169669;
/// The lugs' faces' slope.
const TILT: f64 = 22. * PI / 180.;

/// The bolt holes right of the middle, mirrored to the left.
const BOLTS: [(f64, f64); 15] = [
    (35., 20.),
    (110., 20.),
    (185., 20.),
    (230., 60.),
    (230., 135.),
    (230., 210.),
    (230., 285.),
    (230., 360.),
    (207., 435.),
    (169., 500.),
    (155., 560.),
    (155., 635.),
    (155., 710.),
    (110., 760.),
    (35., 760.),
];

fn p(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

/// The outline through the anticlockwise corners `pts`, each rounded to the radius `r` by an arc
/// tangent to both its sides; every edge is named `name`.
fn rounded(pts: &[Vec2], r: f64, name: &str) -> Profile {
    let n = pts.len();
    // each corner's tangent points, its arc's centre, and whether it turns left
    let corners: Vec<(Vec2, Vec2, Vec2, bool)> = (0..n)
        .map(|i| {
            let (a, c, b) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let (u, v) = (
                (a - c) * (1. / (a - c).norm()),
                (b - c) * (1. / (b - c).norm()),
            );
            let half = 0.5 * u.dot(v).clamp(-1., 1.).acos();
            let bisector = (u + v) * (1. / (u + v).norm());
            let t = r / half.tan();
            let left = u.x * v.y - u.y * v.x < 0.;
            (c + u * t, c + v * t, c + bisector * (r / half.sin()), left)
        })
        .collect();
    let mut segs = Vec::new();
    for (i, &(from, to, centre, left)) in corners.iter().enumerate() {
        segs.push(arc_to(centre, from, to, left, name));
        segs.push(NamedSegment::line(to, corners[(i + 1) % n].0, name));
    }
    Profile::outline(segs)
}

/// The corners `pts` on the right of the middle, mirrored to the left (and kept anticlockwise).
fn mirrored(pts: &[Vec2]) -> Vec<Vec2> {
    pts.iter().rev().map(|q| p(-q.x, q.y)).collect()
}

/// A hole of radius `r` from `mouth` along `dir`, `depth` deep at full size, the tool starting 1
/// short of the mouth; with `point` it ends in a 118° drill point.
fn drill(mouth: [f64; 3], dir: [f64; 3], r: f64, depth: f64, point: bool) -> Result<Brep, String> {
    let (m, d) = (Vec3::from_array(mouth), Vec3::from_array(dir));
    let x = d.any_perpendicular().to_array();
    let bore = cylinder(&frame((m - d).to_array(), dir, x)?, r, depth + 1., "hole").map_err(e)?;
    if !point {
        return Ok(bore);
    }
    let end = frame((m + d * depth).to_array(), dir, x)?;
    let tip = cone(&end, r, 0., r / 59f64.to_radians().tan(), "hole").map_err(e)?;
    union(&bore, &tip).map_err(e)
}

pub fn build() -> Result<Brep, String> {
    // the flange and the keel, its lower edge and its root rounded
    let flange = [
        p(-250., 0.),
        p(250., 0.),
        p(250., 400.),
        p(250. - RUN, 400. + RISE),
        p(175., 780.),
        p(-175., 780.),
        p(-175., 400. + RISE),
        p(-250., 400.),
    ];
    let keel = [
        p(-195., 55.),
        p(195., 55.),
        p(195., KEEL_SLANT),
        p(195. - RUN, KEEL_SLANT + RISE),
        p(120., 725.),
        p(-120., 725.),
        p(-120., KEEL_SLANT + RISE),
        p(-195., KEEL_SLANT),
    ];
    let plate = extrude(
        &rounded(&flange, 25., "rim"),
        &at([0., 0., 0.]),
        30.,
        "flange",
    );
    let keel = extrude(
        &rounded(&keel, 13., "wall"),
        &at([0., 0., -40.]),
        40.,
        "keel",
    );
    let keel = fillet(
        &keel.map_err(e)?,
        &[("keel.wall", "keel.start")],
        5.,
        "keel_edge",
    );
    let mut part = union(&plate.map_err(e)?, &keel.map_err(e)?).map_err(e)?;
    part = fillet(&part, &[("keel.wall", "flange.start")], 5., "keel_root").map_err(e)?;

    // the pockets in the top
    let pocket = [
        p(40., 87.702),
        p(180., 87.702),
        p(180., POCKET_SLANT - 65. * RISE / RUN),
        p(115., POCKET_SLANT),
        p(115., 687.702),
        p(40., 687.702),
    ];
    for pts in [pocket.to_vec(), mirrored(&pocket)] {
        let tool = extrude(
            &rounded(&pts, 5., "side"),
            &at([0., 0., 14.189]),
            20.,
            "pocket",
        );
        part = difference(&part, &tool.map_err(e)?).map_err(e)?;
    }
    part = fillet(
        &part,
        &[("pocket.side", "pocket.start")],
        5.,
        "pocket_floor",
    )
    .map_err(e)?;

    // the six-sided cells in the underside
    let cell = [
        p(79., 273.),
        p(154., 273.),
        p(154., 338.),
        p(132., 403.),
        p(101., 403.),
        p(79., 338.),
    ];
    for pts in [cell.to_vec(), mirrored(&cell)] {
        let tool = extrude(
            &rounded(&pts, 5., "side"),
            &at([0., 0., -45.]),
            31.25,
            "cell",
        );
        part = difference(&part, &tool.map_err(e)?).map_err(e)?;
    }
    part = fillet(&part, &[("cell.side", "cell.end")], 5., "cell_roof").map_err(e)?;
    part = chamfer(&part, &[("cell.side", "keel.start")], 5., "cell_mouth").map_err(e)?;

    // the slot up the middle from the front
    let slot = Profile::outline(vec![
        NamedSegment::line(p(-25., 205.), p(-25., 45.), "side"),
        NamedSegment::line(p(-25., 45.), p(25., 45.), "mouth"),
        NamedSegment::line(p(25., 45.), p(25., 205.), "side"),
        NamedSegment::arc(p(0., 205.), 25., 0., PI, "side"),
    ]);
    let slot = extrude(&slot, &at([0., 0., -45.]), 45. - 14.875, "slot").map_err(e)?;
    part = difference(&part, &slot).map_err(e)?;
    part = fillet(&part, &[("slot.side", "slot.end")], 2.5, "slot_roof").map_err(e)?;

    // the blocks hanging under the middle
    for y in [305., 505.] {
        let pts = [p(-40., y), p(40., y), p(40., y + 150.), p(-40., y + 150.)];
        let block = extrude(
            &rounded(&pts, 4., "side"),
            &at([0., 0., -90.]),
            50.,
            "block",
        );
        part = union(&part, &block.map_err(e)?).map_err(e)?;
    }
    part = fillet(&part, &[("block.side", "keel.start")], 4., "block_root").map_err(e)?;

    // the lugs under the front: a prism cut by the plane of its face, which meets the underside
    // along y = 225
    let (sin, cos) = TILT.sin_cos();
    for x in [95., -95.] {
        let outline = Profile::outline(vec![
            NamedSegment::line(p(x + 30., 105.), p(x + 30., 240.), "side"),
            NamedSegment::line(p(x + 30., 240.), p(x - 30., 240.), "back"),
            NamedSegment::line(p(x - 30., 240.), p(x - 30., 105.), "side"),
            NamedSegment::arc(p(x, 105.), 30., PI, PI, "side"),
        ]);
        let lug = extrude(&outline, &at([0., 0., -105.]), 65., "lug").map_err(e)?;
        let face = (Vec3::new(x, 225., -40.), Vec3::new(0., -sin, cos));
        let (lug, _) = split(&lug, face.0, face.1).map_err(e)?;
        part = union(&part, &lug).map_err(e)?;
    }
    part = fillet(&part, &[("lug.side", "keel.start")], 5., "lug_root").map_err(e)?;

    let mut holes: Vec<Brep> = Vec::new();
    // the bolt holes, countersunk, and the dowel holes up into the flange
    for (x, y) in BOLTS {
        for x in [x, -x] {
            holes.push(drill([x, y, 0.], [0., 0., 1.], 7., 27., false)?);
            holes.push(cone(&at([x, y, 27.]), 7., 11., 4., "sink").map_err(e)?);
        }
    }
    for mouth in [[223.588, 25., 0.], [-148.588, 752.095, 0.]] {
        holes.push(drill(mouth, [0., 0., 1.], 6.05, 15., true)?);
    }
    // each block's channel, drillings and cross bore
    for y in [305., 505.] {
        let channel = Profile::outline(vec![
            NamedSegment::line(p(-12.5, -30.), p(12.5, -30.), "channel"),
            NamedSegment::line(p(12.5, -30.), p(12.5, 0.), "channel"),
            NamedSegment::arc(p(0., 0.), 12.5, 0., PI, "channel"),
            NamedSegment::line(p(-12.5, 0.), p(-12.5, -30.), "channel"),
        ]);
        let along = frame([0., y - 5., -65.], [0., 1., 0.], [-1., 0., 0.])?;
        holes.push(extrude(&channel, &along, 160., "channel").map_err(e)?);
        for dy in [30., 75., 120.] {
            for x in [26.25, -26.25] {
                holes.push(drill([x, y + dy, -90.], [0., 0., 1.], 3.325, 25., true)?);
            }
        }
        let across = frame([-45., y + 97.5, -78.], [1., 0., 0.], [0., 1., 0.])?;
        holes.push(cylinder(&across, 5., 90., "bore").map_err(e)?);
    }
    // the lugs' holes, by their distance up the slope from the round end's axis
    let into = [0., -sin, cos];
    for x in [95., -95.] {
        for (up, r, depth, counterbore) in [
            (0., 5.1, 30., false),
            (30., 6., 40., true),
            (65., 6., 40., true),
            (95., 5.1, 30., false),
        ] {
            let down = 120. / cos - up;
            let mouth = [x, 225. - down * cos, -40. - down * sin];
            holes.push(drill(mouth, into, r, depth, true)?);
            if counterbore {
                holes.push(drill(mouth, into, 10., 20., false)?);
            }
        }
    }
    let holes: Vec<&Brep> = holes.iter().collect();
    difference_all(&part, &holes).map_err(e)
}
