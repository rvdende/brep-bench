//! The wheelhouse and its roof: the eaves' surfaces (two arcs along each straight side, the
//! corner and lip nets between them) closed up to the roof's plane and down the walls to the
//! deck, under the roof's crown.
use super::model::round;
use super::roof_corner_nets;
use super::tools::{arc, cell, edges, hom, line, prism, pt, ruled, sheet, H, K};
use crate::bench::{boolean, common, cut, p3, union, v3, P3, V3};
use crate::Refusal;
use cadrs_kernel::native::{Curve, NurbsCurve, NurbsSurface, Surface};
use cadrs_kernel::{BodyId, BoolOp, FillCurve, FillSpec, Kernel, PathCurve, Pick, SplitTool};
use std::f64::consts::PI;
use std::sync::Arc;

/// The roof's plane: its normal and its height along it.
const NORMAL: [f64; 3] = [-0.09584575252026, 0.0, 0.995396198367];
const HEIGHT: f64 = 38.797324468046355;

/// A straight side's eave: its direction, the centres of its two arcs (radius 0.75, then 0.4),
/// the arcs' three ends and how far it runs each way.
struct Profile {
    axis: [f64; 3],
    centres: [[f64; 3]; 2],
    points: [[f64; 3]; 3],
    range: [f64; 2],
}
const PROFILES: [Profile; 4] = [
    Profile {
        axis: [6.0000000000000001e-17, -1.0, 1.0000000000000001e-17],
        centres: [
            [-8.4284163589389998, -3.5999999999999998e-16, 34.397857471972003],
            [-8.3335500229889998, -3.4284721542837001e-16, 35.543937913435002],
        ],
        points: [
            [-7.6786733652079997, 0.0, 34.417490183203],
            [-8.3665470094060002, 0.0, 35.145301238144],
            [-8.7317085023359997, 0.0, 35.505599612426998],
        ],
        range: [-7.169184668183, 7.169184668183],
    },
    Profile {
        axis: [-0.99373685216200003, -0.057717092078630003, -0.095685975653560004],
        centres: [
            [-3.028409684358, 8.664899580118, 34.917818974927997],
            [-3.1301416402483437, 8.53052219589798, 36.055401203938963],
        ],
        points: [
            [-2.9868214257854229, 7.9163109257827573, 34.937451686159271],
            [-3.0947566121066235, 8.5772621556266539, 35.659720428630401],
            [-3.1531221898566777, 8.9298553875626503, 36.053188428688394],
        ],
        range: [-15.756595768258833, 4.2493314116828218],
    },
    Profile {
        axis: [0.99373685216200003, -0.057717092078630003, 0.095685975653560004],
        centres: [
            [-3.028409684358, -8.664899580118, 34.917818974927997],
            [-3.1301416402483437, -8.53052219589798, 36.055401203938963],
        ],
        points: [
            [-2.9868214257778281, -7.916310925782641, 34.937451686158376],
            [-3.0947566121142041, -8.5772621556267126, 35.659720428631189],
            [-3.1531221898642707, -8.9298553875627675, 36.053188428689282],
        ],
        range: [-4.2493314116828218, 15.756595768258833],
    },
    Profile {
        axis: [6.0000000000000001e-17, 1.0, 1.0000000000000001e-17],
        centres: [
            [13.960188096986, -1.02e-15, 36.553634885504998],
            [13.761384992045, -1.0193986726038001e-15, 37.686320775531001],
        ],
        points: [
            [13.212500096686, -1.7763568394002505e-15, 36.612479207299998],
            [13.830533898112, -1.7763568394002505e-15, 37.292343074652003],
            [14.159543471392, -1.7763568394002505e-15, 37.724659076538998],
        ],
        range: [-8.3325970349609975, 8.332597034961001],
    },
];

fn v(p: [f64; 3]) -> V3 {
    V3::from(p)
}

fn normal() -> V3 {
    v(NORMAL).normalize()
}

/// A pole moved along the roof's normal onto its plane.
fn lifted(h: &H) -> H {
    let n = normal();
    let shift = HEIGHT * h.w - n.x * h.x - n.y * h.y - n.z * h.z;
    H::new(h.x + n.x * shift, h.y + n.y * shift, h.z + n.z * shift, h.w)
}

/// How far `p` is from the curve.
fn off_curve(c: &NurbsCurve, p: &P3) -> (f64, f64) {
    let (a, b) = c.range();
    let curve = Curve::nurbs(c.clone());
    let t = curve.closest(p, a, b);
    ((curve.point(t) - p).norm(), t)
}

/// How far `p` is from the surface.
fn off_surface(s: &NurbsSurface, p: &P3) -> f64 {
    let s = Surface::Nurbs(Arc::new(s.clone()));
    let (u, w) = s.project(p, None);
    (s.eval(u, w) - p).norm()
}

/// The arc about `c` square to `d` from `a` round to `b`.
fn eave_arc(c: P3, d: V3, a: P3, b: P3, r: f64) -> NurbsCurve {
    let x = (a - c).normalize();
    let mut y = d.cross(&x).normalize();
    let q = b - c;
    let mut angle = q.dot(&y).atan2(q.dot(&x));
    if angle < 0.0 {
        y = -y;
        angle = -angle;
    }
    Curve::Circle { c, x, y, r }.to_nurbs(0.0, angle)
}

/// The eight straight eaves: two arcs along each side.
fn straight_sheets() -> Result<Vec<NurbsSurface>, Refusal> {
    let mut out = Vec::new();
    for p in &PROFILES {
        let d = v(p.axis).normalize();
        for i in 0..2 {
            let curve = eave_arc(
                P3::from(v(p.centres[i])),
                d,
                P3::from(v(p.points[i])),
                P3::from(v(p.points[i + 1])),
                [0.75, 0.4][i],
            );
            let rows = curve
                .cps
                .iter()
                .map(|h| p.range.iter().map(|t| super::tools::shifted(h, d * *t)).collect())
                .collect();
            out.push(NurbsSurface::new(curve.degree, 1, curve.knots.clone(), vec![0.0, 0.0, 1.0, 1.0], rows)?);
        }
    }
    Ok(out)
}

/// A corner net's two end rows put on the exact arcs of the sides they join: the ends' weights
/// kept, the conic's poles and its middle weight changed.
fn fit_corner_ends(surface: &mut NurbsSurface) -> Result<(), Refusal> {
    for index in [0, surface.cps.len() - 1] {
        let row = &surface.cps[index];
        if row.len() != 3 || surface.dv != 2 {
            return Err("corner end is not a rational quadratic".into());
        }
        let inner = pt(&row[2]);
        let mut best = (f64::INFINITY, P3::origin(), V3::zeros(), P3::origin());
        for p in &PROFILES {
            let axis = v(p.axis).normalize();
            for t in p.range {
                let wall = P3::from(v(p.points[0])) + axis * t;
                let gap = (wall - inner).norm();
                if gap < best.0 {
                    best = (gap, P3::from(v(p.centres[0])) + axis * t, axis, wall);
                }
            }
        }
        if best.0 > 1e-3 {
            return Err(Refusal::from(format!("corner wall end is {} from an exact side", best.0)));
        }
        let (centre, axis) = (best.1, best.2);
        let radial = pt(&row[0]) - centre;
        let a = (radial - axis * radial.dot(&axis)).normalize();
        let b = (best.3 - centre).normalize();
        let half = (a + b).normalize();
        let cosine = half.dot(&a);
        if cosine < 0.5 {
            return Err("corner end arc too wide".into());
        }
        let weights = [row[0].w, (row[0].w * row[2].w).sqrt() * cosine, row[2].w];
        let points = [centre + a * 0.75, centre + half * (0.75 / cosine), best.3];
        let fitted: Vec<H> =
            points.iter().zip(weights).map(|(p, w)| H::new(p.x * w, p.y * w, p.z * w, w)).collect();
        let before = NurbsCurve::new(2, surface.kv.clone(), row.clone())?;
        let after = NurbsCurve::new(2, surface.kv.clone(), fitted.clone())?;
        let (t0, t1) = before.range();
        let max = (0..=32)
            .map(|i| t0 + (t1 - t0) * i as f64 / 32.0)
            .map(|t| (before.point(t) - after.point(t)).norm())
            .fold(0.0, f64::max);
        if max > 1e-3 {
            return Err("corner circle fit exceeds source uncertainty".into());
        }
        surface.cps[index] = fitted;
    }
    Ok(())
}

/// A short lip ended on the section `target` of the lip it joins: each of its three columns of
/// poles cut where it reaches that section's pole.
fn fit_short_lip(a: &NurbsSurface, target: &NurbsCurve) -> Result<NurbsSurface, Refusal> {
    if a.dv != 2 || target.degree != 2 || a.cps[0].len() != 3 || target.cps.len() != 3 {
        return Err("short lip needs quadratic profiles".into());
    }
    let mut columns = Vec::new();
    for j in 0..3 {
        let c = NurbsCurve::new(a.du, a.ku.clone(), a.cps.iter().map(|r| r[j]).collect())?;
        let (distance, t) = off_curve(&c, &pt(&target.cps[j]));
        if distance > 0.005 {
            return Err("short lip pole misses measured column".into());
        }
        let mut c = c.split(t)?.0;
        let (lo, hi) = c.range();
        for knot in &mut c.knots {
            *knot = (*knot - lo) / (hi - lo);
        }
        columns.push(c);
    }
    let mut knots: Vec<f64> = columns
        .iter()
        .flat_map(|c| c.knots.iter().copied())
        .filter(|t| *t > 1e-12 && *t < 1.0 - 1e-12)
        .collect();
    knots.sort_by(f64::total_cmp);
    knots.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
    let count_at = |c: &NurbsCurve, t: f64| c.knots.iter().filter(|k| (**k - t).abs() < 1e-12).count();
    for t in knots {
        let count = columns.iter().map(|c| count_at(c, t)).max().unwrap();
        for c in &mut columns {
            for _ in count_at(c, t)..count {
                *c = c.insert_knot(t);
            }
        }
    }
    if columns.iter().any(|c| c.cps.len() != columns[0].cps.len()) {
        return Err("short lip knot unification failed".into());
    }
    let mut rows: Vec<Vec<H>> =
        (0..columns[0].cps.len()).map(|i| columns.iter().map(|c| c.cps[i]).collect()).collect();
    let old = rows.last().unwrap();
    let mut end = target.cps.clone();
    let lambda = ((old[2].w / old[0].w) / (end[2].w / end[0].w)).sqrt();
    let scale = old[0].w / end[0].w;
    for (i, p) in end.iter_mut().enumerate() {
        *p *= scale * lambda.powi(i as i32);
    }
    *rows.last_mut().unwrap() = end;
    let fitted = NurbsSurface::new(a.du, 2, columns[0].knots.clone(), a.kv.clone(), rows)?;
    let ((_, _), (v0, v1)) = a.range();
    let mut max: f64 = 0.0;
    for i in 0..=12 {
        for j in 0..=12 {
            let p = fitted.point(i as f64 / 12.0, v0 + (v1 - v0) * j as f64 / 12.0);
            max = max.max(off_surface(a, &p));
        }
    }
    if max > 0.005 {
        return Err("short lip fit exceeds measured source slack".into());
    }
    Ok(fitted)
}

/// `curves` in order round a loop, each run so that it starts where the one before ends, its
/// last pole put on the next's start.
fn chained(mut remaining: Vec<NurbsCurve>, what: &str) -> Result<Vec<NurbsCurve>, Refusal> {
    let mut ordered = vec![remaining.remove(0)];
    while !remaining.is_empty() {
        let prev = ordered.last().unwrap();
        let end = prev.point(prev.range().1);
        let mut best = (f64::INFINITY, 0, false);
        for (i, c) in remaining.iter().enumerate() {
            let (a, b) = c.range();
            for (t, reverse) in [(a, false), (b, true)] {
                let d = (c.point(t) - end).norm();
                if d < best.0 {
                    best = (d, i, reverse);
                }
            }
        }
        if best.0 > 1e-6 {
            return Err(Refusal::from(format!("{what}: a gap of {}", best.0)));
        }
        let c = remaining.remove(best.1);
        ordered.push(if best.2 { c.reversed() } else { c });
    }
    for i in 0..ordered.len() {
        let next = &ordered[(i + 1) % ordered.len()];
        let target = next.point(next.range().0);
        let c = &mut ordered[i];
        if (c.point(c.range().1) - target).norm() > 1e-6 {
            return Err(Refusal::from(format!("{what}: the loop does not close")));
        }
        let h = c.cps.last_mut().unwrap();
        *h = H::new(target.x * h.w, target.y * h.w, target.z * h.w, h.w);
    }
    Ok(ordered)
}

/// Whether two curves are one, run either way.
fn same(a: &NurbsCurve, b: &NurbsCurve) -> bool {
    let ((a0, a1), (b0, b1)) = (a.range(), b.range());
    let ends = |x: P3, y: P3| (a.point(a0) - x).norm() < 1e-6 && (a.point(a1) - y).norm() < 1e-6;
    (ends(b.point(b0), b.point(b1)) || ends(b.point(b1), b.point(b0)))
        && (1..8).all(|i| off_curve(b, &a.point(a0 + (a1 - a0) * i as f64 / 8.0)).0 < 1e-6)
}

/// An eave's face and the curves round it.
struct Part {
    face: BodyId,
    rim: Vec<NurbsCurve>,
}

fn whole(k: &mut K, s: &NurbsSurface) -> Result<Part, Refusal> {
    let ((u0, u1), (v0, v1)) = s.range();
    Ok(Part {
        face: sheet(k, s)?,
        rim: vec![s.iso_u_curve(u0), s.iso_u_curve(u1), s.iso_v_curve(v0), s.iso_v_curve(v1)],
    })
}

/// A corner's net kept between its three lips' edges on it and its inner edge.
fn corner(k: &mut K, s: &NurbsSurface, lips: &[NurbsSurface]) -> Result<Part, Refusal> {
    let ((u0, u1), (_, v1)) = s.range();
    let mut boundary = Vec::new();
    for lip in lips {
        let (a, b) = lip.range().1;
        let mut choices: Vec<(f64, NurbsCurve)> = [a, b]
            .iter()
            .map(|&w| {
                let c = lip.iso_v_curve(w);
                let (t0, t1) = c.range();
                (off_surface(s, &c.point((t0 + t1) * 0.5)), c)
            })
            .collect();
        choices.sort_by(|a, b| a.0.total_cmp(&b.0));
        boundary.push(choices.remove(0).1);
    }
    let cut: Vec<PathCurve> = boundary.iter().map(|c| PathCurve::Bspline(c.to_bspline())).collect();
    let ends: Vec<P3> = boundary.iter().flat_map(|c| [c.point(c.range().0), c.point(c.range().1)]).collect();
    for edge in [s.iso_u_curve(u0), s.iso_u_curve(u1)] {
        let (distance, t) =
            ends.iter().map(|p| off_curve(&edge, p)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        if distance > 1e-6 {
            return Err("corner-to-side end outside join tolerance".into());
        }
        boundary.push(edge.split(t)?.1);
    }
    let inner = s.iso_v_curve(v1);
    let within = inner.point((inner.range().0 + inner.range().1) * 0.5);
    boundary.push(inner);
    let rim = chained(boundary, "corner boundary")?;
    let face = sheet(k, s)?;
    let id = k.faces(face)?[0].id;
    let split = k.split_faces(face, &[id], &SplitTool::Curves(cut))?.first()?;
    let kept = k
        .faces(split)?
        .into_iter()
        .min_by(|a, b| (a.center - within).norm().total_cmp(&(b.center - within).norm()))
        .ok_or("a corner split into nothing")?
        .id;
    Ok(Part { face: k.copy_faces(split, &[kept])?.first()?, rim })
}

/// The edges of a sheet on the plane n·p = d.
fn level(k: &K, body: BodyId, n: V3, d: f64) -> Result<Vec<FillCurve>, Refusal> {
    let at = |p: &P3| (n.dot(&p.coords) - d).abs() < 1e-6;
    Ok(edges(k, body, |e| at(&e.start) && at(&e.mid) && at(&e.end))?
        .into_iter()
        .map(|edge| FillCurve::Edge { body, edge })
        .collect())
}

/// The wheelhouse under its eaves, up to the roof's plane.
fn lower(k: &mut K) -> Result<BodyId, Refusal> {
    let debug = std::env::var("BENCHY_DEBUG").is_ok();
    let straight = straight_sheets()?;
    let mut nets = roof_corner_nets::surfaces()?;
    for surface in &mut nets[..4] {
        fit_corner_ends(surface)?;
    }
    for (short, long) in [(12usize, 11usize), (13, 14)] {
        let b = &nets[long];
        let curve = b.iso_u_curve(b.range().0 .1).reversed();
        nets[short] = fit_short_lip(&nets[short], &curve)?;
    }
    let mut parts = Vec::new();
    for s in &straight {
        parts.push(whole(k, s)?);
    }
    for (index, s) in nets.iter().enumerate() {
        parts.push(if index < 4 { corner(k, s, &nets[4 + index * 3..7 + index * 3])? } else { whole(k, s)? });
    }
    let mut inner: Vec<NurbsCurve> = straight.iter().step_by(2).map(|s| s.iso_u_curve(s.range().0 .0)).collect();
    inner.extend(nets[..4].iter().map(|s| s.iso_v_curve(s.range().1 .1)));
    let inner = chained(inner, "roof inner chain")?;
    // A rim curve two eaves share joins them; one of the inner chain goes down the wall; the
    // rest go up to the roof's plane.
    let mut outer = Vec::new();
    let mut shared = 0;
    for (i, part) in parts.iter().enumerate() {
        for c in &part.rim {
            if inner.iter().any(|w| same(c, w)) {
                continue;
            }
            if parts.iter().enumerate().any(|(j, other)| j != i && other.rim.iter().any(|o| same(c, o))) {
                shared += 1;
                continue;
            }
            outer.push(c.clone());
        }
    }
    if debug {
        eprintln!("roof: {} eaves, {} shared rims, {} outer, {} inner", parts.len(), shared, outer.len(), inner.len());
    }
    let n = normal();
    let mut faces: Vec<BodyId> = parts.iter().map(|p| p.face).collect();
    let mut top = Vec::new();
    for c in &outer {
        let wall = ruled(k, c, lifted)?;
        top.extend(level(k, wall, n, HEIGHT)?);
        faces.push(wall);
    }
    faces.push(k.fill(&FillSpec { curves: top, source: 0 })?.first()?);
    // Down the walls: a corner's curve slides along its corner's upright edge to the deck.
    let back = v3(0.999657324976, 0.0, 0.02617694830785);
    let front = v3(-0.996917333733, 0.0, 0.07845909572786);
    let mut bottoms: Vec<Option<NurbsCurve>> = vec![None; inner.len()];
    for (i, c) in inner.iter().enumerate() {
        if c.degree == 1 {
            continue;
        }
        let (t0, t1) = c.range();
        let mid = c.point((t0 + t1) * 0.5);
        let side = v3(0.05545101143225, -0.998118205779 * mid.y.signum(), 0.02617694830789);
        let axis = side.cross(if mid.x < 3.0 { &back } else { &front }).normalize();
        let mut bottom = c.clone();
        for h in &mut bottom.cps {
            let along = (8.5 * h.w - h.z) / axis.z;
            *h = H::new(h.x + along * axis.x, h.y + along * axis.y, 8.5 * h.w, h.w);
        }
        bottoms[i] = Some(bottom);
    }
    for i in 0..inner.len() {
        if bottoms[i].is_some() {
            continue;
        }
        let previous = bottoms[(i + inner.len() - 1) % inner.len()].as_ref().ok_or("nonalternating roof boundary")?;
        let next = bottoms[(i + 1) % inner.len()].as_ref().ok_or("nonalternating roof boundary")?;
        let (a, b) = (previous.point(previous.range().1), next.point(next.range().0));
        bottoms[i] = Some(NurbsCurve::new(1, vec![0.0, 0.0, 1.0, 1.0], vec![hom(a), hom(b)])?);
    }
    let mut floor = Vec::new();
    for (c, bottom) in inner.iter().zip(&bottoms) {
        let bottom = bottom.as_ref().unwrap();
        if bottom.cps.len() != c.cps.len() {
            return Err("cabin wall profile mismatch".into());
        }
        let rows = c.cps.iter().zip(&bottom.cps).map(|(p, q)| vec![*p, *q]).collect();
        let wall = sheet(k, &NurbsSurface::new(c.degree, 1, c.knots.clone(), vec![0.0, 0.0, 1.0, 1.0], rows)?)?;
        floor.extend(level(k, wall, V3::z(), 8.5)?);
        faces.push(wall);
    }
    faces.push(k.fill(&FillSpec { curves: floor, source: 0 })?.first()?);
    Ok(k.sew_solid(&faces, 1e-6)?.first()?)
}

/// The roof's crown: its outline (four straight sides, four corners of 1.4) slid 3 down from
/// its plane, its top's rim rounded 0.4.
fn crown(k: &mut K) -> Result<BodyId, Refusal> {
    let n = normal();
    let u = v3(n.z, 0.0, -n.x);
    let w = V3::y();
    let atop = |p: P3| p + n * (HEIGHT - n.dot(&p.coords));
    let ca = atop(p3(-7.589105648637917, 7.284389614462, 38.246018006350134));
    let cf = atop(p3(12.5547951376, 8.455606804568, 39.783805002183));
    let pa = atop(p3(-7.631199271279877, 8.682055785289, 37.84011481363101));
    let pf = atop(p3(12.572355564855679, 9.855495647416, 39.78549587900906));
    let aa = (pa - ca).dot(&w).atan2((pa - ca).dot(&u));
    let af = (pf - cf).dot(&w).atan2((pf - cf).dot(&u));
    let mirror = |p: P3| p3(p.x, -p.y, p.z);
    let turn = |c: P3, a: f64, b: f64| arc(c, u, w, 1.4, b, a);
    let back = ca - u * 1.4;
    let front = cf + u * 1.4;
    let curves = [
        turn(ca, aa, PI),
        line(pa, pf),
        turn(cf, 0.0, af),
        line(front, mirror(front)),
        turn(mirror(cf), -af, 0.0),
        line(mirror(pf), mirror(pa)),
        turn(mirror(ca), -PI, -aa),
        line(mirror(back), back),
    ];
    let raw = prism(k, &curves, -n, 3.0)?;
    let at = |p: &P3| (n.dot(&p.coords) - HEIGHT).abs() < 1e-7;
    let rim = edges(k, raw, |e| at(&e.start) && at(&e.end))?;
    round(k, raw, &rim, 0.4, "roof crown's rim")
}

/// The wheelhouse: what is under the eaves below 0.4 under the roof's plane, the crown above.
pub fn build(k: &mut K) -> Result<BodyId, Refusal> {
    let body = lower(k)?;
    if std::env::var("BENCHY_STAGE").as_deref() == Ok("roof_lower") {
        return Ok(body);
    }
    let n = normal();
    let u = v3(n.z, 0.0, -n.x);
    let clip = |k: &mut K| {
        cell(
            k,
            &[
                (NORMAL, HEIGHT - 0.4),
                (NORMAL, HEIGHT + 10.0),
                ([u.x, u.y, u.z], -50.0),
                ([u.x, u.y, u.z], 50.0),
                ([0.0, 1.0, 0.0], -50.0),
                ([0.0, 1.0, 0.0], 50.0),
            ],
            P3::from(n * (HEIGHT + 1.0)),
        )
    };
    let above = clip(k)?;
    let below = cut(k, body, above).map_err(|e| format!("crown lower cut: {e}"))?;
    let crown = crown(k)?;
    let above = clip(k)?;
    let upper = common(k, crown, above).map_err(|e| format!("crown upper cut: {e}"))?;
    let _ = (boolean, BoolOp::Union);
    union(k, below, upper).map_err(|e| Refusal::from(format!("crown join: {e}")))
}
