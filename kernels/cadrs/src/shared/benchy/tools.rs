//! What the boat's parts are drawn with: outlines of lines, arcs and B-splines in space put on
//! a sketch plane, convex cells between planes, faces on B-spline nets, and the continuation of
//! a net past its end.
use crate::bench::{extrude_along, P3, V3};
use crate::Refusal;
use cadrs_kernel::native::{NurbsCurve, NurbsSurface};
use cadrs_kernel::{
    BodyId, BsplineSurface, Curve2, DefaultKernel, EdgeId, EdgeInfo, FillSpec, Kernel, Loop, Plane, Profile,
};
use nalgebra::Vector4;

pub type H = Vector4<f64>;
pub type K = DefaultKernel;

/// A homogeneous pole as a point.
pub fn pt(h: &H) -> P3 {
    P3::new(h.x / h.w, h.y / h.w, h.z / h.w)
}

/// A point as a pole of weight 1.
pub fn hom(p: P3) -> H {
    H::new(p.x, p.y, p.z, 1.0)
}

/// A pole moved by `v`.
pub fn shifted(h: &H, v: V3) -> H {
    H::new(h.x + v.x * h.w, h.y + v.y * h.w, h.z + v.z * h.w, h.w)
}

/// A piece of an outline in space.
#[derive(Clone)]
pub enum Seg {
    Line(P3, P3),
    /// `c + r(cos a·x + sin a·y)` from the angle `a0` to `a1` (backwards when `a1` is less).
    Arc { c: P3, x: V3, y: V3, r: f64, a0: f64, a1: f64 },
    Nurbs(NurbsCurve),
}

pub fn line(a: P3, b: P3) -> Seg {
    Seg::Line(a, b)
}

/// The arc about `c` in the plane of `x` and `y` from the angle `a0` to `a1`.
pub fn arc(c: P3, x: V3, y: V3, r: f64, a0: f64, a1: f64) -> Seg {
    Seg::Arc { c, x: x.normalize(), y: y.normalize(), r, a0, a1 }
}

impl Seg {
    pub fn start(&self) -> P3 {
        match self {
            Seg::Line(a, _) => *a,
            Seg::Arc { c, x, y, r, a0, .. } => c + (x * a0.cos() + y * a0.sin()) * *r,
            Seg::Nurbs(n) => n.point(n.range().0),
        }
    }

    pub fn end(&self) -> P3 {
        match self {
            Seg::Line(_, b) => *b,
            Seg::Arc { c, x, y, r, a1, .. } => c + (x * a1.cos() + y * a1.sin()) * *r,
            Seg::Nurbs(n) => n.point(n.range().1),
        }
    }

    pub fn reversed(&self) -> Seg {
        match self {
            Seg::Line(a, b) => Seg::Line(*b, *a),
            Seg::Arc { c, x, y, r, a0, a1 } => Seg::Arc { c: *c, x: *x, y: *y, r: *r, a0: *a1, a1: *a0 },
            Seg::Nurbs(n) => Seg::Nurbs(n.reversed()),
        }
    }

    /// The piece mirrored in the plane y = 0, run the other way.
    pub fn mirrored(&self) -> Seg {
        let m = |p: &P3| P3::new(p.x, -p.y, p.z);
        let mv = |v: &V3| V3::new(v.x, -v.y, v.z);
        match self {
            Seg::Line(a, b) => Seg::Line(m(b), m(a)),
            Seg::Arc { c, x, y, r, a0, a1 } => Seg::Arc { c: m(c), x: mv(x), y: mv(y), r: *r, a0: *a1, a1: *a0 },
            Seg::Nurbs(n) => {
                let mut n = n.clone();
                for h in &mut n.cps {
                    h.y = -h.y;
                }
                Seg::Nurbs(n.reversed())
            }
        }
    }

    /// How far `p` is from the piece.
    pub fn distance(&self, p: &P3) -> f64 {
        match self {
            Seg::Line(a, b) => {
                let d = b - a;
                let t = ((p - a).dot(&d) / d.norm_squared()).clamp(0.0, 1.0);
                (p - (a + d * t)).norm()
            }
            Seg::Arc { c, x, y, r, a0, a1 } => {
                let q = p - c;
                let (u, v) = (q.dot(x), q.dot(y));
                let (lo, hi) = (a0.min(*a1), a0.max(*a1));
                if (v.atan2(u) - lo).rem_euclid(std::f64::consts::TAU) > hi - lo {
                    return (p - self.start()).norm().min((p - self.end()).norm());
                }
                let off = q - x * u - y * v;
                (u.hypot(v) - r).hypot(off.norm())
            }
            Seg::Nurbs(n) => {
                let (a, b) = n.range();
                let curve = cadrs_kernel::native::Curve::nurbs(n.clone());
                (curve.point(curve.closest(p, a, b)) - p).norm()
            }
        }
    }

    /// The piece on `plane`, which it must lie in.
    fn sketched(&self, plane: &Plane) -> Result<Curve2, Refusal> {
        let (xd, yd, n) = (plane.x_dir.into_inner(), plane.y_dir().into_inner(), plane.normal.into_inner());
        let flat = |p: P3| -> Result<[f64; 2], Refusal> {
            let q = p - plane.origin;
            if q.dot(&n).abs() > 1e-6 {
                return Err(Refusal::from(format!("an outline leaves its plane by {}", q.dot(&n))));
            }
            Ok([q.dot(&xd), q.dot(&yd)])
        };
        Ok(match self {
            Seg::Line(a, b) => Curve2::line(flat(*a)?, flat(*b)?),
            Seg::Arc { c, x, y, r, a0, a1 } => {
                let centre = flat(*c)?;
                let s = flat(self.start())?;
                let turn = if x.cross(y).dot(&n) > 0.0 { 1.0 } else { -1.0 };
                Curve2::arc(centre, *r, (s[1] - centre[1]).atan2(s[0] - centre[0]), (a1 - a0) * turn)
            }
            Seg::Nurbs(c) => {
                let poles = c.cps.iter().map(|h| flat(pt(h))).collect::<Result<Vec<_>, _>>()?;
                let weights: Vec<f64> =
                    if c.is_rational() { c.cps.iter().map(|h| h.w).collect() } else { Vec::new() };
                Curve2::spline(c.degree, &c.knots, &poles, &weights)
            }
        })
    }
}

/// The closed outline `segs` as a sketch loop on the plane through its start square to `normal`.
pub fn outline(segs: &[Seg], normal: V3) -> Result<(Plane, Loop), Refusal> {
    let plane = Plane::square_to(segs[0].start(), normal);
    Ok((plane, on(&plane, segs)?))
}

/// `segs` as a sketch loop on `plane`.
pub fn on(plane: &Plane, segs: &[Seg]) -> Result<Loop, Refusal> {
    Ok(Loop::new(segs.iter().map(|s| s.sketched(plane)).collect::<Result<_, _>>()?))
}

/// The outline `segs` slid `depth` along `dir`, square to its plane.
pub fn prism(k: &mut K, segs: &[Seg], dir: V3, depth: f64) -> Result<BodyId, Refusal> {
    prism_with_holes(k, segs, &[], dir, depth)
}

/// The region inside `outer` and outside each of `holes`, slid `depth` along `dir`.
pub fn prism_with_holes(
    k: &mut K,
    outer: &[Seg],
    holes: &[Vec<Seg>],
    dir: V3,
    depth: f64,
) -> Result<BodyId, Refusal> {
    let (plane, outer) = outline(outer, dir)?;
    let holes = holes.iter().map(|h| on(&plane, h)).collect::<Result<Vec<_>, _>>()?;
    extrude_along(k, &Profile::with_holes(plane, outer, holes), dir, depth)
}

/// The convex cell the planes n·p = d bound on the side of `inside`: each plane's face filled
/// between the cell's corners on it, sewn.
pub fn cell(k: &mut K, planes: &[([f64; 3], f64)], inside: P3) -> Result<BodyId, Refusal> {
    let unit: Vec<(V3, f64)> = planes
        .iter()
        .map(|&(n, d)| {
            let v = V3::new(n[0], n[1], n[2]);
            let l = v.norm();
            let (v, d) = (v / l, d / l);
            if v.dot(&inside.coords) - d > 0.0 { (-v, -d) } else { (v, d) }
        })
        .collect();
    let mut points: Vec<P3> = Vec::new();
    let mut on: Vec<Vec<usize>> = vec![Vec::new(); unit.len()];
    for a in 0..unit.len() {
        for b in a + 1..unit.len() {
            for c in b + 1..unit.len() {
                let (na, nb, nc) = (unit[a].0, unit[b].0, unit[c].0);
                let det = na.dot(&nb.cross(&nc));
                if det.abs() < 1e-9 {
                    continue;
                }
                let p = P3::from(
                    (nb.cross(&nc) * unit[a].1 + nc.cross(&na) * unit[b].1 + na.cross(&nb) * unit[c].1) / det,
                );
                if unit.iter().all(|(n, d)| n.dot(&p.coords) - d <= 1e-9) {
                    let i = match points.iter().position(|q| (q - p).norm() < 1e-9) {
                        Some(i) => i,
                        None => {
                            points.push(p);
                            points.len() - 1
                        }
                    };
                    for f in [a, b, c] {
                        if !on[f].contains(&i) {
                            on[f].push(i);
                        }
                    }
                }
            }
        }
    }
    let mut faces = Vec::new();
    for (f, (n, _)) in unit.iter().enumerate() {
        let ids = &on[f];
        if ids.len() < 3 {
            continue;
        }
        let c = P3::from(ids.iter().fold(V3::zeros(), |s, &i| s + points[i].coords) / ids.len() as f64);
        let u = (points[ids[0]] - c).normalize();
        let w = n.cross(&u);
        let mut ordered = ids.clone();
        ordered.sort_by(|&a, &b| {
            let (pa, pb) = (points[a] - c, points[b] - c);
            pa.dot(&w).atan2(pa.dot(&u)).total_cmp(&pb.dot(&w).atan2(pb.dot(&u)))
        });
        let plane = Plane::new(c, u, *n);
        let flat: Vec<[f64; 2]> = ordered
            .iter()
            .map(|&i| {
                let q = points[i] - c;
                [q.dot(&plane.x_dir), q.dot(&plane.y_dir())]
            })
            .collect();
        let sides: Vec<(Plane, Curve2)> = (0..flat.len())
            .map(|i| (plane, Curve2::line(flat[i], flat[(i + 1) % flat.len()])))
            .collect();
        faces.push(k.fill(&FillSpec::sketched(&sides))?.first()?);
    }
    Ok(k.sew_solid(&faces, 1e-6)?.first()?)
}

/// The face on a B-spline surface, over its whole range.
pub fn sheet(k: &mut K, s: &NurbsSurface) -> Result<BodyId, Refusal> {
    let rational = s.cps.iter().flatten().any(|h| (h.w - 1.0).abs() > 0.0);
    let surface = BsplineSurface {
        degree_u: s.du,
        degree_v: s.dv,
        knots_u: s.ku.clone(),
        knots_v: s.kv.clone(),
        poles: s.cps.iter().map(|row| row.iter().map(pt).collect()).collect(),
        weights: if rational { s.cps.iter().map(|row| row.iter().map(|h| h.w).collect()).collect() } else { Vec::new() },
    };
    Ok(k.bspline_face(&surface, None)?.first()?)
}

/// The surface ruled from each pole of `c` to where `to` puts it.
pub fn ruled_surface(c: &NurbsCurve, to: impl Fn(&H) -> H) -> Result<NurbsSurface, Refusal> {
    let rows = c.cps.iter().map(|h| vec![*h, to(h)]).collect();
    Ok(NurbsSurface::new(c.degree, 1, c.knots.clone(), vec![0.0, 0.0, 1.0, 1.0], rows)?)
}

/// The face ruled from `c` to where `to` puts its poles.
pub fn ruled(k: &mut K, c: &NurbsCurve, to: impl Fn(&H) -> H) -> Result<BodyId, Refusal> {
    sheet(k, &ruled_surface(c, to)?)
}

/// The `degree` poles a control line gains when its end span's polynomial runs on by `delta`
/// past its low or high end, in order.
fn continued(line: &[H], knots: &[f64], degree: usize, low: bool, delta: f64) -> Result<Vec<H>, Refusal> {
    let curve = NurbsCurve::new(degree, knots.to_vec(), line.to_vec())?;
    let spans = curve.bezier_segments();
    let (t0, t1, bezier) = if low { spans.first() } else { spans.last() }.ok_or("a curve has no span")?.clone();
    let ratio = if low { -delta / (t1 - t0) } else { 1.0 + delta / (t1 - t0) };
    let mut triangle = vec![bezier];
    for level in 1..=degree {
        let last = &triangle[level - 1];
        let next = (0..last.len() - 1).map(|i| last[i] * (1.0 - ratio) + last[i + 1] * ratio).collect();
        triangle.push(next);
    }
    Ok(if low {
        (0..degree).map(|i| triangle[degree - i][0]).collect()
    } else {
        (1..=degree).map(|j| triangle[j][degree - j]).collect()
    })
}

/// The knots of a clamped curve continued by `delta`: the old end knot kept `degree` times.
fn continued_knots(knots: &[f64], degree: usize, low: bool, delta: f64) -> Vec<f64> {
    let mut out = Vec::with_capacity(knots.len() + degree);
    if low {
        out.extend(std::iter::repeat_n(knots[0] - delta, degree + 1));
        out.extend_from_slice(&knots[1..]);
    } else {
        out.extend_from_slice(&knots[..knots.len() - 1]);
        out.extend(std::iter::repeat_n(knots[knots.len() - 1] + delta, degree + 1));
    }
    out
}

/// `c` run on past its low or high end by `delta` of its parameter, as its end span's own
/// polynomial.
pub fn extended_curve(c: &NurbsCurve, low: bool, delta: f64) -> Result<NurbsCurve, Refusal> {
    let strip = continued(&c.cps, &c.knots, c.degree, low, delta)?;
    let cps = if low { [strip, c.cps.clone()].concat() } else { [c.cps.clone(), strip].concat() };
    Ok(NurbsCurve::new(c.degree, continued_knots(&c.knots, c.degree, low, delta), cps)?)
}

/// A side of a surface's parameter rectangle.
#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    UMin,
    UMax,
    VMin,
    VMax,
}

/// `s` run on past one side by `delta` of its parameter, as its end spans' own polynomial.
pub fn extended_surface(s: &NurbsSurface, side: Side, delta: f64) -> Result<NurbsSurface, Refusal> {
    let low = matches!(side, Side::UMin | Side::VMin);
    if matches!(side, Side::VMin | Side::VMax) {
        let rows = s
            .cps
            .iter()
            .map(|row| {
                let strip = continued(row, &s.kv, s.dv, low, delta)?;
                Ok(if low { [strip, row.clone()].concat() } else { [row.clone(), strip].concat() })
            })
            .collect::<Result<Vec<_>, Refusal>>()?;
        return Ok(NurbsSurface::new(s.du, s.dv, s.ku.clone(), continued_knots(&s.kv, s.dv, low, delta), rows)?);
    }
    let columns = s.cps[0].len();
    let strips = (0..columns)
        .map(|j| {
            let line: Vec<H> = s.cps.iter().map(|row| row[j]).collect();
            continued(&line, &s.ku, s.du, low, delta)
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    let added: Vec<Vec<H>> = (0..s.du).map(|i| strips.iter().map(|strip| strip[i]).collect()).collect();
    let rows = if low { [added, s.cps.clone()].concat() } else { [s.cps.clone(), added].concat() };
    Ok(NurbsSurface::new(s.du, s.dv, continued_knots(&s.ku, s.du, low, delta), s.kv.clone(), rows)?)
}

/// The edges of `body`, its seams left out, that `keep` keeps.
pub fn edges(k: &K, body: BodyId, keep: impl Fn(&EdgeInfo) -> bool) -> Result<Vec<EdgeId>, Refusal> {
    Ok(k.edges(body)?.into_iter().filter(|e| !e.is_seam() && keep(e)).map(|e| e.id).collect())
}

pub fn volume(k: &K, body: BodyId) -> Result<f64, Refusal> {
    Ok(k.mass_properties(body)?.volume)
}

/// Whether `p`, moved across the boat onto the plane y = −20, lies on one of `segs`.
pub fn on_section(segs: &[Seg], p: &P3) -> bool {
    let q = P3::new(p.x, -20.0, p.z);
    segs.iter().any(|s| s.distance(&q) < 1e-6)
}

/// The surfaces of a body's faces.
pub fn surfaces(k: &K, body: BodyId) -> Result<Vec<cadrs_kernel::native::Surface>, Refusal> {
    Ok(k.get(body)?.faces().iter().map(|f| f.surf.clone()).collect())
}

/// The edges of `body` between two faces that meet at an angle, one of them on one of
/// `surfaces`, that `keep` keeps.
pub fn creases_on(
    k: &K,
    body: BodyId,
    surfaces: &[cadrs_kernel::native::Surface],
    keep: impl Fn(&EdgeInfo) -> bool,
) -> Result<Vec<EdgeId>, Refusal> {
    let own = self::surfaces(k, body)?;
    let from = |f: &Option<cadrs_kernel::FaceId>| f.is_some_and(|f| surfaces.contains(&own[f.0 as usize]));
    edges(k, body, |e| !e.smooth && e.faces.iter().all(Option::is_some) && e.faces.iter().any(from) && keep(e))
}

/// The outward normals of the two faces at an edge's middle.
pub fn normals(k: &K, body: BodyId, e: &EdgeInfo) -> Result<Option<[V3; 2]>, Refusal> {
    let [Some(a), Some(b)] = e.faces else { return Ok(None) };
    let at = |f| -> Result<V3, Refusal> { Ok(k.face_normals_at(body, f, &[e.mid])?[0]) };
    Ok(Some([at(a)?, at(b)?]))
}
