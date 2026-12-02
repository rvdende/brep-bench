//! NIST's Complex Test Case 4, a machined plate, built from its features with the dimensions read
//! off the reference.
//!
//! A flange 30 thick (z = 0 to 30) on an outline that tapers toward +y, ringed by thirty
//! countersunk bolt holes, with two dowel holes drilled from below and two pockets cut into its
//! top, their floors filleted. Under it a boss 40 deep, its foot filleted against the flange and
//! its bottom edge rounded, with a slot in from its front wall (the roof's edges rounded) and two
//! six-sided pockets cut from below (floors filleted, mouths chamfered). Under the boss two
//! blocks with filleted feet, a round-roofed groove through both, drilled holes and a cross hole
//! each; and two wedge blocks with filleted feet whose underside is a plane 22 degrees off level,
//! drilled square to it (two plain holes and two counterbored ones each).
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{
    boolean_operation_nary, extrude_profile_brep, fillet_edges, make_arc, make_box_brep, make_cylinder_brep,
    make_line, revolve_profile_brep, BooleanOperation, BrepSolid, NurbsCurve, Vec3,
};
use std::f64::consts::TAU;

/// A closed outline of straight pieces and arcs in the plane through `o` spanned by the unit
/// vectors `u` and `v`, from point to point in (u, v) coordinates.
struct Path {
    o: Vec3,
    u: Vec3,
    v: Vec3,
    at: (f64, f64),
    curves: Vec<NurbsCurve>,
}

impl Path {
    fn new(o: Vec3, u: Vec3, v: Vec3, start: (f64, f64)) -> Self {
        Path { o, u, v, at: start, curves: Vec::new() }
    }

    fn point(&self, (a, b): (f64, f64)) -> Vec3 {
        self.o.add(self.u.scale(a)).add(self.v.scale(b))
    }

    /// Straight to `to`.
    fn line(mut self, to: (f64, f64)) -> Result<Self, Refusal> {
        self.curves.push(make_line(self.point(self.at), self.point(to))?);
        self.at = to;
        Ok(self)
    }

    /// Round `centre` to `to`, the shorter way.
    fn arc(mut self, centre: (f64, f64), to: (f64, f64)) -> Result<Self, Refusal> {
        let (f, g) = ((self.at.0 - centre.0, self.at.1 - centre.1), (to.0 - centre.0, to.1 - centre.1));
        let (r, a, b) = (f.0.hypot(f.1), f.1.atan2(f.0), g.1.atan2(g.0));
        let c = self.point(centre);
        if f.0 * g.1 - f.1 * g.0 > 0.0 {
            let b = if b <= a { b + TAU } else { b };
            self.curves.push(make_arc(c, self.u, self.v, r, a, b)?);
        } else {
            let a = if a <= b { a + TAU } else { a };
            self.curves.push(make_arc(c, self.u, self.v, r, b, a)?.reversed()?);
        }
        self.at = to;
        Ok(self)
    }

    /// The outline extruded `depth` along `along`.
    fn extruded(self, along: Vec3, depth: f64) -> Result<BrepSolid, Refusal> {
        Ok(extrude_profile_brep(&self.curves, along, depth)?)
    }
}


/// The polyline through `points` (r, z) closed and turned a whole turn about the vertical line
/// through `foot`.
fn turned(foot: Vec3, points: &[(f64, f64)]) -> Result<BrepSolid, Refusal> {
    let at = |(r, z): (f64, f64)| p(foot.x + r, foot.y, z);
    let mut section = Vec::new();
    for k in 0..points.len() {
        section.push(make_line(at(points[k]), at(points[(k + 1) % points.len()]))?);
    }
    Ok(revolve_profile_brep(&section, foot, p(0.0, 0.0, 1.0), TAU)?)
}

/// The polyline through `points` (distance from the axis, distance along it) closed and turned a
/// whole turn about the line through `foot` along `axis` (a unit vector); `side` is any unit
/// vector square to it.
fn turned_about(foot: Vec3, axis: Vec3, side: Vec3, points: &[(f64, f64)]) -> Result<BrepSolid, Refusal> {
    let at = |(r, t): (f64, f64)| foot.add(side.scale(r)).add(axis.scale(t));
    let mut section = Vec::new();
    for k in 0..points.len() {
        section.push(make_line(at(points[k]), at(points[(k + 1) % points.len()]))?);
    }
    Ok(revolve_profile_brep(&section, foot, axis, TAU)?)
}

/// The top pocket on the side `sx` (+1 or −1) as a cutter from its floor up past the top, its
/// upright corners rounded by 5, and a point on each edge of its floor.
fn pocket(sx: f64) -> Result<(BrepSolid, Vec<Vec3>), Refusal> {
    let m = |xx: f64, yy: f64| (sx * xx, yy);
    let start = m(45.0, 87.702);
    let pieces: [(Option<(f64, f64)>, (f64, f64)); 12] = [
        (None, m(175.0, 87.702)),
        (Some(m(175.0, 92.702)), m(180.0, 92.702)),
        (None, m(180.0, 377.9816157)),
        (Some(m(175.0, 377.9816157)), m(179.3309279, 380.4802279)),
        (None, m(115.6690721, 490.8274447)),
        (Some(m(120.0, 493.326057)), m(115.0, 493.326057)),
        (None, m(115.0, 682.702)),
        (Some(m(110.0, 682.702)), m(110.0, 687.702)),
        (None, m(45.0, 687.702)),
        (Some(m(45.0, 682.702)), m(40.0, 682.702)),
        (None, m(40.0, 92.702)),
        (Some(m(45.0, 92.702)), start),
    ];
    let floor = 14.189;
    let mut path = Path::new(p(0.0, 0.0, floor), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0), start);
    let (mut at, mut points) = (start, Vec::new());
    for (centre, to) in pieces {
        match centre {
            None => {
                points.push(p(0.5 * (at.0 + to.0), 0.5 * (at.1 + to.1), floor));
                path = path.line(to)?;
            }
            Some(c) => {
                // the arc's middle: from the centre toward the middle of its chord (or away,
                // the same thing for these short arcs), at its radius
                let (mx, my) = (0.5 * (at.0 + to.0) - c.0, 0.5 * (at.1 + to.1) - c.1);
                let (r, l) = ((at.0 - c.0).hypot(at.1 - c.1), mx.hypot(my));
                points.push(p(c.0 + mx * r / l, c.1 + my * r / l, floor));
                path = path.arc(c, to)?;
            }
        }
        at = to;
    }
    Ok((path.extruded(p(0.0, 0.0, 1.0), 17.0)?, points))
}

/// A closed outline symmetric about x = 0, from its +x half: pieces from (0, y of `start`) up the
/// +x side to x = 0 again, each a straight run or a short arc about a centre. Gives the path in
/// the plane z = `h` and a point on every edge.
fn mirrored(h: f64, start: (f64, f64), half: &[(Option<(f64, f64)>, (f64, f64))]) -> Result<(Path, Vec<Vec3>), Refusal> {
    let mut pieces: Vec<(Option<(f64, f64)>, (f64, f64))> = half.to_vec();
    // the −x half: the same pieces mirrored, run backwards
    let mut pts = vec![start];
    pts.extend(half.iter().map(|q| q.1));
    for k in (0..half.len()).rev() {
        let m = |q: (f64, f64)| (-q.0, q.1);
        pieces.push((half[k].0.map(m), m(pts[k])));
    }
    // start one piece on, so that the straight run through `start` is one piece, and join every
    // two straight pieces in line (across x = 0) into one
    let first = pieces.remove(0);
    pieces.push(first);
    let start = first.1;
    let mut joined: Vec<(Option<(f64, f64)>, (f64, f64))> = Vec::new();
    let mut from = start;
    for (k, &(centre, to)) in pieces.iter().enumerate() {
        let next_line_on = pieces.get(k + 1).is_some_and(|n| {
            centre.is_none() && n.0.is_none() && ((to.0 - from.0) * (n.1 .1 - to.1) - (to.1 - from.1) * (n.1 .0 - to.0)).abs() < 1e-9
        });
        if !next_line_on {
            joined.push((centre, to));
            from = to;
        }
    }
    let pieces = joined;
    let mut path = Path::new(p(0.0, 0.0, h), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0), start);
    let (mut at, mut points) = (start, Vec::new());
    for (centre, to) in pieces {
        if (at.0 - to.0).hypot(at.1 - to.1) < 1e-9 {
            continue;
        }
        match centre {
            None => {
                points.push(p(0.5 * (at.0 + to.0), 0.5 * (at.1 + to.1), h));
                path = path.line(to)?;
            }
            Some(c) => {
                let (mx, my) = (0.5 * (at.0 + to.0) - c.0, 0.5 * (at.1 + to.1) - c.1);
                let (r, l) = ((at.0 - c.0).hypot(at.1 - c.1), mx.hypot(my));
                points.push(p(c.0 + mx * r / l, c.1 + my * r / l, h));
                path = path.arc(c, to)?;
            }
        }
        at = to;
    }
    Ok((path, points))
}

/// The outline a convex polygon of `centres` (anticlockwise) grows to at distance `r`, corners
/// rounded, in the plane z = `h`: the path, and a point on every edge (each straight run, then
/// the arc after it).
fn grown(h: f64, centres: &[(f64, f64)], r: f64) -> Result<(Path, Vec<Vec3>), Refusal> {
    let n = centres.len();
    let out = |k: usize| {
        let (a, b) = (centres[k % n], centres[(k + 1) % n]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dy);
        (dy / l, -dx / l)
    };
    let off = |c: (f64, f64), d: (f64, f64)| (c.0 + r * d.0, c.1 + r * d.1);
    let start = off(centres[0], out(0));
    let mut path = Path::new(p(0.0, 0.0, h), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0), start);
    let mut points = Vec::new();
    for k in 0..n {
        let (a, b) = (centres[k], centres[(k + 1) % n]);
        let (d0, d1) = (out(k), out(k + 1));
        let (from, to) = (off(a, d0), off(b, d0));
        points.push(p(0.5 * (from.0 + to.0), 0.5 * (from.1 + to.1), h));
        path = path.line(to)?;
        let (mx, my) = (d0.0 + d1.0, d0.1 + d1.1);
        let l = mx.hypot(my);
        points.push(p(b.0 + r * mx / l, b.1 + r * my / l, h));
        path = path.arc(b, off(b, d1))?;
    }
    Ok((path, points))
}

pub fn build() -> Result<BrepSolid, Refusal> {
    let (x, y, z) = (p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0), p(0.0, 0.0, 1.0));
    // The flange: its outline extruded from z = 0 to 30.
    let mut outline = Path::new(p(0.0, 0.0, 0.0), x, y, (225.0, 0.0));
    for s in [1.0, -1.0] {
        // up the +x side, then (mirrored, run backwards) down the −x side
        let m = |xx: f64, yy: f64| (s * xx, yy);
        let side: [(Option<(f64, f64)>, (f64, f64)); 8] = [
            (Some(m(225.0, 25.0)), m(250.0, 25.0)),
            (None, m(250.0, 393.3055633)),
            (Some(m(225.0, 393.3055633)), m(246.6546397, 405.7986246)),
            (None, m(178.3453603, 524.2013754)),
            (Some(m(200.0, 536.6944367)), m(175.0, 536.6944367)),
            (None, m(175.0, 755.0)),
            (Some(m(150.0, 755.0)), m(150.0, 780.0)),
            (None, m(-150.0, 780.0)),
        ];
        if s > 0.0 {
            for (c, to) in side {
                outline = match c { Some(c) => outline.arc(c, to)?, None => outline.line(to)? };
            }
        } else {
            // from (−150, 780) back down to (−225, 0): the same pieces in reverse
            let pts: Vec<(f64, f64)> = std::iter::once(m(225.0, 0.0)).chain(side.iter().map(|q| q.1)).collect();
            for k in (0..7).rev() {
                let to = pts[k];
                outline = match side[k].0 { Some(c) => outline.arc(c, to)?, None => outline.line(to)? };
            }
            outline = outline.line((225.0, 0.0))?;
        }
    }
    let flange = outline.extruded(z, 30.0)?;

    let mut cuts = vec![flange];
    // thirty bolt holes of radius 7, countersunk at 45 degrees from z = 27
    let bolts: [(f64, f64); 15] = [
        (230.0, 60.0), (230.0, 135.0), (230.0, 210.0), (230.0, 285.0), (230.0, 360.0), (207.0, 435.0),
        (169.0, 500.0), (155.0, 560.0), (155.0, 635.0), (155.0, 710.0), (110.0, 760.0), (35.0, 760.0),
        (185.0, 20.0), (110.0, 20.0), (35.0, 20.0),
    ];
    for (bx, by) in bolts {
        for s in [1.0, -1.0] {
            cuts.push(turned(p(s * bx, by, 0.0), &[(0.0, -1.0), (7.0, -1.0), (7.0, 27.0), (11.0, 31.0), (0.0, 31.0)])?);
        }
    }
    // two dowel holes of radius 6.05, drilled 15 deep from below to a 118 degree point
    for (dx, dy) in [(223.588, 25.0), (-148.588, 752.095)] {
        cuts.push(turned(p(dx, dy, 0.0), &[(0.0, -1.0), (6.05, -1.0), (6.05, 15.0), (0.0, 15.0 + 6.05 / 59f64.to_radians().tan())])?);
    }
    let mut floors = Vec::new();
    for sx in [1.0, -1.0] {
        let (cutter, points) = pocket(sx)?;
        cuts.push(cutter);
        floors.extend(points);
    }
    let plate = boolean_operation_nary(&cuts, BooleanOperation::Subtract)?;
    // the pockets' floors filleted by 5 all round
    let plate = fillet_edges(&plate, &floors, None, 5.0, false, None)?;

    // The boss under the flange: its wall's outline from z = −40 up into the plate, the foot
    // filleted by 5 against the flange's underside and the bottom edge rounded by 5.
    let wall: [(Option<(f64, f64)>, (f64, f64)); 9] = [
        (None, (182.0, 55.0)),
        (Some((182.0, 68.0)), (195.0, 68.0)),
        (None, (195.0, 381.7911321)),
        (Some((182.0, 381.7911321)), (193.2604126, 388.287524)),
        (None, (121.7395874, 512.2569544)),
        (Some((133.0, 518.7533463)), (120.0, 518.7533463)),
        (None, (120.0, 712.0)),
        (Some((107.0, 712.0)), (107.0, 725.0)),
        (None, (0.0, 725.0)),
    ];
    let (outline, at_bottom) = mirrored(-40.0, (0.0, 55.0), &wall)?;
    let boss = outline.extruded(z, 45.0)?;
    let with_boss = boolean_operation_nary(&[plate, boss], BooleanOperation::Union)?;
    let at_foot: Vec<Vec3> = at_bottom.iter().map(|q| p(q.x, q.y, 0.0)).collect();
    let footed = fillet_edges(&with_boss, &at_foot, None, 5.0, false, None)?;
    let rounded = fillet_edges(&footed, &at_bottom, None, 5.0, false, None)?;

    // The slot into the boss from its wall y = 55: 50 wide, to a round end about (0, 205), its
    // roof at z = −14.875; the roof's edges are then rounded by 2.5.
    let slot = Path::new(p(0.0, 0.0, -14.875), x, y, (25.0, 45.0))
        .line((25.0, 205.0))?
        .arc((0.0, 205.0), (0.0, 230.0))?
        .arc((0.0, 205.0), (-25.0, 205.0))?
        .line((-25.0, 45.0))?
        .line((25.0, 45.0))?
        .extruded(z.scale(-1.0), 30.0)?;
    // The two pockets cut from below: six-sided, walls 5 out from the floor's outline with
    // rounded corners, the floor at z = −13.75.
    let right = [(84.0, 278.0), (149.0, 278.0), (149.0, 337.1767832), (128.4136805, 398.0), (104.5863195, 398.0), (84.0, 337.1767832)];
    let left: Vec<(f64, f64)> = right.iter().rev().map(|q| (-q.0, q.1)).collect();
    let mut cuts = vec![rounded, slot];
    let (mut floors, mut mouths) = (Vec::new(), Vec::new());
    for centres in [&right[..], &left[..]] {
        let (outline, points) = grown(-13.75, centres, 5.0)?;
        cuts.push(outline.extruded(z.scale(-1.0), 30.0)?);
        mouths.extend(points.iter().map(|q| p(q.x, q.y, -40.0)));
        floors.extend(points);
    }
    let cut = boolean_operation_nary(&cuts, BooleanOperation::Subtract)?;
    let roofed = fillet_edges(&cut, &[p(25.0, 130.0, -14.875), p(-25.0, 130.0, -14.875), p(0.0, 230.0, -14.875)], None, 2.5, false, None)?;
    // the pockets' floors filleted by 5 and their mouths chamfered by 5
    let floored = fillet_edges(&roofed, &floors, None, 5.0, false, None)?;
    let chamfered = fillet_edges(&floored, &mouths, None, 5.0, true, None)?;

    // The two blocks under the boss (z = −40 to −90): 80 by 150 with upright corners of radius 4,
    // their feet filleted by 4; a groove along y through both, 25 wide with a round roof about
    // z = −65; six holes of radius 3.325 drilled 25 up from the bottom of each; and a cross hole
    // of radius 5 through each along x.
    let mut blocks = vec![chamfered];
    let mut feet = Vec::new();
    for y0 in [305.0, 505.0] {
        let (outline, points) = grown(-90.0, &[(-36.0, y0 + 4.0), (36.0, y0 + 4.0), (36.0, y0 + 146.0), (-36.0, y0 + 146.0)], 4.0)?;
        blocks.push(outline.extruded(z, 52.0)?);
        feet.extend(points.iter().map(|q| p(q.x, q.y, -40.0)));
    }
    let blocked = boolean_operation_nary(&blocks, BooleanOperation::Union)?;
    let blocked = fillet_edges(&blocked, &feet, None, 4.0, false, None)?;
    let mut cuts = vec![blocked];
    cuts.push(make_box_brep(p(-12.5, 295.0, -95.0), 25.0, 370.0, 30.0)?);
    cuts.push(make_cylinder_brep(p(0.0, 295.0, -65.0), y, 12.5, 370.0)?);
    let tip = -65.0 + 3.325 / 59f64.to_radians().tan();
    for y0 in [305.0, 505.0] {
        for dy in [30.0, 75.0, 120.0] {
            for sx in [1.0, -1.0] {
                cuts.push(turned(p(sx * 26.25, y0 + dy, 0.0), &[(0.0, -91.0), (3.325, -91.0), (3.325, -65.0), (0.0, tip)])?);
            }
        }
        cuts.push(make_cylinder_brep(p(-45.0, y0 + 97.5, -78.0), x, 5.0, 90.0)?);
    }
    let drilled = boolean_operation_nary(&cuts, BooleanOperation::Subtract)?;

    // The two wedge blocks under the boss: 60 wide about x = ±95 with a round end about
    // (±95, 105), their feet filleted by 5; their underside is one plane, 22 degrees off level,
    // that meets the boss's underside along y = 225. Into that face, square to it: two holes of
    // radius 5.1 drilled 30 deep, and two of radius 6 drilled 40 deep and counterbored to
    // radius 10 for 20.
    let mut wedges = vec![drilled];
    let mut feet = Vec::new();
    for sx in [1.0, -1.0] {
        let c = sx * 95.0;
        wedges.push(
            Path::new(p(0.0, 0.0, -110.0), x, y, (c + 30.0, 105.0))
                .line((c + 30.0, 240.0))?
                .line((c - 30.0, 240.0))?
                .line((c - 30.0, 105.0))?
                .arc((c, 105.0), (c, 75.0))?
                .arc((c, 105.0), (c + 30.0, 105.0))?
                .extruded(z, 72.0)?,
        );
        // (the round end is one edge: one point on it)
        feet.extend([p(c + 30.0, 170.0, -40.0), p(c - 30.0, 170.0, -40.0), p(c, 240.0, -40.0), p(c, 75.0, -40.0)]);
    }
    let wedged = boolean_operation_nary(&wedges, BooleanOperation::Union)?;
    let wedged = fillet_edges(&wedged, &feet, None, 5.0, false, None)?;
    let tilt = 22f64.to_radians();
    let (up, line_at) = (p(0.0, -tilt.sin(), tilt.cos()), |yy: f64| -40.0 - (225.0 - yy) * tilt.tan());
    let mut cuts = vec![wedged];
    for sx in [1.0, -1.0] {
        let c = sx * 95.0;
        // everything under the tilted plane and under z = −40
        cuts.push(
            Path::new(p(c - 40.0, 0.0, 0.0), y, z, (50.0, line_at(50.0)))
                .line((225.0, -40.0))?
                .line((260.0, -40.0))?
                .line((260.0, -130.0))?
                .line((50.0, -130.0))?
                .line((50.0, line_at(50.0)))?
                .extruded(x, 80.0)?,
        );
        let plain = [(0.0, -5.0), (5.1, -5.0), (5.1, 30.0), (0.0, 30.0 + 5.1 / 59f64.to_radians().tan())];
        let bored = [(0.0, -5.0), (10.0, -5.0), (10.0, 20.0), (6.0, 20.0), (6.0, 40.0), (0.0, 40.0 + 6.0 / 59f64.to_radians().tan())];
        for (yy, section) in [(105.0, &plain[..]), (132.8155164, &bored[..]), (165.2669507, &bored[..]), (193.0824663, &plain[..])] {
            cuts.push(turned_about(p(c, yy, line_at(yy)), up, x, section)?);
        }
    }
    Ok(boolean_operation_nary(&cuts, BooleanOperation::Subtract)?)
}
