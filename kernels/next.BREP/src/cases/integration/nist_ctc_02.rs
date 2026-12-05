//! NIST's Complex Test Case 2, a cast housing, built from its features with the dimensions read
//! off the reference.
//!
//! A tub drafted 2 degrees on an eight-sided outline, its upright edges and bottom rounded by 25,
//! hollowed by a cavity of the same form 40 in, and drilled from the top; two end bosses drafted
//! 3 degrees and bored; on each side an elliptic pad, counterbored and drilled; under the floor a
//! drafted pad with a groove, drilled, and a pocket up into it whose ceiling is rounded by 8, the
//! floor opened by a slot and a circle; and four lugs at the top of the side walls, their edges
//! rounded by 10 and their feet blended into the side by 10.
//!
//! The rounds the kernel's fillet gives differently from the reference are built exactly: the
//! tub's bottom round along its walls and at its convex corners (prisms less the round's cylinder,
//! and balls at the convex corners; at the reflex corners the kernel's round under the corner's
//! fillet, its tangent chain followed), and the pocket's ceiling round, whose corners (radius 6.43
//! at the top) are tighter than 8 and so meet in balls. Every lug round is the kernel's.
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{
    boolean_operation, boolean_operation_nary, extrude_profile_brep, fillet_edges, make_arc,
    loft_profile_brep, make_cylinder_brep, make_ellipse_arc, make_line, make_sphere_brep,
    revolve_profile_brep, BooleanOperation,
    BooleanOptions, BrepSolid, NurbsCurve, Vec3,
};
use std::f64::consts::{PI, TAU};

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
pub(super) fn turned_about(foot: Vec3, axis: Vec3, side: Vec3, points: &[(f64, f64)]) -> Result<BrepSolid, Refusal> {
    let at = |(r, t): (f64, f64)| foot.add(side.scale(r)).add(axis.scale(t));
    let mut section = Vec::new();
    for k in 0..points.len() {
        section.push(make_line(at(points[k]), at(points[(k + 1) % points.len()]))?);
    }
    Ok(revolve_profile_brep(&section, foot, axis, TAU)?)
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

/// A drafted wall: its outward horizontal direction, and where it stands along that at z = 0.
type Wall = ((f64, f64), f64);

/// Everything behind the wall from `bottom` to `top`: the wall leans in by `draft` (radians)
/// going down.
fn behind(wall: Wall, draft: f64, bottom: f64, top: f64) -> Result<BrepSolid, Refusal> {
    let ((hx, hy), c) = wall;
    let (out, up) = (p(hx, hy, 0.0), p(0.0, 0.0, 1.0));
    let along = up.cross(out);
    let at = |d: f64, h: f64| out.scale(d).add(up.scale(h)).sub(along.scale(1500.0));
    let section = [
        make_line(at(c + top * draft.tan(), top), at(c + bottom * draft.tan(), bottom))?,
        make_line(at(c + bottom * draft.tan(), bottom), at(-1500.0, bottom))?,
        make_line(at(-1500.0, bottom), at(-1500.0, top))?,
        make_line(at(-1500.0, top), at(c + top * draft.tan(), top))?,
    ];
    Ok(extrude_profile_brep(&section, along, 3000.0)?)
}

/// A slab for one drafted wall of the bottom pad, with the foot round of radius 10 where it
/// meets the tub's underside z = -330: the wall (outward normal `wall.0`, at `wall.1` along it at
/// z = 0, leaning out by 3 degrees going up) from z = -365 up into the round, then the underside
/// 30 out from the wall and up to z = -325; extruded 1000 along the wall.
fn pad_slab(wall: Wall) -> Result<BrepSolid, Refusal> {
    let t = 3f64.to_radians();
    let ((hx, hy), c) = wall;
    let (out, up) = (p(hx, hy, 0.0), p(0.0, 0.0, 1.0));
    let along = up.cross(out);
    let at = |d: f64, h: f64| out.scale(d).add(up.scale(h)).sub(along.scale(500.0));
    let wall_at = |h: f64| c + h * t.tan();
    // the round's centre: 10 outside the wall line and 10 under z = -330
    let (nd, nh) = (t.cos(), -t.sin());
    let ch = -340.0;
    let cd = wall_at(ch) + 10.0 / t.cos();
    // tangent points: on the wall (centre minus 10 along the wall's normal), on the underside
    let (wd, wh) = (cd - 10.0 * nd, ch - 10.0 * nh);
    let section = [
        make_line(at(wall_at(-360.0), -360.0), at(wd, wh))?,
        make_arc(at(cd, ch), out, up, 10.0, 0.5 * PI, PI - t)?.reversed()?,
        make_line(at(cd, -330.0), at(wall_at(-330.0) + 30.0, -330.0))?,
        make_line(at(wall_at(-330.0) + 30.0, -330.0), at(wall_at(-330.0) + 30.0, -325.0))?,
        make_line(at(wall_at(-330.0) + 30.0, -325.0), at(-600.0, -325.0))?,
        make_line(at(-600.0, -325.0), at(-600.0, -360.0))?,
        make_line(at(-600.0, -360.0), at(wall_at(-360.0), -360.0))?,
    ];
    Ok(extrude_profile_brep(&section, along, 1000.0)?)
}

/// The point where three planes n·p = d meet.
fn meet(planes: [(Vec3, f64); 3]) -> Vec3 {
    let [(a, da), (b, db), (c, dc)] = planes;
    let det = a.dot(b.cross(c));
    b.cross(c).scale(da).add(c.cross(a).scale(db)).add(a.cross(b).scale(dc)).scale(1.0 / det)
}

/// A drafted wall's plane: horizontal normal h, at h·(x, y) = c + z·tan(draft).
fn wall_plane(w: Wall, draft: f64) -> (Vec3, f64) {
    (p(w.0 .0, w.0 .1, -draft.tan()), w.1)
}

/// One lug, on the +x side: `x_in`/`x_step`/`x_out` are where its section starts inside the
/// tub wall, where its top steps up from z = 0 to 40 (its inner face) and how far out it runs;
/// `d` is its underside plane's offset (0.087156 x - 0.99619 z = d); `walls` are its drafted
/// side walls, material behind all of `all` and behind any of `any` (a notch). `order` lists
/// the fillet calls, ';' between them, each a ','-list of upright (u<i>) and bottom (b<i>) edges;
/// `exact` then builds what rounds the kernel's fillet is not given.
fn lug(x_in: f64, x_step: f64, x_out: f64, d: f64, y0: f64, y1: f64, all: &[Wall], any: &[Vec<Wall>], holes: &[(f64, f64)], upright: &[Vec3], bottom: &[Vec3], order: &str, exact: Option<&dyn Fn(BrepSolid) -> Result<BrepSolid, Refusal>>) -> Result<BrepSolid, Refusal> {
    let t3 = 3f64.to_radians();
    let under = |x: f64| (0.087156 * x - d) / 0.99619;
    let y = p(0.0, 1.0, 0.0);
    let z = p(0.0, 0.0, 1.0);
    let at = |xx: f64, zz: f64| p(xx, y0, zz);
    let section = [
        make_line(at(x_in, under(x_in)), at(x_out, under(x_out)))?,
        make_line(at(x_out, under(x_out)), at(x_out, 40.0))?,
        make_line(at(x_out, 40.0), at(x_step, 40.0))?,
        make_line(at(x_step, 40.0), at(x_step, 0.0))?,
        make_line(at(x_step, 0.0), at(x_in, 0.0))?,
        make_line(at(x_in, 0.0), at(x_in, under(x_in)))?,
    ];
    let mut parts = vec![extrude_profile_brep(&section, y, y1 - y0)?];
    let (lo, hi) = (-80.0, 50.0);
    for &w in all {
        parts.push(behind(w, t3, lo, hi)?);
    }
    let mut body = boolean_operation_nary(&parts, BooleanOperation::Intersect)?;
    if !any.is_empty() {
        let mut alternatives = Vec::new();
        for group in any {
            let slabs = group.iter().map(|&w| behind(w, t3, lo, hi)).collect::<Result<Vec<_>, _>>()?;
            alternatives.push(if slabs.len() == 1 { slabs.into_iter().next().unwrap() } else { boolean_operation_nary(&slabs, BooleanOperation::Intersect)? });
        }
        let allowed = boolean_operation_nary(&alternatives, BooleanOperation::Union)?;
        body = boolean_operation(&body, &allowed, BooleanOperation::Intersect, &BooleanOptions::default())?;
    }
    // its outer upright edges rounded by 10 and its bottom edges, in the calls `order` gives
    for group in order.split(';') {
        let mut pick = Vec::new();
        for t in group.split(',') {
            let t = t.trim();
            if t.len() < 2 { continue; }
            let i: usize = t[1..].parse().unwrap_or(usize::MAX);
            let list = if t.starts_with('u') { upright } else { bottom };
            if i < list.len() { pick.push(list[i]); }
        }
        if pick.is_empty() { continue; }
        // tangent chains followed (the kernel joins the bottom rounds at the notch)
        let chains = brep_kernel::FilletOptions { follow_tangent_chains: true, ..Default::default() };
        body = brep_kernel::fillet_edges_with_options(&body, &pick, None, 10.0, chains, None).map_err(|e| Refusal::from(format!("lug fillet {group}: {e:?}")))?;
    }
    if let Some(round) = exact {
        body = round(body)?;
    }
    // the concave round of 6 where the inner face x = x_step meets the top z = 0
    body = fillet_edges(&body, &[p(x_step, 0.5 * (y0 + y1), 0.0)], None, 6.0, false, None).map_err(|e| Refusal::from(format!("lug step: {e:?}")))?;
    // its holes: radius 11 through, spot faced to radius 30 up to z = -41 from below
    let mut cuts = vec![body];
    // and its first 5 inside the wall cut back, clear of the top bolt holes (r 5.05 at x = 230
    // and 155): built from there, the notch's rounds refuse to co-blend (see the notes)
    cuts.push(behind(((1.0, 0.0), x_in + 5.0), 0.0, -80.0, 50.0)?);
    for &(hx, hy) in holes {
        cuts.push(make_cylinder_brep(p(hx, hy, -60.0), z, 11.0, 110.0)?);
        cuts.push(make_cylinder_brep(p(hx, hy, -70.0), z, 30.0, 29.0)?);
    }
    Ok(boolean_operation_nary(&cuts, BooleanOperation::Subtract)?)
}

/// What lies outside the cylinder of radius `r` about the line from `q0` to `q1` in the quadrant
/// the unit directions `nb` and `nu` (both square to that line) span from it, 3r out: a round's
/// cutter between two faces with those normals, or its filler where the faces are concave.
fn quadrant_prism(q0: Vec3, q1: Vec3, nb: Vec3, nu: Vec3, r: f64) -> Result<BrepSolid, Refusal> {
    let e = q1.sub(q0);
    let len = e.length();
    let e = e.scale(1.0 / len);
    let v = nu.sub(nb.scale(nu.dot(nb)));
    let v = v.scale(1.0 / v.length());
    let angle = nb.dot(nu).acos();
    let big = 3.0 * r;
    let at = |a1: f64, a2: f64| q0.add(nb.scale(a1)).add(nu.scale(a2));
    let section = [
        make_line(at(r, 0.0), at(big, 0.0))?,
        make_line(at(big, 0.0), at(big, big))?,
        make_line(at(big, big), at(0.0, big))?,
        make_line(at(0.0, big), at(0.0, r))?,
        make_arc(q0, nb, v, r, 0.0, angle)?.reversed()?,
    ];
    Ok(extrude_profile_brep(&section, e, len)?)
}


/// The end of a straight edge of `body` on the floor z = `bottom` nearest `guess` (within 1), and
/// that edge's unit direction: where the kernel's stopped round under a reflex corner is capped.
fn bottom_edge_end(body: &BrepSolid, guess: Vec3, bottom: f64) -> (Vec3, Vec3) {
    let mut best: Option<(f64, Vec3, Vec3)> = None;
    for e in body.edges.iter().filter(|e| !e.degenerate) {
        let (Ok(p0), Ok(p1), Ok(pm)) = (e.curve.evaluate(e.t0), e.curve.evaluate(e.t1), e.curve.evaluate(0.5 * (e.t0 + e.t1))) else { continue };
        let d = p1.sub(p0);
        let len = d.length();
        if len < 1.0 || (p0.z - bottom).abs() > 1e-6 || (p1.z - bottom).abs() > 1e-6 || (pm.z - bottom).abs() > 1e-6 {
            continue;
        }
        let dir = d.scale(1.0 / len);
        // straight: its middle on the chord
        if pm.sub(p0).sub(dir.scale(pm.sub(p0).dot(dir))).length() > 1e-6 {
            continue;
        }
        for q in [p0, p1] {
            let dist = q.sub(guess).length();
            if dist < 1.0 && best.map_or(true, |b| dist < b.0) {
                best = Some((dist, q, dir));
            }
        }
    }
    let (_, q, dir) = best.unwrap_or_else(|| panic!("no straight floor edge ends near {guess:?}"));
    (q, dir)
}

fn corner(a: Wall, b: Wall, draft: f64, h: f64) -> Vec3 {
    let (ca, cb) = (a.1 + h * draft.tan(), b.1 + h * draft.tan());
    let det = a.0 .0 * b.0 .1 - a.0 .1 * b.0 .0;
    p((ca * b.0 .1 - cb * a.0 .1) / det, (a.0 .0 * cb - b.0 .0 * ca) / det, h)
}

/// The body with eight drafted walls on the housing's plan (a wide part, tapering sides, a
/// neck), their eight upright edges and the eight edges round its bottom filleted by 25: `inset`
/// is how far its walls stand inside the outer ones along their normals at z = 0.
/// The tub; with `defer`, the last cuts (which may go with later ones) are handed back instead.
pub(super) fn tub(inset: f64, bottom: f64, top: f64, defer: &mut Option<Vec<BrepSolid>>) -> Result<BrepSolid, Refusal> {
    let draft = 2f64.to_radians();
    let (tx, ty) = (0.866185586, 0.499722453);
    let walls: [Wall; 8] = [
        ((0.0, -1.0), 0.0 - inset),
        ((1.0, 0.0), 250.0 - inset),
        ((tx, ty), 416.435378 - inset),
        ((1.0, 0.0), 175.0 - inset),
        ((0.0, 1.0), 780.0 - inset),
        ((-1.0, 0.0), 175.0 - inset),
        ((-tx, ty), 416.435378 - inset),
        ((-1.0, 0.0), 250.0 - inset),
    ];
    let side = |k: usize| behind(walls[k], draft, bottom, top);
    let wide = boolean_operation_nary(&[side(0)?, side(1)?, side(2)?, side(4)?, side(6)?, side(7)?], BooleanOperation::Intersect)?;
    let neck = boolean_operation_nary(&[side(0)?, side(3)?, side(4)?, side(5)?], BooleanOperation::Intersect)?;
    let body = boolean_operation(&wide, &neck, BooleanOperation::Union, &BooleanOptions::default())?;
    // the upright edges rounded by 25 (one call), then the bottom's round of 25 all round
    let mut uprights = Vec::new();
    for k in 0..8 {
        uprights.push(corner(walls[(k + 7) % 8], walls[k], draft, 0.5 * (bottom + top.min(0.0))));
    }
    let body = fillet_edges(&body, &uprights, None, 25.0, false, None)?;
    let floor = body.clone(); // where the stops are read
    // The bottom's round of 25, built exactly on the body with its uprights filleted: under
    // each wall, what lies outside the round's cylinder is cut away by a prism (between
    // the wall's and the bottom's normals from the cylinder's axis, less the cylinder);
    // at each convex corner, what lies outside the ball that touches both walls and the
    // bottom (in the cone the three normals span from its centre); and under each reflex
    // corner's fillet the kernel rolls the round on, between the two prisms' ends.
    let n = |w: Wall| p(w.0 .0 * draft.cos(), w.0 .1 * draft.cos(), -draft.sin());
    let down = p(0.0, 0.0, -1.0);
    let off = 25.0 / draft.cos();
    let is_convex = |k: usize| { let (a, b) = (walls[(k + 7) % 8], walls[k]); a.0 .0 * b.0 .1 - a.0 .1 * b.0 .0 > 0.0 };
    // the ball's centre at the corner before wall k (convex), or where the round under
    // wall `w` stops at that corner's fillet (reflex)
    let stop = |k: usize, w: usize| {
        let (a, b) = (walls[(k + 7) % 8], walls[k]);
        if is_convex(k) {
            corner((a.0, a.1 - off), (b.0, b.1 - off), draft, bottom + 25.0)
        } else {
            // where the ball rolling under wall w passes onto the corner's fillet: its centre on
            // the round's axis (25 inside the wall, 25 above the bottom) with its point of contact
            // on the wall on the line where the fillet's cylinder leaves the wall, that is the
            // fillet's axis (25 outside the wall) moved 50 in along the wall's normal
            // read, not computed: the kernel caps the round it carries on
            // under the corner's fillet on the plane through the end vertex of the straight bottom
            // edge under wall w, square to that edge; the prism ends on the same plane, its point
            // on the round's axis
            let nw = n(walls[w]);
            let on_axis = corner((a.0, a.1 + off), (b.0, b.1 + off), draft, bottom + 25.0 - 50.0 * draft.sin()).sub(nw.scale(50.0));
            let guess = corner((a.0, a.1 + off), (b.0, b.1 + off), draft, bottom - 25.0 * draft.sin()).sub(nw.scale(25.0));
            let (vertex, e) = bottom_edge_end(&floor, guess, bottom);
            on_axis.add(e.scale(vertex.sub(on_axis).dot(e)))
        }
    };
    // the prism under wall k from q0 to q1 on the round's axis
    let prism = |k: usize, q0: Vec3, q1: Vec3| -> Result<BrepSolid, Refusal> {
        let nb = n(walls[k]);
        let e = q1.sub(q0);
        let len = e.length();
        let e = e.scale(1.0 / len);
        let v = down.sub(nb.scale(down.dot(nb)));
        let v = v.scale(1.0 / v.length());
        let angle = nb.dot(down).acos();
        let at = |a1: f64, a2: f64| q0.add(nb.scale(a1)).add(down.scale(a2));
        let section = [
            make_line(at(25.0, 0.0), at(60.0, 0.0))?,
            make_line(at(60.0, 0.0), at(60.0, 60.0))?,
            make_line(at(60.0, 60.0), at(0.0, 60.0))?,
            make_line(at(0.0, 60.0), at(0.0, 25.0))?,
            make_arc(q0, nb, v, 25.0, 0.0, angle)?.reversed()?,
        ];
        Ok(extrude_profile_brep(&section, e, len)?)
    };
    // Under a wall that ends at a reflex corner the first prism stops 3 short of the
    // bottom edge's end; the kernel then rounds on under the corner's fillet, and a last
    // prism 3 long closes up to where that round starts.
    let short = 3.0;
    let ends = |k: usize| {
        let (q0, q1) = (stop(k, k), stop((k + 1) % 8, k));
        let e = q1.sub(q0);
        let e = e.scale(1.0 / e.length());
        let s0 = if is_convex(k) { q0 } else { q0.add(e.scale(short)) };
        let s1 = if is_convex((k + 1) % 8) { q1 } else { q1.sub(e.scale(short)) };
        (q0, s0, s1, q1)
    };
    let mut cuts = vec![body];
    for k in 0..8 {
        let (q0, s0, s1, _) = ends(k);
        let nb = n(walls[k]);
        cuts.push(prism(k, s0, s1)?);
        if is_convex(k) {
            let na = n(walls[(k + 7) % 8]);
            let (pa, pb) = (q0.add(na.scale(60.0)), q0.add(nb.scale(60.0)));
            let far = pa.add(nb.scale(60.0));
            let block = extrude_profile_brep(&[make_line(q0, pa)?, make_line(pa, far)?, make_line(far, pb)?, make_line(pb, q0)?], down, 60.0)?;
            let pole = na.sub(nb);
            let ball = make_sphere_brep(q0, 25.0, pole.scale(1.0 / pole.length()))?;
            cuts.push(boolean_operation(&block, &ball, BooleanOperation::Subtract, &BooleanOptions::default())?);
        }
    }
    let mut body = boolean_operation_nary(&cuts, BooleanOperation::Subtract)?;
    for k in 0..8 {
        if is_convex(k) { continue; }
        let (a, b) = (walls[(k + 7) % 8], walls[k]);
        let axis = n(a).cross(n(b));
        let axis = axis.scale(1.0 / axis.length());
        let centre = corner((a.0, a.1 + off), (b.0, b.1 + off), draft, bottom);
        let bis = p(a.0 .0 + b.0 .0, a.0 .1 + b.0 .1, 0.0);
        let bis = bis.scale(-1.0 / bis.length());
        let under = centre.add(bis.scale(25.0 / (1.0 - bis.dot(axis).powi(2)).sqrt()));
        // the round under the corner's fillet carried on along the bottom edges tangent to it,
        // the two 3-long stubs the prisms left, to where the prisms' rounds start
        let chains = brep_kernel::FilletOptions { follow_tangent_chains: true, ..Default::default() };
        body = brep_kernel::fillet_edges_with_options(&body, &[under], None, 25.0, chains, None)?;
    }
    let _ = defer;
    Ok(body)
}

pub fn build() -> Result<BrepSolid, Refusal> {
    let mut deferred = Some(Vec::new());
    let outer = tub(0.0, -330.0, 0.0, &mut deferred)?;
    // (holes that lie wholly in one part are cut into it before it is joined: a cut into the
    // whole body is many times slower)
    let z = p(0.0, 0.0, 1.0);
    let point = |r: f64| r / 59f64.to_radians().tan();
    let mut top_cuts = vec![outer];
    // thirty holes of radius 5.05 drilled 30 down from the top face, and two dowel holes of
    // radius 6 drilled 25, all to 118 degree points
    let bolts: [(f64, f64); 15] = [
        (230.0, 60.0), (230.0, 135.0), (230.0, 210.0), (230.0, 285.0), (230.0, 360.0), (207.0, 435.0),
        (169.0, 500.0), (155.0, 560.0), (155.0, 635.0), (155.0, 710.0), (110.0, 760.0), (35.0, 760.0),
        (185.0, 20.0), (110.0, 20.0), (35.0, 20.0),
    ];
    for (bx, by) in bolts {
        for s in [1.0, -1.0] {
            top_cuts.push(turned(p(s * bx, by, 0.0), &[(0.0, 1.0), (5.05, 1.0), (5.05, -30.0), (0.0, -30.0 - point(5.05))])?);
        }
    }
    for (dx, dy) in [(216.0, 25.0), (-150.0, 755.0)] {
        top_cuts.push(turned(p(dx, dy, 0.0), &[(0.0, 1.0), (6.0, 1.0), (6.0, -25.0), (0.0, -25.0 - point(6.0))])?);
    }
    top_cuts.extend(deferred.unwrap_or_default());
    // the opening through the floor: a slot 70 by 180 with corners of radius 15, and a circle of
    // radius 60 about its middle (from below the underside into where the cavity will be)
    let (slot, _) = grown(-285.0, &[(-20.0, 211.0), (20.0, 211.0), (20.0, 361.0), (-20.0, 361.0)], 15.0)?;
    let opening = [slot.extruded(z.scale(-1.0), 50.0)?, make_cylinder_brep(p(0.0, 286.0, -335.0), z, 60.0, 50.0)?];
    top_cuts.extend(opening.iter().cloned());
    let outer = boolean_operation_nary(&top_cuts, BooleanOperation::Subtract)?;
    let cavity = tub(40.0 / 2f64.to_radians().cos(), -290.0, 10.0, &mut None)?;
    let tub = boolean_operation(&outer, &cavity, BooleanOperation::Subtract, &BooleanOptions::default())?;

    let y = p(0.0, 1.0, 0.0);
    // The end bosses: a cone drafted 3 degrees about the line x = 0, z = -140 from radius 100 at
    // the end face (y = -40, and y = 820 at the back) into the wall, its root filleted by 10 to
    // the wall; then bored through: radius 60 for 8, 20 on to 17 inside the wall's face, 37.5 for
    // 8 more and 57.5 on into the cavity.
    let draft3 = 3f64.to_radians();
    let mut bosses = vec![tub];
    let mut roots = Vec::new();
    for (y0, dir) in [(-40.0, 1.0), (820.0, -1.0)] {
        let along = y.scale(dir);
        let foot = p(0.0, y0, -140.0);
        bosses.push(turned_about(foot, along, z, &[(0.0, 0.0), (100.0, 0.0), (100.0 + 70.0 * draft3.tan(), 70.0), (0.0, 70.0)])?);
        // the root: where the cone's top line meets the wall (y = -tan(2 deg) z at the front,
        // mirrored about y = 390 at the back)
        let mut t = 35.0;
        for _ in 0..60 {
            let zz = -140.0 + 100.0 + t * draft3.tan();
            t = -zz * 2f64.to_radians().tan() + 40.0;
        }
        roots.push(foot.add(along.scale(t)).add(z.scale(100.0 + t * draft3.tan())));
    }
    let bossed = boolean_operation_nary(&bosses, BooleanOperation::Union)?;
    let bossed = fillet_edges(&bossed, &roots, None, 10.0, false, None)?;
    // The side pads: on each side wall an elliptic boss, 240 by 180 about (y 200, z -185), its
    // face at x = ±265 and its side drafted 3 degrees into the wall, the root filleted by 10. The
    // drafted side is a ruled loft from the face's ellipse to one 30 further in whose semi-axes
    // grow by k·30·tan 3: k is the ellipse's perimeter over π(a + b), so each section's area is
    // the offset curve's (the exact draft of an ellipse is its offset, which no conic is).
    let (ea, eb) = (120.0f64, 90.0f64);
    let perimeter = std::f64::consts::PI * (3.0 * (ea + eb) - ((3.0 * ea + eb) * (ea + 3.0 * eb)).sqrt());
    let k = perimeter / (std::f64::consts::PI * (ea + eb));
    let grow = k * 30.0 * draft3.tan();
    let mut padded = vec![bossed];
    let mut pad_roots = Vec::new();
    for sx in [1.0, -1.0] {
        // each ellipse in two halves (a loft section wants two curves at least)
        let halves = |xx: f64, a: f64, b: f64| -> Result<Vec<NurbsCurve>, Refusal> {
            let c = p(xx, 200.0, -185.0);
            Ok(vec![make_ellipse_arc(c, y, z, a, b, 0.0, PI)?, make_ellipse_arc(c, y, z, a, b, PI, TAU)?])
        };
        padded.push(loft_profile_brep(&[halves(sx * 265.0, ea, eb)?, halves(sx * 235.0, ea + grow, eb + grow)?])?);
        // the root at the top of the ellipse: the ruling from (265, 200, -115) in, met with the
        // wall 0.99939 x - 0.034899 z = 249.848 (mirrored)
        // (the root is two edges, one under each half of the side: a point at its top and bottom)
        for side in [1.0, -1.0] {
            let (p0, p1) = (p(265.0, 200.0, -185.0 + side * eb), p(235.0, 200.0, -185.0 + side * (eb + grow)));
            let n = p(2f64.to_radians().cos(), 0.0, -2f64.to_radians().sin());
            let s0 = (250.0 * 2f64.to_radians().cos() - n.dot(p0)) / n.dot(p1.sub(p0));
            let q = p0.add(p1.sub(p0).scale(s0));
            pad_roots.push(p(sx * q.x, q.y, q.z));
        }
    }
    let padded = boolean_operation_nary(&padded, BooleanOperation::Union)?;
    let padded = fillet_edges(&padded, &pad_roots, None, 10.0, false, None)?;
    // The pad under the floor (z = -330 to -360): six walls drafted 3 degrees, its outline at
    // z = -360 a hexagon x = ±135, y = 115 to 365 and on to the back edge y = 465 between
    // x = ±82.5, with a foot round of 10 against the underside, mitred where walls meet: what six
    // wall slabs have in common, joined on.
    let (hx, hy) = (0.885397903, 0.464833899);
    let tan3 = draft3.tan();
    let pad_walls: [Wall; 6] = [
        ((0.0, -1.0), -115.0 + 360.0 * tan3),
        ((1.0, 0.0), 135.0 + 360.0 * tan3),
        ((hx, hy), hx * 135.0 + hy * 365.0 + 360.0 * tan3),
        ((0.0, 1.0), 465.0 + 360.0 * tan3),
        ((-hx, hy), hx * 135.0 + hy * 365.0 + 360.0 * tan3),
        ((-1.0, 0.0), 135.0 + 360.0 * tan3),
    ];
    let slabs = pad_walls.iter().map(|&w| pad_slab(w)).collect::<Result<Vec<_>, _>>()?;
    let pad = boolean_operation_nary(&slabs, BooleanOperation::Intersect)?;
    let mut pad_cuts = vec![pad];
    // the groove 8 wide and 8 deep in the pad's underside, between the outlines 10 and 18 out
    // from six centres; and twenty-two holes of radius 4.19 drilled 25 up to a 118 degree point
    let gc = [(-91.0, 159.0), (91.0, 159.0), (91.0, 354.15), (55.905, 421.0), (-55.905, 421.0), (-91.0, 354.15)];
    let (outer_g, _) = grown(-365.0, &gc, 18.0)?;
    let (inner_g, _) = grown(-365.0, &gc, 10.0)?;
    pad_cuts.push(boolean_operation(&outer_g.extruded(z, 13.0)?, &inner_g.extruded(z, 13.0)?, BooleanOperation::Subtract, &BooleanOptions::default())?);
    for (hx, hy) in [
        (122.0, 128.0), (122.0, 176.0), (122.0, 224.0), (122.0, 272.0), (122.0, 320.0), (122.0, 361.795),
        (97.9523, 407.6), (74.6423, 452.0), (74.0, 128.0), (25.0, 128.0), (25.0, 452.0),
    ] {
        for s in [1.0, -1.0] {
            pad_cuts.push(turned(p(s * hx, hy, 0.0), &[(0.0, -361.0), (4.19, -361.0), (4.19, -335.0), (0.0, -335.0 + point(4.19))])?);
        }
    }
    // (the pad reaches 5 into the floor to join it: the floor's opening goes through it too)
    pad_cuts.extend(opening);
    let pad = boolean_operation_nary(&pad_cuts, BooleanOperation::Subtract)?;
    let padded = boolean_operation(&padded, &pad, BooleanOperation::Union, &BooleanOptions::default())?;
    // the pocket up into the pad from below: its outline at z = -360 the hexagon x = ±90,
    // y = 160 to 351.93 and on to y = 420 between x = ±50.465, corners rounded by 8, its walls
    // drafted 3 degrees (narrowing upward), to the floor's underside at z = -330; then its top
    // edge filleted by 8
    // (a ruled loft from its outline at z = -370 to its outline at z = -330: the corners keep
    // their centres and lose 3 degrees' worth of radius, so the lines rule planes and the arcs
    // cones, the exact draft)
    let centres = [(-82.0, 168.0), (82.0, 168.0), (82.0, 351.93), (50.465, 412.0), (-50.465, 412.0), (-82.0, 351.93)];
    let (low, _) = grown(-370.0, &centres, 8.0 + 10.0 * tan3)?;
    let (high, _) = grown(-330.0, &centres, 8.0 - 30.0 * tan3)?;
    let pocket = loft_profile_brep(&[low.curves, high.curves])?;
    let pocketed = boolean_operation(&padded, &pocket, BooleanOperation::Subtract, &BooleanOptions::default())?;
    // The ceiling's round of 8, built: along each wall what lies between the wall, the ceiling
    // and the round's cylinder; at the corners, whose radius (6.43 at the top) is under 8, a
    // ball centred 8 inside both walls and 8 under the ceiling, all that lies outside it in the
    // cone the walls' normals and the ceiling's span from its centre being solid.
    let pocketed = {
        let s = (1.0 + tan3 * tan3).sqrt();
        let n = centres.len();
        // wall k (between centres k and k + 1): unit normal out of the pocket, and its offset
        let wall = |k: usize| {
            let (a, b) = (centres[k % n], centres[(k + 1) % n]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l = dx.hypot(dy);
            let o = (dy / l, -dx / l);
            (p(o.0 / s, o.1 / s, tan3 / s), (o.0 * a.0 + o.1 * a.1 + 8.0 - 360.0 * tan3) / s)
        };
        let up = p(0.0, 0.0, 1.0);
        let mut fills = vec![pocketed];
        for k in 0..n {
            let ((ma, da), (mb, db)) = (wall(k), wall(k + 1));
            let q = meet([(ma, da - 8.0), (mb, db - 8.0), (up, -338.0)]);
            // (no further than the ball needs: the drilled holes stand 25 from the corners)
            let big = 12.0;
            let (pa, pb) = (q.add(ma.scale(big)), q.add(mb.scale(big)));
            let far = pa.add(mb.scale(big));
            let block = extrude_profile_brep(&[make_line(q, pa)?, make_line(pa, far)?, make_line(far, pb)?, make_line(pb, q)?], up, big)?;
            let pole = ma.sub(mb);
            let ball = make_sphere_brep(q, 8.0, pole.scale(1.0 / pole.length()))?;
            fills.push(boolean_operation(&block, &ball, BooleanOperation::Subtract, &BooleanOptions::default())?);
        }
        let centre = |k: usize| {
            let ((ma, da), (mb, db)) = (wall(k + n - 1), wall(k));
            meet([(ma, da - 8.0), (mb, db - 8.0), (up, -338.0)])
        };
        for k in 0..n {
            fills.push(quadrant_prism(centre(k), centre(k + 1), wall(k).0, up, 8.0)?);
        }
        boolean_operation_nary(&fills, BooleanOperation::Union)?
    };
    let mut cuts = vec![pocketed];
    let x = p(1.0, 0.0, 0.0);
    for sx in [1.0, -1.0] {
        // counterbore 50 for 8, bore 26 to x = 225, 57.5 on into the cavity
        cuts.push(turned_about(
            p(sx * 265.0, 200.0, -185.0),
            x.scale(-sx),
            y,
            &[(0.0, -1.0), (50.0, -1.0), (50.0, 8.0), (26.0, 8.0), (26.0, 40.0), (57.5, 40.0), (57.5, 70.0), (0.0, 70.0)],
        )?);
        // ten holes of radius 4.19 drilled 25 to a 118 degree point
        for (hy, hz) in [(112.0, -185.0), (126.83, -225.0), (126.83, -145.0), (171.1, -253.0), (171.1, -117.0), (228.9, -253.0), (228.9, -117.0), (273.17, -225.0), (273.17, -145.0), (288.0, -185.0)] {
            cuts.push(turned_about(p(sx * 265.0, hy, hz), x.scale(-sx), y, &[(0.0, -1.0), (4.19, -1.0), (4.19, 25.0), (0.0, 25.0 + point(4.19))])?);
        }
    }
    for (y0, dir) in [(-40.0, 1.0), (820.0, -1.0)] {
        cuts.push(turned_about(
            p(0.0, y0, -140.0),
            y.scale(dir),
            z,
            &[(0.0, -1.0), (60.0, -1.0), (60.0, 8.0), (20.0, 8.0), (20.0, 57.0), (37.5, 57.0), (37.5, 65.0), (57.5, 65.0), (57.5, 100.0), (0.0, 100.0)],
        )?);
    }
    let body = boolean_operation_nary(&cuts, BooleanOperation::Subtract)?;
    let full = lugs(body)?;
    Ok(full)
}

/// The four lugs at the top of the side walls (two each side, built on +x and mirrored),
/// joined to `body`, with their holes.
/// The long lug, every round from the kernel: its six uprights, then its seven bottoms
/// (the kernel joins them at the notch).
fn long_lug() -> Result<BrepSolid, Refusal> {
    let (a, b) = (0.173648178, 0.984807753);
    let t3 = 3f64.to_radians();
    let (e1, w1, w2, e2) = (((a, -b), 7.703682), ((a, b), 194.817155), ((a, -b), -199.105947), ((a, b), 401.626783));
    let (o, n) = (((1.0, 0.0), 337.903689), ((1.0, 0.0), 302.903689));
    let ring = [(e1, o), (o, w1), (w1, n), (n, w2), (w2, o), (o, e2)];
    let long_up: Vec<Vec3> = ring.iter().map(|&(u, v)| corner(u, v, t3, 10.0)).collect();
    let d = 69.4807;
    let underside = (p(0.087156, 0.0, -0.99619), d);
    let at_x = |x: f64| (p(1.0, 0.0, 0.0), x);
    let low: Vec<Vec3> = ring.iter().map(|&(u, v)| corner(u, v, t3, -40.0)).collect();
    let mid = |i: usize, j: usize| low[i].add(low[j]).scale(0.5);
    let under_wall = |w: Wall, m: Vec3| { let along = p(-w.0 .1, w.0 .0, 0.0); meet([wall_plane(w, t3), underside, (along, along.dot(m))]) };
    let long_low = vec![
        meet([wall_plane(e1, t3), underside, at_x(300.0)]),
        under_wall(o, mid(0, 1)), under_wall(w1, mid(1, 2)), under_wall(n, mid(2, 3)), under_wall(w2, mid(3, 4)), under_wall(o, mid(4, 5)),
        meet([wall_plane(e2, t3), underside, at_x(300.0)]),
    ];
    lug(235.0, 270.0, 360.0, d, 20.0, 380.0, &[e1, e2], &[vec![o, w1], vec![o, w2], vec![n]], &[(302.0, 97.0), (302.0, 302.0)], &long_up, &long_low, "u0,u1,u2,u3,u4,u5;b0,b1,b2,b3,b4,b5,b6", None)
}

fn lugs(body: BrepSolid) -> Result<BrepSolid, Refusal> {
    let (a, b) = (0.173648178, 0.984807753);
    let t3 = 3f64.to_radians();
    let (e1, e2) = (((a, -b), 7.703682), ((a, b), 401.626783));
    let (f1, f2, fo) = (((a, -b), -521.359194), ((a, b), 723.437805), ((1.0, 0.0), 262.903689));
    let underside = |d: f64| (p(0.087156, 0.0, -0.99619), d);
    let at_x = |x: f64| (p(1.0, 0.0, 0.0), x);
    let at_y = |y: f64| (p(0.0, 1.0, 0.0), y);
    let neck_up: Vec<Vec3> = [(f1, fo), (fo, f2)].iter().map(|&(u, v)| corner(u, v, t3, 10.0)).collect();
    let neck_bottom: Vec<Vec3> = [(f1, at_x(230.0)), (fo, at_y(632.0)), (f2, at_x(230.0))]
        .iter().map(|&(w, cut)| meet([wall_plane(w, t3), underside(62.9441), cut])).collect();
    let mut parts = vec![body];
    // each lug built once on the +x side, and mirrored to the other; every round from the kernel
    let long = long_lug()?;
    let neck = lug(160.0, 195.0, 280.0, 62.9441, 540.0, 720.0,
        &[f1, f2, fo], &[], &[(227.0, 635.0)], &neck_up, &neck_bottom, "u0,u1,b0,b1,b2", None)?;
    for piece in [long, neck] {
        parts.push(brep_kernel::mirror_brep(&piece, p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0))?);
        parts.push(piece);
    }
    let joined = boolean_operation_nary(&parts, BooleanOperation::Union)?;
    // Where each lug meets the tub's side (drafted 2 degrees), a concave round of 10 runs down
    // its end walls, along under it and up the other end, over the ends of its bottom rounds.
    let t2 = 2f64.to_radians();
    let unit = |(n, c): (Vec3, f64)| { let l = n.length(); (n.scale(1.0 / l), c / l) };
    // a point of the line where a round of 10 between planes w and u meets the plane `side`
    let round_point = |w: (Vec3, f64), u: (Vec3, f64), side: (Vec3, f64)| {
        let ((n1, c1), (n2, c2)) = (unit(w), unit(u));
        let axis = meet([(n1, c1 - 10.0), (n2, c2 - 10.0), side]);
        let bis = n1.add(n2);
        let q = axis.add(bis.scale(10.0 / bis.length()));
        let dir = n1.cross(n2);
        q.add(dir.scale((side.1 - side.0.dot(q)) / side.0.dot(dir)))
    };
    let horizontal = |h: f64| (p(0.0, 0.0, 1.0), h);
    let mut seams = Vec::new();
    for (side_c, first, last, d, mid) in [(250.0, e1, e2, 69.4807, 200.0), (175.0, f1, f2, 62.9441, 630.0)] {
        let side = wall_plane(((1.0, 0.0), side_c), t2);
        let under = underside(d);
        let pts = [
            meet([wall_plane(first, t3), side, horizontal(-20.0)]),
            round_point(wall_plane(first, t3), under, side),
            meet([under, side, at_y(mid)]),
            round_point(wall_plane(last, t3), under, side),
            meet([wall_plane(last, t3), side, horizontal(-20.0)]),
        ];
        for q in pts {
            seams.push(q);
            seams.push(p(-q.x, q.y, q.z));
        }
    }
    Ok(fillet_edges(&joined, &seams, None, 10.0, false, None).map_err(|e| Refusal::from(format!("lug junctions: {e:?}")))?)
}
