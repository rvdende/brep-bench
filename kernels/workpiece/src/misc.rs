//! Helpers of the scale, boolean, tangent, nurbs, cnc, singular, integration and fill cases.

use crate::prelude::*;
use std::f64::consts::FRAC_1_SQRT_2 as W;
use std::sync::Arc;
use workpiece_core::world::topo::{Curve3, NurbsSurface};

/// What setting up a curve or a surface the case gives made.
pub fn given<T>(made: Result<T, workpiece_core::world::topo::NurbsError>) -> Result<T, Grade> {
    made.map_err(|e| Grade::Crashed(format!("setup: {e}")))
}

/// The Bézier patch of `degrees` whose control point (i, j) is `at(i, j)`.
pub fn bezier_patch(
    degrees: (usize, usize),
    at: &dyn Fn(usize, usize) -> Point3,
) -> Result<NurbsSurface, Grade> {
    let (nu, nv) = (degrees.0 + 1, degrees.1 + 1);
    let points = (0..nu)
        .flat_map(|i| (0..nv).map(move |j| (i, j)))
        .map(|(i, j)| at(i, j))
        .collect();
    given(NurbsSurface::new(
        degrees.0,
        degrees.1,
        bezier_knots(degrees.0),
        bezier_knots(degrees.1),
        nu,
        nv,
        points,
        None,
    ))
}

/// The piece of `surface` over `u` and `v`, as a surface of its own: each row of its control net
/// cut down to `u` as the curve it is, then each column to `v` (the kernel's own trim of a curve).
pub fn sub_patch(
    surface: &NurbsSurface,
    u: (f64, f64),
    v: (f64, f64),
) -> Result<NurbsSurface, Grade> {
    let (du, dv) = surface.degrees();
    let (ku, kv) = surface.knots();
    let (nu, nv) = surface.counts();
    let w = surface.weights();
    // Rows along u, one for each j.
    let mut rows = Vec::new();
    for j in 0..nv {
        let points = (0..nu).map(|i| surface.control_point(i, j)).collect();
        let weights = (0..nu).map(|i| w[i * nv + j]).collect();
        let row = given(Curve3::new(du, ku.to_vec(), points, Some(weights)))?;
        rows.push(given(row.trimmed(u.0, u.1))?);
    }
    let mu = rows[0].control_points().len();
    let mut columns = Vec::new();
    for i in 0..mu {
        let points = rows.iter().map(|r| r.control_points()[i]).collect();
        let weights = rows.iter().map(|r| r.weights()[i]).collect();
        let column = given(Curve3::new(dv, kv.to_vec(), points, Some(weights)))?;
        columns.push(given(column.trimmed(v.0, v.1))?);
    }
    let mv = columns[0].control_points().len();
    let mut points = Vec::new();
    let mut weights = Vec::new();
    for c in &columns {
        points.extend_from_slice(c.control_points());
        weights.extend_from_slice(c.weights());
    }
    given(NurbsSurface::new(
        du,
        dv,
        rows[0].knots().to_vec(),
        columns[0].knots().to_vec(),
        mu,
        mv,
        points,
        Some(weights),
    ))
}

/// The ball of `radius` about `at` bounded by the standard biquadratic NURBS sphere (a 9 × 5 net,
/// its poles above and below its center, its seam on the +x side): one face, closed on its seam and
/// at its poles.
pub fn nurbs_ball(at: Point3, radius: f64) -> Built {
    let circle = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let circle_w = [1.0, W, 1.0, W, 1.0, W, 1.0, W, 1.0];
    let meridian = [(0.0, -1.0), (1.0, -1.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let meridian_w = [1.0, W, 1.0, W, 1.0];
    let (mut points, mut weights) = (Vec::new(), Vec::new());
    for (i, (cx, cy)) in circle.into_iter().enumerate() {
        for (j, (rho, z)) in meridian.into_iter().enumerate() {
            points.push(at + Point3::new(rho * cx, rho * cy, z) * radius);
            weights.push(circle_w[i] * meridian_w[j]);
        }
    }
    let surface = given(NurbsSurface::new(
        2,
        2,
        vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ],
        vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
        9,
        5,
        points,
        Some(weights),
    ))?;
    let face = done(workpiece_shape::whole(&Arc::new(surface), "ball"))?;
    done(workpiece_shape::knitted(&[face], "ball"))
}

/// What of `solid` is behind the plane through `at` across `normal`.
pub fn behind(solid: &Solid, at: Point3, normal: Point3) -> Built {
    done(workpiece_shape::halves(solid, at, normal)).map(|[_, behind]| behind)
}

/// Everything straight under `top` down to the plane through `origin` across `normal` (the side
/// of it `top` is on).
pub fn under_to(top: &NurbsSurface, origin: Point3, normal: Point3) -> Built {
    workpiece_boolean::under("block", top, origin, normal)
        .map_err(|why| Grade::Refused(why.to_string()))
}

/// A tool path in a level plane, of straight runs and arcs run on one after another: one rational
/// quadratic curve, a piece for each run and for each quarter turn (at most) of an arc.
pub struct Path {
    /// The height of the plane.
    pub z: f64,
    points: Vec<(Point3, f64)>,
}

impl Path {
    /// A path from (`x`, `y`) at the height `z`.
    pub fn from(x: f64, y: f64, z: f64) -> Self {
        Path {
            z,
            points: vec![(Point3::new(x, y, z), 1.0)],
        }
    }

    fn last(&self) -> Point3 {
        self.points.last().map_or(Point3::ZERO, |p| p.0)
    }

    /// Straight on to (`x`, `y`).
    pub fn line(&mut self, x: f64, y: f64) {
        let to = Point3::new(x, y, self.z);
        let from = self.last();
        self.points.extend([((from + to) / 2.0, 1.0), (to, 1.0)]);
    }

    /// Round the circle about (`x`, `y`) by the angle `turn` (anticlockwise seen from above where
    /// it is more than nothing).
    pub fn arc(&mut self, x: f64, y: f64, turn: f64) {
        let centre = Point3::new(x, y, self.z);
        let out = self.last() - centre;
        let pieces = (turn.abs() / FRAC_PI_2 - 1e-9).ceil().max(1.0) as usize;
        let step = turn / pieces as f64;
        for k in 0..pieces {
            let (a, b) = (step * k as f64, step * (k + 1) as f64);
            let middle = rotation_z((a + b) / 2.0) * out / libm::cos(step / 2.0);
            let end = rotation_z(b) * out;
            self.points.extend([
                (centre + middle, libm::cos(step / 2.0)),
                (centre + end, 1.0),
            ]);
        }
    }

    /// The path as one curve.
    pub fn curve(&self) -> Result<Curve3, Grade> {
        let pieces = (self.points.len() - 1) / 2;
        let mut knots = vec![0.0; 3];
        for k in 1..pieces {
            knots.extend([k as f64; 2]);
        }
        knots.extend([pieces as f64; 3]);
        let (points, weights) = self.points.iter().copied().unzip();
        given(Curve3::new(2, knots, points, Some(weights)))
    }
}

/// The angle of the way from `a` to `b`, in the plane.
pub fn heading(a: [f64; 2], b: [f64; 2]) -> f64 {
    libm::atan2(b[1] - a[1], b[0] - a[0])
}

/// The section `outline` (across the path and up, in its plane square to it) carried round the
/// closed path `path`, upright.
pub fn carried_round(outline: &hand::Sided, path: &Curve3, size: f64) -> Built {
    let at = |_: f64| -> Vec<(Point3, f64)> {
        outline
            .points
            .iter()
            .map(|(p, w)| (Point3::new(p.x, p.y, 0.0), *w))
            .collect()
    };
    done(workpiece_shape::swept::carried(
        "lap",
        &outline.sides,
        &at,
        path,
        path.domain(),
        (0.0, 1.0),
        Point3::Z,
        size,
        true,
    ))
}

/// A machine tool's program: the moves of its cutter, one after another, by where its tip goes.
/// A straight move slides the cutter; an arc (G2 or G3, about an upright line) turns it about that
/// line. (A cutter is round about its own axis, which the spindle spins it about all along: carried
/// round an arc without turning, it passes through what it does turned about the arc's centre.)
pub struct Program {
    /// Where the tip starts.
    pub start: Point3,
    /// Where the tip is.
    pub at: Point3,
    moves: Vec<workpiece_shape::moved::Motion>,
}

impl Program {
    /// A program whose tip starts at (`x`, `y`, `z`).
    pub fn from(x: f64, y: f64, z: f64) -> Self {
        Program {
            start: Point3::new(x, y, z),
            at: Point3::new(x, y, z),
            moves: Vec::new(),
        }
    }

    /// Straight on to (`x`, `y`, `z`).
    pub fn to(&mut self, x: f64, y: f64, z: f64) {
        let to = Point3::new(x, y, z);
        self.moves
            .push(workpiece_shape::moved::Motion::Slide { by: to - self.at });
        self.at = to;
    }

    /// Straight on to (`x`, `y`) at the height the tip is at.
    pub fn line(&mut self, x: f64, y: f64) {
        self.to(x, y, self.at.z);
    }

    /// Round the upright line through (`x`, `y`) by the angle `turn` (anticlockwise seen from above
    /// where it is more than nothing).
    pub fn arc(&mut self, x: f64, y: f64, turn: f64) {
        let centre = Point3::new(x, y, 0.0);
        self.moves.push(workpiece_shape::moved::Motion::turn(
            centre,
            Point3::Z,
            0.0,
            turn,
        ));
        self.at = centre + rotation_z(turn) * (self.at - centre);
    }

    /// The moves.
    pub fn moves(&self) -> &[workpiece_shape::moved::Motion] {
        &self.moves
    }
}
