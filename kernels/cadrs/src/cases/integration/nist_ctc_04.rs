//! NIST's Complex Test Case 4, a machined plate, built feature by feature from numbers read off
//! the reference (none at run time).
//!
//! A flange 30 thick (z = 0 to 30) on an outline that tapers toward +y, its corners rounded to
//! 25, ringed by thirty bolt holes countersunk at 45°, with two dowel holes drilled from below
//! and two pockets cut 15.811 into its top, their corners rounded to 5 and the rims of their
//! floors filleted to 5. Under it a body 40 deep, the outline moved 55 in, its corners rounded to
//! 13, its root against the flange filleted to 5 and the rim of its floor rounded to 5; a slot
//! 50 wide in from its front wall to a round end, the rim of its ceiling rounded to 2.5, and two
//! six-sided pockets cut from below, their ceilings' rims filleted to 5 and their mouths
//! chamfered by 5. Under the body two bosses (z = −40 to −90) with upright corners of 4 and roots
//! filleted to 4, a groove 25 wide with a round top along both, six holes drilled up into each
//! and a cross hole through each; and two more with a round end, roots filleted to 5, cut off by
//! a face leaning 22° from the body's floor, each drilled square to that face (two plain holes,
//! two counterbored). Every drilled hole ends in a 118° point.
//!
//! Each outline is a sketch of lines and arcs extruded, each hole its meridian revolved, and
//! every round cadrs's Fillet of an edge picked by a point on it, which runs on along the edges
//! tangent to it; the mouths' chamfers are one Chamfer of all their edges.
use crate::bench::{block, cut_each, cylinder, extrude, p3, union, union_each, v3, P3, V3};
use crate::shared::chamfer::chamfer;
use crate::shared::fillet::{fillet, rounded_polygon};
use crate::shared::integration::Path;
use crate::Refusal;
use cadrs_kernel::{Axis, BodyId, ChamferSpec, DefaultKernel, Loop, Pick, Plane, Profile};

const X: V3 = V3::new(1.0, 0.0, 0.0);
const Y: V3 = V3::new(0.0, 1.0, 0.0);
const Z: V3 = V3::new(0.0, 0.0, 1.0);

/// `body` with the edge through each of `points`, and the edges tangent to it, rounded to
/// `radius` in one Fillet; `what` names the round, should the kernel decline it.
fn rounded(k: &mut DefaultKernel, body: BodyId, points: &[P3], radius: f64, what: &str) -> Result<BodyId, Refusal> {
    let mut edges = Vec::new();
    for &p in points {
        edges.push(k.edge_at(body, p)?);
    }
    fillet(k, body, &edges, radius).map_err(|e| Refusal::from(format!("{what}: {e}")))
}

/// The polyline through `points` (distance from the axis, distance along it) closed and turned
/// a whole turn about the line through `foot` along `axis` (a unit vector); `side` is any unit
/// vector square to it.
fn turned(k: &mut DefaultKernel, foot: P3, axis: V3, side: V3, points: &[(f64, f64)]) -> Result<BodyId, Refusal> {
    let mut path = Path::new(foot, side, axis, points[0]);
    for &to in &points[1..] {
        path = path.line(to);
    }
    path.turned(k, Axis::new(foot, axis))
}

/// The polygon through `corners` (anticlockwise) with every corner rounded to `r`, on the plane
/// z = `h`, extruded `depth` up.
fn plan(k: &mut DefaultKernel, h: f64, corners: &[(f64, f64)], r: f64, depth: f64) -> Result<BodyId, Refusal> {
    let curves = rounded_polygon(corners, &vec![r; corners.len()]);
    extrude(k, &Profile::of(Plane::xy(h), vec![Loop::new(curves)]), depth)
}

/// The corners of a plan symmetric about x = 0, from those of its +x side going up.
fn sides(right: &[(f64, f64)]) -> Vec<(f64, f64)> {
    right.iter().copied().chain(right.iter().rev().map(|q| (-q.0, q.1))).collect()
}

/// The outline a convex polygon of `centres` (anticlockwise) grows to at distance `r`, its
/// corners rounded, on the plane z = `h`, and the middle of its first straight run.
fn grown(h: f64, centres: &[(f64, f64)], r: f64) -> (Path, P3) {
    let n = centres.len();
    let out = |k: usize| {
        let (a, b) = (centres[k % n], centres[(k + 1) % n]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dy);
        (dy / l, -dx / l)
    };
    let off = |c: (f64, f64), d: (f64, f64)| (c.0 + r * d.0, c.1 + r * d.1);
    let start = off(centres[0], out(0));
    let end = off(centres[1], out(0));
    let mut path = Path::new(p3(0.0, 0.0, h), X, Y, start);
    for k in 0..n {
        let b = centres[(k + 1) % n];
        path = path.line(off(b, out(k))).arc(b, off(b, out(k + 1)));
    }
    (path, p3(0.5 * (start.0 + end.0), 0.5 * (start.1 + end.1), h))
}

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    // The flange: its outline extruded from z = 0 to 30, the sides from (±250, 400) leaning in
    // to (±175, 530), every corner rounded to 25.
    let flange = plan(k, 0.0, &sides(&[(250.0, 0.0), (250.0, 400.0), (175.0, 530.0), (175.0, 780.0)]), 25.0, 30.0)?;

    let mut cuts = Vec::new();
    // thirty bolt holes of radius 7, countersunk at 45° from z = 27
    let bolts: [(f64, f64); 15] = [
        (230.0, 60.0), (230.0, 135.0), (230.0, 210.0), (230.0, 285.0), (230.0, 360.0), (207.0, 435.0),
        (169.0, 500.0), (155.0, 560.0), (155.0, 635.0), (155.0, 710.0), (110.0, 760.0), (35.0, 760.0),
        (185.0, 20.0), (110.0, 20.0), (35.0, 20.0),
    ];
    for (bx, by) in bolts {
        for s in [1.0, -1.0] {
            let hole = [(0.0, -1.0), (7.0, -1.0), (7.0, 27.0), (11.0, 31.0), (0.0, 31.0)];
            cuts.push(turned(k, p3(s * bx, by, 0.0), Z, X, &hole)?);
        }
    }
    // two dowel holes of radius 6.05, drilled 15 deep from below to a 118° point
    let point = |r: f64| r / 59f64.to_radians().tan();
    for (dx, dy) in [(223.588, 25.0), (-148.588, 752.095)] {
        let hole = [(0.0, -1.0), (6.05, -1.0), (6.05, 15.0), (0.0, 15.0 + point(6.05))];
        cuts.push(turned(k, p3(dx, dy, 0.0), Z, X, &hole)?);
    }
    // The two pockets in the top, from their floor at z = 14.189 up past the top, their upright
    // corners rounded to 5.
    let floor = 14.189;
    // Their outer walls lean at the flange's slope (130 in 75) through (±115, 491.987169669).
    let pocket = [(180.0, 87.702), (180.0, 491.987169669 - 65.0 * 130.0 / 75.0), (115.0, 491.987169669), (115.0, 687.702)];
    for sx in [1.0, -1.0] {
        let mut corners: Vec<(f64, f64)> = pocket.iter().map(|q| (sx * q.0, q.1)).collect();
        corners.extend([(sx * 40.0, 687.702), (sx * 40.0, 87.702)]);
        if sx < 0.0 {
            corners.reverse();
        }
        cuts.push(plan(k, floor, &corners, 5.0, 17.0)?);
    }
    let plate = cut_each(k, flange, &cuts)?;
    // the rims of the pockets' floors filleted to 5 all round
    let rims = [p3(180.0, 235.0, floor), p3(-180.0, 235.0, floor)];
    let plate = rounded(k, plate, &rims, 5.0, "the top pockets' floor rims")?;

    // The body under the flange: its wall's outline from z = −40 up into the plate, its root
    // filleted to 5 against the flange's underside and the rim of its floor rounded to 5.
    // Its plan is the flange's moved 55 in, its corners rounded to 13.
    let leaning = |x: f64| {
        // the flange's leaning side moved 55 in, at `x`
        let l = 75f64.hypot(130.0);
        400.0 - 75.0 * 55.0 / l + 130.0 * (250.0 - 130.0 * 55.0 / l - x) / 75.0
    };
    let wall = [(195.0, 55.0), (195.0, leaning(195.0)), (120.0, leaning(120.0)), (120.0, 725.0)];
    let body = plan(k, -40.0, &sides(&wall), 13.0, 45.0)?;
    let part = union(k, plate, body)?;
    let part = rounded(k, part, &[p3(195.0, 200.0, 0.0)], 5.0, "the body's root")?;
    let part = rounded(k, part, &[p3(195.0, 200.0, -40.0)], 5.0, "the body's floor rim")?;

    // The slot into the body from its wall y = 55: 50 wide, to a round end about (0, 205), its
    // ceiling at z = −14.875.
    let slot = Path::new(p3(0.0, 0.0, -14.875), X, Y, (25.0, 45.0))
        .line((25.0, 205.0))
        .turn((0.0, 205.0), 180.0)
        .line((-25.0, 45.0))
        .line((25.0, 45.0))
        .extruded(k, -Z, 30.0)?;
    // The two pockets cut from below: six-sided, their walls 5 out from the ceiling's flat with
    // rounded corners, the ceiling at z = −13.75.
    let right = [(84.0, 278.0), (149.0, 278.0), (149.0, 337.1767832), (128.4136805, 398.0), (104.5863195, 398.0), (84.0, 337.1767832)];
    let left: Vec<(f64, f64)> = right.iter().rev().map(|q| (-q.0, q.1)).collect();
    let mut cuts = vec![slot];
    let mut ceilings = Vec::new();
    for centres in [&right[..], &left[..]] {
        let (path, on) = grown(-13.75, centres, 5.0);
        cuts.push(path.extruded(k, -Z, 30.0)?);
        ceilings.push(on);
    }
    let part = cut_each(k, part, &cuts)?;
    // the rim of the slot's ceiling rounded to 2.5, the pockets' ceilings filleted to 5 and
    // their mouths (every edge of each, in the body's floor) chamfered by 5
    let part = rounded(k, part, &[p3(25.0, 130.0, -14.875)], 2.5, "the slot's ceiling rim")?;
    let part = rounded(k, part, &ceilings, 5.0, "the lower pockets' ceiling rims")?;
    let mouth = |p: &P3| (p.z + 40.0).abs() < 1e-7 && p.x.abs() > 78.0 && p.x.abs() < 155.0 && p.y > 272.0 && p.y < 404.0;
    let mouths = k.edges_where(part, &|e| mouth(&e.start) && mouth(&e.mid) && mouth(&e.end))?;
    let part = chamfer(k, part, &mouths, ChamferSpec::EqualDistance(5.0))?;

    // The two bosses under the body (z = −40 to −90): 80 by 150 with upright corners of radius
    // 4, their roots filleted to 4.
    let (mut bosses, mut roots) = (Vec::new(), Vec::new());
    for y0 in [305.0, 505.0] {
        let corners = [(-36.0, y0 + 4.0), (36.0, y0 + 4.0), (36.0, y0 + 146.0), (-36.0, y0 + 146.0)];
        let (path, on) = grown(-90.0, &corners, 4.0);
        bosses.push(path.extruded(k, Z, 52.0)?);
        roots.push(p3(on.x, on.y, -40.0));
    }
    let part = union_each(k, part, &bosses)?;
    let part = rounded(k, part, &roots, 4.0, "the bosses' roots")?;
    // A groove along y through both, 25 wide with a round top about z = −65; six holes of radius
    // 3.325 drilled 25 up from the bottom of each; and a cross hole of radius 5 through each.
    let mut cuts = vec![
        block(k, p3(-12.5, 295.0, -95.0), p3(12.5, 665.0, -65.0))?,
        cylinder(k, p3(0.0, 295.0, -65.0), Y, 12.5, 370.0)?,
    ];
    for y0 in [305.0, 505.0] {
        for dy in [30.0, 75.0, 120.0] {
            for sx in [1.0, -1.0] {
                let hole = [(0.0, -91.0), (3.325, -91.0), (3.325, -65.0), (0.0, -65.0 + point(3.325))];
                cuts.push(turned(k, p3(sx * 26.25, y0 + dy, 0.0), Z, X, &hole)?);
            }
        }
        cuts.push(cylinder(k, p3(-45.0, y0 + 97.5, -78.0), X, 5.0, 90.0)?);
    }
    let part = cut_each(k, part, &cuts)?;

    // The two wedge bosses under the body: 60 wide about x = ±95 with a round end about
    // (±95, 105), their roots filleted to 5; their underside is one plane, 22° off level, that
    // meets the body's floor along y = 225.
    let (mut wedges, mut roots) = (Vec::new(), Vec::new());
    for sx in [1.0, -1.0] {
        let c = sx * 95.0;
        wedges.push(
            Path::new(p3(0.0, 0.0, -110.0), X, Y, (c + 30.0, 105.0))
                .line((c + 30.0, 240.0))
                .line((c - 30.0, 240.0))
                .line((c - 30.0, 105.0))
                .turn((c, 105.0), 180.0)
                .extruded(k, Z, 72.0)?,
        );
        roots.extend([p3(c + 30.0, 170.0, -40.0), p3(c, 240.0, -40.0)]);
    }
    let part = union_each(k, part, &wedges)?;
    let part = rounded(k, part, &roots, 5.0, "the wedge bosses' roots")?;
    // Everything under the leaning plane and under z = −40 cut away; then into that face,
    // square to it: two holes of radius 5.1 drilled 30 deep, and two of radius 6 drilled 40
    // deep and counterbored to radius 10 for 20.
    let tilt = 22f64.to_radians();
    let up = v3(0.0, -tilt.sin(), tilt.cos());
    let line_at = |y: f64| -40.0 - (225.0 - y) * tilt.tan();
    let mut cuts = Vec::new();
    for sx in [1.0, -1.0] {
        let c = sx * 95.0;
        cuts.push(
            Path::new(p3(c - 40.0, 0.0, 0.0), Y, Z, (50.0, line_at(50.0)))
                .line((225.0, -40.0))
                .line((260.0, -40.0))
                .line((260.0, -130.0))
                .line((50.0, -130.0))
                .line((50.0, line_at(50.0)))
                .extruded(k, X, 80.0)?,
        );
        let plain = [(0.0, -5.0), (5.1, -5.0), (5.1, 30.0), (0.0, 30.0 + point(5.1))];
        let bored = [(0.0, -5.0), (10.0, -5.0), (10.0, 20.0), (6.0, 20.0), (6.0, 40.0), (0.0, 40.0 + point(6.0))];
        for (y, section) in [(105.0, &plain[..]), (132.8155164, &bored[..]), (165.2669507, &bored[..]), (193.0824663, &plain[..])] {
            cuts.push(turned(k, p3(c, y, line_at(y)), up, X, section)?);
        }
    }
    cut_each(k, part, &cuts)
}
