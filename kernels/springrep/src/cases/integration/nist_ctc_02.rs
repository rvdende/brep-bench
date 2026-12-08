//! NIST CTC-02, the cast housing, in millimetres as NIST drew it: a tub open at the top, z = 0,
//! its outline there 500 wide (x = ±250) from y = 0 to 400, narrowing along 60° slants to 350
//! wide (±175) at y = 530 and on to y = 780; its walls drafted 2° in to its bottom at z = −330
//! and 40 thick (each inner wall the outer one's plane 40 in), its floor 40 thick at z = −290;
//! every upright corner and the rim of the bottom and of the floor rounded R25.
//!
//! On each side an ear stands from the wall out to x = ±340 and up to z = 40, its sides through
//! (340, 50) and (340, 350) at 10° to x, a notch between (340, 140) and (340, 260) narrowing at
//! 10° to x = ±305, its floor through z = −40 at its end rising 5° outward, drafted 3° about its
//! top; at the back a lug the same out to x = ±265, its sides through (265, 574) and (265, 690).
//! Both clear the tub's top inside x = ±270 and ±195, the step rounded R6; their corners and
//! floors' rims R10, their roots on the wall R10; Ø22 bolt holes at (±302, 97), (±302, 302) and
//! (±227, 635), spot-faced R30 underneath up to z = −41.
//!
//! On the front and back a round boss about y along x = 0, z = −140, R100 on its face 40 out
//! (y = −40 and 820), drafted 3° back to the wall, rooted R10; bored from inside R57.5 to 15 from
//! its face, R37.5 for 8, R20 through, and sunk R60 8 into its face. On each side an elliptic pad
//! 240 × 180 about (y, z) = (200, −185), its face on x = ±265, drafted 3°, rooted R10; bored from
//! inside R57.5 to x = ±225, R26 through, sunk R50 8 into its face, with ten Ø8.38 tapped holes.
//!
//! Under the floor a foot, its face at z = −360 270 wide (x = ±135) from y = 115 to 365, its back
//! corners cut to (±82.5, 465), drafted 3°, rooted R10; in it a recess 45 in from its sides, its
//! corners R8 on the face, drafted 3° to its floor at z = −330 and rounded into it R8; round that
//! a seal groove 8 wide and 8 deep, 26 to 34 in, its corners R18 and R10; and through the floor
//! a window, a slot 70 wide from y = 196 to 376 with R15 corners and a round R60 about (0, 286).
//! Thirty Ø10.1 holes 30 deep in the top, two Ø12 dowel holes 25 deep, and twenty-two Ø8.38
//! holes 25 deep in the foot, each with its 118° drill point.
//!
//! All of it is read off the reference STEP: the planes (their drafts and where they meet z = 0
//! or the ears' top), axes and radii, the hole centres, and the pads' drafted walls, which are
//! the reference's own ruled spline surface (its control net, below).
use std::collections::BTreeMap;
use std::f64::consts::TAU;

use springrep::blend::{fillet, fillet_edges};
use springrep::boolean::{difference, difference_all, intersection, union, union_all};
use springrep::edit::{Affine, affine, draft};
use springrep::geom::BSpline;
use springrep::loft::{Section, loft};
use springrep::math::{Frame, Vec2, Vec3};
use springrep::pick::faces_named;
use springrep::primitive::{block, cone, cylinder};
use springrep::profile::{NamedSegment, Profile, Segment};
use springrep::sweep::{extrude, revolve};
use springrep::topo::{Brep, EdgeId, FaceId};

use crate::shared::{arc_to, at, e};

fn p(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

/// The mirror x ↦ −x.
const MIRROR: Affine = Affine {
    m: [[-1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
    t: Vec3::ZERO,
};

pub fn build() -> Result<Brep, String> {
    // the tub less its pocket, the walls 40 thick square to themselves
    let outer = housing_outline();
    let inner = inset(&outer, 40. / 2f64.to_radians().cos());
    let casting = tub(&outer, -330., 0., "box")?;
    let pocket = tub(&inner, -290., 10., "pocket")?;
    let mut body = difference(&casting, &pocket).map_err(e)?;
    for (notch, sx, f) in [
        (true, 1., "ear_r"),
        (true, -1., "ear_l"),
        (false, 1., "lug_r"),
        (false, -1., "lug_l"),
    ] {
        body = union(&body, &ear(notch, sx, f)?).map_err(|x| format!("{f}: {}", e(x)))?;
    }
    // the ears clear of the top inside x = ±270 and ±195, the steps rounded R6
    let mut steps = Vec::new();
    for (f, x0, x1, y0, y1) in [
        ("clear_r", 200., 270., 0., 400.),
        ("clear_l", -270., -200., 0., 400.),
        ("clear_rr", 150., 195., 540., 740.),
        ("clear_rl", -195., -150., 540., 740.),
    ] {
        let cut = block(&at([x0, y0, 0.]), Vec3::new(x1 - x0, y1 - y0, 50.), f).map_err(e)?;
        body = difference(&body, &cut).map_err(|x| format!("{f}: {}", e(x)))?;
        let wall = if x0 > 0. { "u_max" } else { "u_min" };
        steps.push((format!("{f}.start"), format!("{f}.{wall}")));
    }
    let pairs: Vec<(&str, &str)> = steps
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    body = fillet(&body, &pairs, 6., "step").map_err(|x| format!("steps: {}", e(x)))?;
    // the round bosses, their faces 40 out from the walls' tops, drafted 3° back to the walls
    let t3 = 3f64.to_radians().tan();
    for (y, dir, f) in [(-40., 1., "boss_f"), (820., -1., "boss_b")] {
        let axis =
            Frame::new(Vec3::new(0., y, -140.), Vec3::new(0., dir, 0.), Vec3::X).map_err(e)?;
        let boss = cone(&axis, 100., 100. + 55. * t3, 55., f).map_err(e)?;
        body = union(&body, &boss).map_err(|x| format!("{f}: {}", e(x)))?;
    }
    // each ear's and boss's root on the wall rounded R10, all round in one chain
    for (wall, f) in [
        ("box.side_r", "ear_r"),
        ("box.side_l", "ear_l"),
        ("box.neck_r", "lug_r"),
        ("box.neck_l", "lug_l"),
        ("box.front", "boss_f"),
        ("box.back", "boss_b"),
    ] {
        let root = edges_between(&body, wall, f);
        body = fillet_edges(&body, &root, 10., &format!("{f}_root"))
            .map_err(|x| format!("{f}'s root: {}", e(x)))?;
    }
    // the pads, the right one's root rounded R10 on the piece of the wall about it and the piece
    // mirrored to the left: springrep's rolling ball along the pad's spline wall takes seconds,
    // the more of them the more of the body it is given
    let window = block(
        &at([228., 50., -300.]),
        Vec3::new(44., 300., 230.),
        "window",
    )
    .map_err(e)?;
    let piece = intersection(&body, &window).map_err(e)?;
    let piece = union(&piece, &side_pad("pad")?).map_err(|x| format!("pad: {}", e(x)))?;
    let root = edges_between(&piece, "box.side_r", "pad");
    let piece = fillet_edges(&piece, &root, 10., "pad_root")
        .map_err(|x| format!("pad's root: {}", e(x)))?;
    let other = affine(&piece, &MIRROR).map_err(e)?;
    body = union_all(&[&body, &piece, &other]).map_err(|x| format!("pads: {}", e(x)))?;
    // the foot under the floor, drafted 3° up from its face, its root rounded R10
    let sides = Profile::polygon(&foot_outline(), &["side"; 6]);
    let foot = extrude(&sides, &at([0., 0., -360.]), 40., "foot").map_err(e)?;
    let foot = draft_down(&foot, &["foot.side"], -360., 3.)?;
    body = union(&body, &foot).map_err(|x| format!("foot: {}", e(x)))?;
    let root = edges_between(&body, "box.start", "foot");
    body = fillet_edges(&body, &root, 10., "foot_root")
        .map_err(|x| format!("foot's root: {}", e(x)))?;
    body = difference_all(&body, &cutters()?.iter().collect::<Vec<_>>())
        .map_err(|x| format!("recess, groove, window, bores and holes: {}", e(x)))?;
    Ok(body)
}

/// Everything cut from the housing once it is whole: the foot's recess and groove, the window
/// through the floor, the bores through the bosses and the pads, and the holes.
fn cutters() -> Result<Vec<Brep>, String> {
    let mut tools = vec![recess()?];
    // the seal groove, 26 to 34 in from the foot's sides, its corners R18 and R10
    let groove = rounded(&inset(&foot_outline(), 26.), 18.);
    let groove = extrude(&groove, &at([0., 0., -365.]), 13., "groove").map_err(e)?;
    let island = rounded(&inset(&foot_outline(), 34.), 10.);
    let island = extrude(&island, &at([0., 0., -366.]), 15., "groove").map_err(e)?;
    tools.push(difference(&groove, &island).map_err(e)?);
    // the window: the slot and the round
    let slot = rounded(
        &[p(-35., 196.), p(35., 196.), p(35., 376.), p(-35., 376.)],
        15.,
    );
    tools.push(extrude(&slot, &at([0., 0., -340.]), 60., "window").map_err(e)?);
    tools.push(cylinder(&at([0., 286., -340.]), 60., 60., "window").map_err(e)?);
    // the stepped bores, each a radius between two distances out along its axis
    let boss_bore = [
        (57.5, -60., -25.),
        (37.5, -25., -17.),
        (20., -17., 32.),
        (60., 32., 45.),
    ];
    let pad_bore = [(57.5, 190., 225.), (26., 225., 257.), (50., 257., 270.)];
    for (o, d, steps) in [
        ([0., 0., -140.], [0., -1., 0.], &boss_bore[..]),
        ([0., 780., -140.], [0., 1., 0.], &boss_bore[..]),
        ([0., 200., -185.], [1., 0., 0.], &pad_bore[..]),
        ([0., 200., -185.], [-1., 0., 0.], &pad_bore[..]),
    ] {
        tools.push(stepped(o, d, steps, "bore")?);
    }
    // the bolt holes through the ears and lugs, spot-faced underneath up to z = −41
    for (x, y) in [(302., 97.), (302., 302.), (227., 635.)] {
        for sx in [1., -1.] {
            let spot = [(11., -45., 41.), (30., 41., 80.)];
            tools.push(stepped([sx * x, y, 0.], [0., 0., -1.], &spot, "bolt")?);
        }
    }
    // the tapped holes and the dowel holes, each a radius, a depth and its 118° drill point
    let point = |r: f64, depth: f64| {
        let tip = depth + r / 59f64.to_radians().tan();
        [p(0., -5.), p(r, -5.), p(r, depth), p(0., tip)]
    };
    for (x, y) in TOP_HOLES {
        for sx in [1., -1.] {
            tools.push(turned(
                [sx * x, y, 0.],
                [0., 0., -1.],
                &point(5.05, 30.),
                "tap",
            )?);
        }
    }
    for (x, y) in [(-150., 755.), (216., 25.)] {
        tools.push(turned([x, y, 0.], [0., 0., -1.], &point(6., 25.), "dowel")?);
    }
    for (x, y) in FOOT_HOLES {
        for sx in [1., -1.] {
            tools.push(turned(
                [sx * x, y, -360.],
                [0., 0., 1.],
                &point(4.19, 25.),
                "tap",
            )?);
        }
    }
    for (y, z) in PAD_HOLES {
        for sx in [1., -1.] {
            tools.push(turned(
                [sx * 265., y, z],
                [-sx, 0., 0.],
                &point(4.19, 25.),
                "tap",
            )?);
        }
    }
    Ok(tools)
}

/// The tapped holes in the top, right of x = 0 (each mirrored).
const TOP_HOLES: [(f64, f64); 15] = [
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

/// The tapped holes in the foot, right of x = 0 (each mirrored), 13 in from its sides.
const FOOT_HOLES: [(f64, f64); 11] = [
    (122., 128.),
    (122., 176.),
    (122., 224.),
    (122., 272.),
    (122., 320.),
    (122., 361.795),
    (25., 128.),
    (74., 128.),
    (25., 452.),
    (74.6423359025, 452.),
    (97.9523359025, 407.6),
];

/// The tapped holes in each pad, (y, z) about its centre (200, −185).
const PAD_HOLES: [(f64, f64); 10] = [
    (112., -185.),
    (126.83, -145.),
    (126.83, -225.),
    (171.1, -117.),
    (171.1, -253.),
    (228.9, -117.),
    (228.9, -253.),
    (273.17, -145.),
    (273.17, -225.),
    (288., -185.),
];

/// The lines of the closed polygon `pts` each moved `d` to its left (inward for an anticlockwise
/// polygon), meeting at new corners.
fn inset(pts: &[Vec2], d: f64) -> Vec<Vec2> {
    let n = pts.len();
    let line = |i: usize| {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let t = (b - a) * (1. / (b - a).norm());
        (a + p(-t.y, t.x) * d, t)
    };
    (0..n)
        .map(|i| {
            let (a, t) = line((i + n - 1) % n);
            let (b, u) = line(i);
            a + t * ((b - a).cross(u) / t.cross(u))
        })
        .collect()
}

/// `b` with the faces `names` stand for drafted `degrees` about the plane z = `z`, narrowing the
/// part downward (widening it for negative degrees), as a casting is pulled up out of its mould.
fn draft_down(b: &Brep, names: &[&str], z: f64, degrees: f64) -> Result<Brep, String> {
    let mut picked = Vec::new();
    for name in names {
        let found = faces_named(b, name);
        if found.is_empty() {
            return Err(format!("no face is named {name}"));
        }
        picked.extend(
            found
                .into_iter()
                .filter(|f| !picked.contains(f))
                .collect::<Vec<_>>(),
        );
    }
    let neutral = Frame::new(Vec3::new(0., 0., z), -Vec3::Z, Vec3::X).map_err(e)?;
    draft(b, &picked, &neutral, degrees.to_radians()).map_err(e)
}

/// The edges between a face carrying the name `a` and one carrying a name of the feature `f`.
fn edges_between(b: &Brep, a: &str, f: &str) -> Vec<EdgeId> {
    let names = |face: FaceId| -> Vec<String> {
        b.face(face).names.iter().map(|n| n.to_string()).collect()
    };
    let is_a = |face: FaceId| names(face).iter().any(|n| n == a);
    let is_f = |face: FaceId| {
        let (dot, under) = (format!("{f}."), format!("{f}_"));
        names(face)
            .iter()
            .any(|n| n.starts_with(&dot) || n.starts_with(&under))
    };
    let mut sides: BTreeMap<EdgeId, Vec<FaceId>> = BTreeMap::new();
    for face in b.face_ids() {
        for &lp in &b.face(face).loops {
            for &c in &b.lp(lp).coedges {
                sides.entry(b.coedge(c).edge).or_default().push(face);
            }
        }
    }
    sides
        .into_iter()
        .filter(|(_, fs)| {
            fs.len() == 2 && (is_a(fs[0]) && is_f(fs[1]) || is_a(fs[1]) && is_f(fs[0]))
        })
        .map(|(edge, _)| edge)
        .collect()
}

/// `whole` but inside each of `windows` (a corner and a size), where `local` is taken instead.
fn patched(whole: Brep, local: &Brep, windows: &[([f64; 3], [f64; 3])]) -> Result<Brep, String> {
    let mut out = whole;
    for &(lo, size) in windows {
        let window = block(&at(lo), Vec3::from_array(size), "window").map_err(e)?;
        let piece = intersection(local, &window).map_err(|x| format!("patch: {}", e(x)))?;
        out = difference(&out, &window).map_err(|x| format!("patch: {}", e(x)))?;
        out = union(&out, &piece).map_err(|x| format!("patch: {}", e(x)))?;
    }
    Ok(out)
}

/// The tub's outline on its top, z = 0, anticlockwise.
fn housing_outline() -> Vec<Vec2> {
    vec![
        p(-250., 0.),
        p(250., 0.),
        p(250., 400.),
        p(175., 530.),
        p(175., 780.),
        p(-175., 780.),
        p(-175., 530.),
        p(-250., 400.),
    ]
}

/// The names of the tub's walls, in the outline's order.
const WALLS: [&str; 8] = [
    "front", "side_r", "slant_r", "neck_r", "back", "neck_l", "slant_l", "side_l",
];

/// The tub from `z0` up to `z1` whose outline on z = 0 is `pts`, its walls drafted 2° about it,
/// its upright corners and its bottom's rim rounded R25, all at once. (The pocket is one, from its
/// floor up.)
fn tub(pts: &[Vec2], z0: f64, z1: f64, f: &str) -> Result<Brep, String> {
    let walls: Vec<String> = WALLS.iter().map(|s| format!("{f}.{s}")).collect();
    let w: Vec<&str> = walls.iter().map(String::as_str).collect();
    let prism = extrude(
        &Profile::polygon(pts, &WALLS),
        &at([0., 0., z0]),
        z1 - z0,
        f,
    )
    .map_err(e)?;
    let prism = draft_down(&prism, &w, 0., 2.)?;
    let bottom = format!("{f}.start");
    let mut edges: Vec<(&str, &str)> = (0..w.len()).map(|i| (w[i], w[(i + 1) % w.len()])).collect();
    edges.extend(w.iter().map(|&s| (bottom.as_str(), s)));
    fillet(&prism, &edges, 25., &format!("{f}_round"))
        .map_err(|x| format!("{f}'s rounds: {}", e(x)))
}

/// An ear's outline on its top, z = 40, anticlockwise, each side named: for the side ears
/// (`notch`) from the inner end at x = 225, inside the wall, along the front side through
/// (340, 50) at 10°, the end, the notch, the end and the back side through (340, 350); for the
/// back lugs from x = 155 through (265, 574), the end and (265, 690). Mirrored when `sx` is −1.
fn ear_outline(notch: bool, sx: f64) -> (Vec<Vec2>, Vec<&'static str>) {
    let t = 10f64.to_radians().tan();
    let (xe, xi, ya, yb) = if notch {
        (340., 225., 50., 350.)
    } else {
        (265., 155., 574., 690.)
    };
    let mut pts = vec![p(xi, ya - (xe - xi) * t), p(xe, ya)];
    let mut names = vec!["side_a", "end_a"];
    if notch {
        // between (340, 140) and (340, 260), narrowing at 10° to its bottom at x = 305
        pts.extend([
            p(xe, 140.),
            p(305., 140. + 35. * t),
            p(305., 260. - 35. * t),
            p(xe, 260.),
        ]);
        names.extend(["notch_a", "notch", "notch_b", "end_b"]);
    } else {
        names[1] = "tip";
    }
    pts.extend([p(xe, yb), p(xi, yb + (xe - xi) * t)]);
    names.extend(["side_b", "inner"]);
    if sx < 0. {
        // mirrored: reversed to run anticlockwise again, each side keeping its name
        let n = pts.len();
        let m = (0..n)
            .map(|i| p(-pts[n - 1 - i].x, pts[n - 1 - i].y))
            .collect();
        let k = (0..n).map(|i| names[(2 * n - 2 - i) % n]).collect();
        return (m, k);
    }
    (pts, names)
}

/// An ear or a lug: its outline extruded up to its top at z = 40, its sides drafted 3° about the
/// top, and cut underneath by its floor, the plane through its end 40 down, rising 5° outward;
/// its upright corners and its floor's rim rounded R10.
///
/// Workaround: springrep rounds a side ear's corners and rim at once, the notch's concave
/// corners among them, but the ball then rolls the whole rim, and the ear's root on the wall is
/// refused across that round ("a rolling-ball fillet whose ball leaves the edge"); the notch's
/// rim rolled on after the rest is rounded is refused where it meets the convex corners' rounds
/// ("a rolling-ball fillet whose faces become tangent where its chain ends"). So the convex
/// corners and the rim but along the notch's bottom are rounded at once, closing in spheres, and
/// an ear with all of it rounded at once is taken about the notch.
fn ear(notch: bool, sx: f64, f: &str) -> Result<Brep, String> {
    let (pts, names) = ear_outline(notch, sx);
    let solid = extrude(
        &Profile::polygon(&pts, &names),
        &at([0., 0., -90.]),
        130.,
        f,
    )
    .map_err(e)?;
    let n = |s: &str| format!("{f}.{s}");
    let sides: Vec<String> = names
        .iter()
        .filter(|&&s| s != "inner")
        .map(|s| n(s))
        .collect();
    let sides: Vec<&str> = sides.iter().map(String::as_str).collect();
    let solid = draft_down(&solid, &sides, 40., 3.)?;
    let xe = if notch { 340. } else { 265. };
    let (s5, c5) = 5f64.to_radians().sin_cos();
    let under = Frame::new(
        Vec3::new(sx * xe, 300., -40.),
        Vec3::new(sx * s5, 0., -c5),
        Vec3::Y,
    )
    .map_err(e)?;
    let floor = format!("{f}_floor");
    let cut = extrude(
        &Profile::rect(Vec2::ZERO, 1000., 1000.),
        &under,
        200.,
        &floor,
    )
    .map_err(e)?;
    let solid = difference(&solid, &cut).map_err(e)?;
    let bottom = format!("{floor}.start");
    // the upright corners from side to side and the floor's rim; those on the notch's bottom
    // left to the second ear
    let mut edges: Vec<(String, String)> = sides
        .windows(2)
        .map(|s| (s[0].to_string(), s[1].to_string()))
        .collect();
    edges.extend(sides.iter().map(|s| (bottom.clone(), s.to_string())));
    let pairs: Vec<(&str, &str)> = edges
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    let notch_bottom = n("notch");
    let outside: Vec<(&str, &str)> = pairs
        .iter()
        .copied()
        .filter(|&(a, b)| a != notch_bottom && b != notch_bottom)
        .collect();
    let whole = fillet(&solid, &outside, 10., &format!("{f}_round"))
        .map_err(|x| format!("{f}'s rounds: {}", e(x)))?;
    if !notch {
        return Ok(whole);
    }
    let local = fillet(&solid, &pairs, 10., &format!("{f}_notch"))
        .map_err(|x| format!("{f}'s rounds by its notch: {}", e(x)))?;
    let x0 = if sx > 0. { 288. } else { -322. };
    patched(whole, &local, &[([x0, 110., -80.], [34., 180., 130.])])
}

/// The foot's outline on its face, z = −360, anticlockwise.
fn foot_outline() -> Vec<Vec2> {
    vec![
        p(-135., 115.),
        p(135., 115.),
        p(135., 365.),
        p(82.5, 465.),
        p(-82.5, 465.),
        p(-135., 365.),
    ]
}

/// The recess's cutter: 45 in from the foot's sides on its face, z = −360, its corners R8 there,
/// its walls drafted 3° up to its floor at z = −330, and rounded into the floor R8.
///
/// Workaround: springrep refuses the floor's round over the corners ("a blend about a circular
/// edge that reaches past its axis"): drafted, the corners' cones are R6.43 at the floor, under
/// the round's R8. So the cutter's rim is built from its section square to a side (the drafted
/// wall, the R8 arc and the floor), swept along each side of the line of the corners' axes and
/// turned about each corner's axis, which is the round run on past its axis as the reference
/// has it, all but a point at the axis; inside each corner, where the two sides' rounds cross,
/// the cutter is the sharp-cornered one with its floor rounded, which springrep makes.
fn recess() -> Result<Brep, String> {
    let (s3, c3) = 3f64.to_radians().sin_cos();
    let t3 = s3 / c3;
    // the section, u in from the line of the corners' axes and v up: the wall 8 out at z = −360,
    // the round's centre 8 under the floor and 8 off the wall
    let uc = 8. / c3 + 22. * t3 - 8.;
    let touch = p(uc - 8. * c3, -338. + 8. * s3);
    let foot = -8. - 10. * t3;
    let section = Profile::outline(vec![
        NamedSegment::line(p(20., -370.), p(20., -330.), "inside"),
        NamedSegment::line(p(20., -330.), p(uc, -330.), "floor"),
        arc_to(p(uc, -338.), p(uc, -330.), touch, true, "round"),
        NamedSegment::line(touch, p(foot, -370.), "wall"),
        NamedSegment::line(p(foot, -370.), p(20., -370.), "under"),
    ]);
    // its part outside a corner's axis, turned about it, the arc stopped 0.2 under the floor,
    // 0.61 from the axis, rather than run up to the axis in a point
    let cap = -330.2;
    let reach = uc - (64. - (cap + 338f64).powi(2)).sqrt();
    let outside = Profile::outline(vec![
        NamedSegment::line(p(0., -370.), p(0., cap), "axis"),
        NamedSegment::line(p(0., cap), p(reach, cap), "floor"),
        arc_to(p(uc, -338.), p(reach, cap), touch, true, "round"),
        NamedSegment::line(touch, p(foot, -370.), "wall"),
        NamedSegment::line(p(foot, -370.), p(0., -370.), "under"),
    ]);
    let axes = inset(&foot_outline(), 53.);
    let mut pieces = Vec::new();
    for i in 0..6 {
        let (a, b, c) = (axes[(i + 5) % 6], axes[i], axes[(i + 1) % 6]);
        let heading = |d: Vec2| {
            let d = Vec3::new(d.x, d.y, 0.);
            Frame::new(Vec3::new(b.x, b.y, 0.), d, Vec3::Z.cross(d)).map_err(e)
        };
        pieces.push(extrude(&section, &heading(c - b)?, (c - b).norm(), "recess").map_err(e)?);
        let turn = (b - a).cross(c - b).atan2((b - a).dot(c - b));
        let corner = revolve(
            &outside,
            &heading(b - a)?,
            Vec3::new(b.x, b.y, 0.),
            Vec3::Z,
            turn,
            "recess",
        )
        .map_err(|x| format!("recess corner: {}", e(x)))?;
        pieces.push(corner);
    }
    let core = Profile::polygon(&inset(&foot_outline(), 60.), &["core"; 6]);
    pieces.push(extrude(&core, &at([0., 0., -370.]), 40., "recess").map_err(e)?);
    let swept =
        union_all(&pieces.iter().collect::<Vec<_>>()).map_err(|x| format!("recess: {}", e(x)))?;
    let sharp = Profile::polygon(&inset(&foot_outline(), 45.), &["side"; 6]);
    let sharp = extrude(&sharp, &at([0., 0., -370.]), 40., "recess").map_err(e)?;
    let sharp = draft_down(&sharp, &["recess.side"], -360., -3.)?;
    let sharp = fillet(&sharp, &[("recess.end", "recess.side")], 8., "recess_round")
        .map_err(|x| format!("recess floor: {}", e(x)))?;
    intersection(&sharp, &swept).map_err(|x| format!("recess: {}", e(x)))
}

/// The anticlockwise convex polygon `pts` with its corners rounded `r`.
fn rounded(pts: &[Vec2], r: f64) -> Profile {
    let n = pts.len();
    let centres = inset(pts, r);
    let normal = |i: usize| {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let t = (b - a) * (1. / (b - a).norm());
        p(t.y, -t.x)
    };
    let mut segs = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        let (a, b) = (centres[i] + normal(i) * r, centres[j] + normal(i) * r);
        segs.push(NamedSegment::line(a, b, "side"));
        segs.push(arc_to(
            centres[j],
            b,
            centres[j] + normal(j) * r,
            true,
            "side",
        ));
    }
    Profile::outline(segs)
}

/// The solid turned about the line through `o` along `d` from `steps`, each a radius from one
/// distance along `d` to the next.
fn stepped(o: [f64; 3], d: [f64; 3], steps: &[(f64, f64, f64)], f: &str) -> Result<Brep, String> {
    let mut outline = vec![p(0., steps[0].1)];
    for &(r, a0, a1) in steps {
        outline.extend([p(r, a0), p(r, a1)]);
    }
    outline.push(p(0., steps[steps.len() - 1].2));
    turned(o, d, &outline, f)
}

/// The solid turned about the line through `o` along `d` from `outline`, its points each a radius
/// and a distance along `d`, from the axis back to it.
fn turned(o: [f64; 3], d: [f64; 3], outline: &[Vec2], f: &str) -> Result<Brep, String> {
    let (o, d) = (Vec3::from_array(o), Vec3::from_array(d));
    let radial = d.any_perpendicular();
    let frame = Frame::new(o, radial.cross(d), radial).map_err(e)?;
    let profile = Profile::polygon(outline, &vec!["wall"; outline.len()]);
    revolve(&profile, &frame, o, d, TAU, f).map_err(|x| format!("{f}: {}", e(x)))
}

/// The right pad: its face on x = 265, its wall drafted 3° back toward the box, the reference's
/// own ruled spline surface (two halves, above and below the axis) carried on to x = 235, inside
/// the wall.
fn side_pad(f: &str) -> Result<Brep, String> {
    let section = |x: f64| -> Result<Section, String> {
        let mut segs = Vec::new();
        for (knots, face, deep, xd) in [
            (&UPPER_KNOTS, &UPPER_0, &UPPER_1, UPPER_X),
            (&LOWER_KNOTS, &LOWER_0, &LOWER_1, LOWER_X),
        ] {
            let s = (265. - x) / (265. - xd);
            let ctrl = face
                .iter()
                .zip(deep.iter())
                .map(|(a, b)| Vec3::new(a[0] + s * (b[0] - a[0]), a[1] + s * (b[1] - a[1]), 0.))
                .collect();
            let mut k = vec![0.; 3];
            k.extend(knots);
            k.extend([1.; 3]);
            let curve = BSpline::new(3, k, ctrl).map_err(e)?;
            segs.push(NamedSegment::new(
                Segment::Spline {
                    curve,
                    reversed: false,
                },
                "wall",
            ));
        }
        // (u, v) on the section is (y, z)
        let frame = Frame::new(Vec3::new(x, 0., 0.), Vec3::X, Vec3::Y).map_err(e)?;
        Ok(Section::new(Profile::outline(segs), frame))
    };
    loft(&[section(265.)?, section(235.)?], true, f).map_err(|x| format!("{f}: {}", e(x)))
}

// The pad's wall, as the reference has it: each half cubic in its sweep round the pad, its knots
// clamped at 0 and 1, and straight across from the face, x = 265, to the row at x = `*_X`; the
// control points as (y, z).
const UPPER_X: f64 = 253.022393524574;
const LOWER_X: f64 = 249.474957445075;
const UPPER_KNOTS: [f64; 19] = [
    0.0,
    0.0312852238778471,
    0.062572167927938,
    0.0938615680648041,
    0.125154461020613,
    0.187639063834718,
    0.250163350851321,
    0.312676024930951,
    0.375203213024804,
    0.499999987612804,
    0.624796769434954,
    0.687323960949153,
    0.749836640028698,
    0.812360924625535,
    0.87484553212767,
    0.906138425982482,
    0.937427828440988,
    0.96871477481108,
    1.0,
];
const UPPER_0: [[f64; 2]; 21] = [
    [320.0, -185.0],
    [320.0, -181.553873380609],
    [319.468740086191, -174.650206303115],
    [317.121029796681, -164.542929840848],
    [313.338221089716, -154.877917817003],
    [306.609731639393, -142.805775948232],
    [295.45403872366, -129.444625861151],
    [279.091645459483, -116.585579865118],
    [260.737863388785, -106.797471293405],
    [234.611407530338, -97.6768140192672],
    [200.000007878536, -93.2166920302907],
    [165.388591929952, -97.6767816680381],
    [139.262158806419, -106.797503575485],
    [120.908339460624, -116.585547308495],
    [104.54600180233, -129.444659856673],
    [93.3902456711214, -142.805760081223],
    [86.6617780699985, -154.877914118387],
    [82.8789676739399, -164.54292646236],
    [80.5312799534639, -174.650208260201],
    [79.9999999999962, -181.553873321195],
    [80.0, -185.0],
];
const UPPER_1: [[f64; 2]; 21] = [
    [320.627719756503, -185.0],
    [320.627719756503, -181.521988966536],
    [320.091479837956, -174.553892407699],
    [317.722444349524, -164.355590755772],
    [313.907217206619, -154.608282024276],
    [307.125273235543, -142.440886089303],
    [295.891483747828, -128.98813710202],
    [279.434005651812, -116.055617798674],
    [260.988986411111, -106.219478073885],
    [234.74719172515, -97.0590775715708],
    [200.000009267014, -92.5823203571606],
    [165.25280461642, -97.0590489235488],
    [139.011037547956, -106.219506186744],
    [120.565980561465, -116.05558764396],
    [104.108551960033, -128.988169723214],
    [92.8747093554645, -142.440867205948],
    [86.0927818780226, -154.608278703567],
    [82.2775532362538, -164.355587364208],
    [79.9085396044721, -174.553893514098],
    [79.3722802434931, -181.521988736006],
    [79.3722802434966, -185.000000000113],
];
const LOWER_KNOTS: [f64; 19] = [
    0.0,
    0.0312852717587068,
    0.0625722581129045,
    0.0938616943313487,
    0.125154615346231,
    0.18763926048403,
    0.25016355655457,
    0.312676215748959,
    0.375203394104956,
    0.499999987734187,
    0.624796588508212,
    0.687323770250261,
    0.749836434384043,
    0.812360728103339,
    0.874845377852203,
    0.906138299766889,
    0.937427738278131,
    0.968714726935152,
    1.0,
];
const LOWER_0: [[f64; 2]; 21] = [
    [80.0, -185.0],
    [80.0, -188.444458820055],
    [80.5307276423454, -195.344692445335],
    [82.8762586973626, -205.447662916756],
    [86.65605066834, -215.109622791562],
    [93.3802306339747, -227.17960087012],
    [104.531380783957, -240.5413027402],
    [120.891754092686, -253.403835067923],
    [139.246798948678, -263.196085535988],
    [165.378249149406, -272.321494052482],
    [199.999992410938, -276.784434319928],
    [234.621750863059, -272.321526570073],
    [260.753179364584, -263.196053033058],
    [279.108260995938, -253.403867642101],
    [295.468578425414, -240.541268990826],
    [306.619792554405, -227.179616075641],
    [313.343950093865, -215.109626510956],
    [317.123743850099, -205.447666274788],
    [319.469252338488, -195.344690373127],
    [320.0, -188.444458854034],
    [320.0, -185.0],
];
const LOWER_1: [[f64; 2]; 21] = [
    [79.1863669964216, -185.0],
    [79.1863669964216, -188.485766717268],
    [79.7235430682103, -195.469470264818],
    [82.0966902665334, -205.690378587953],
    [85.9184717115804, -215.458983790522],
    [92.7119019517255, -227.652420858491],
    [103.964255829718, -241.132877388076],
    [120.447881873909, -254.090685778358],
    [138.921208576263, -263.945226538755],
    [165.202196562182, -273.122179093993],
    [199.999990612464, -277.606694595625],
    [234.797807490732, -273.122206810906],
    [261.078767452633, -263.945199442526],
    [279.552131534605, -254.09071523054],
    [296.035709629588, -241.132845427665],
    [307.288114387075, -227.652439972555],
    [314.081529156752, -215.458987013781],
    [317.903312130358, -205.690381966016],
    [320.276437686862, -195.469469292284],
    [320.813633003578, -188.485766972621],
    [320.813633003578, -184.999999999999],
];
