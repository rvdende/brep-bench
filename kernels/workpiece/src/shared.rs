//! Helpers the case files share: Workpiece's operations, wrapped as a case calls them.

#![allow(unused_imports)]

use crate::Grade;
use crate::scene::{Scene, sound};
use glam::DQuat;
use std::f64::consts::FRAC_PI_2;
use workpiece_boolean::{Op, Solid, combine};
use workpiece_core::math::Point3;
use workpiece_core::math::{from_angle, rotation, rotation_x, rotation_y, rotation_z};
use workpiece_shape::{BlendShape, By, Section, blend_solid, drafted, thicken, thickened};

pub const ID: DQuat = DQuat::IDENTITY;

/// A case's solid, or how building it failed.
pub type Built = Result<Solid, Grade>;

pub fn apply(op: Op, a: &Solid, b: &Solid) -> Built {
    combine(op, a, b)
        .map(|o| o.solid)
        .map_err(|why| Grade::Refused(why.to_string()))
}

pub fn setup<T>(made: anyhow::Result<T>) -> Result<T, Grade> {
    made.map_err(|e| Grade::Crashed(format!("setup: {e:#}")))
}

/// The block between two corners.
pub fn block(s: &mut Scene, lo: [f64; 3], hi: [f64; 3]) -> Built {
    let at = std::array::from_fn(|k| (lo[k] + hi[k]) / 2.0);
    let size = std::array::from_fn(|k| hi[k] - lo[k]);
    setup(s.cube(at, size, ID))
}

/// A cylinder along z, x or y (`axis` 2, 0, 1) from `from` to `to` on
/// that axis, through `at` on the others, its seam turned by `seam`.
pub fn rod(
    s: &mut Scene,
    axis: usize,
    at: [f64; 2],
    from: f64,
    to: f64,
    radius: f64,
    seam: f64,
) -> Built {
    let (turn, base) = match axis {
        0 => (rotation_y(FRAC_PI_2), [from, at[0], at[1]]),
        1 => (rotation_x(-FRAC_PI_2), [at[0], from, at[1]]),
        _ => (ID, [at[0], at[1], from]),
    };
    setup(s.cylinder(base, radius, to - from, turn * rotation_z(seam)))
}

pub fn ball(s: &mut Scene, at: [f64; 3], radius: f64, turn: DQuat) -> Built {
    setup(s.ball(at, radius, turn))
}

/// What turns the y axis solids are turned about into the z axis.
pub fn upright() -> DQuat {
    rotation_x(FRAC_PI_2)
}

/// The torus about z around the origin, turned about z by `seam`.
pub fn torus(s: &mut Scene, major: f64, minor: f64, seam: f64) -> Built {
    setup(s.turned(
        [0.0; 3],
        rotation_z(seam) * upright(),
        &[],
        Some(([major, 0.0], minor)),
        None,
    ))
}

/// The cone about z with its tip at height `tip` and its base of
/// `radius` at height `base`.
pub fn cone(s: &mut Scene, tip: f64, base: f64, radius: f64) -> Built {
    let h = base - tip;
    setup(s.turned(
        [0.0, 0.0, tip],
        upright(),
        &[[0.0, 0.0], [radius, h], [0.0, h]],
        None,
        None,
    ))
}

/// The paraboloid x² + y² = `p`·z about z from its vertex at the origin
/// up to the height `top`, closed flat there.
pub fn paraboloid(s: &mut Scene, p: f64, top: f64) -> Built {
    setup(s.turned(
        [0.0; 3],
        upright(),
        &[],
        None,
        Some([(p * top).sqrt(), top]),
    ))
}

pub fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6
}

/// The edges of `solid` that `take` takes by their start, middle and
/// end.
pub fn pick(solid: &Solid, take: impl Fn(Point3, Point3, Point3) -> bool) -> Vec<usize> {
    (0..solid.edges.len())
        .filter(|&e| {
            let edge = &solid.edges[e];
            take(
                edge.point(edge.range.0),
                edge.point(edge.middle()),
                edge.point(edge.range.1),
            )
        })
        .collect()
}

/// The first face along edge `e` of `solid`: the one a chamfer's first
/// distance is across.
pub fn first_face(solid: &Solid, e: usize) -> usize {
    solid
        .faces
        .iter()
        .position(|f| {
            f.loops.iter().flatten().any(|step| {
                matches!(step.walk, workpiece_boolean::model::Walk::Edge { edge, .. } if edge == e)
            })
        })
        .unwrap_or(0)
}

/// Whether face `f` of `solid` faces up.
pub fn is_top(solid: &Solid, f: usize) -> bool {
    let face = &solid.faces[f];
    let (u, v) = face.surface.domain();
    let (_, du, dv) = face
        .surface
        .derivatives_at((u.0 + u.1) / 2.0, (v.0 + v.1) / 2.0);
    du.cross(dv).normalize_or_zero().z.abs() > 0.99
}

pub fn round(radius: f64) -> BlendShape {
    growing(radius, radius)
}

/// A round whose radius grows from `from` at its edge's start to `to`.
pub fn growing(from: f64, to: f64) -> BlendShape {
    BlendShape::Fillet {
        by: By::Radius,
        size: from,
        until: (from != to).then_some(to),
        section: Section::Circular,
        rho: 0.5,
        second: None,
    }
}

/// A round of two distances: `first` across the first face, `second` across the second, its
/// section the circular round's stretched across the faces.
pub fn unequal(first: f64, second: f64) -> BlendShape {
    BlendShape::Fillet {
        by: By::Distance,
        size: first,
        until: None,
        section: Section::Circular,
        rho: 0.5,
        second: Some(second),
    }
}

pub fn flat(first: f64, second: f64) -> BlendShape {
    BlendShape::chamfer(first, second)
}

/// A chamfer whose distances grow evenly along its edge from `first`
/// and `second` at the edge's start to `until` at its end.
pub fn flat_growing(first: f64, second: f64, until: [f64; 2]) -> BlendShape {
    BlendShape::Chamfer {
        first,
        second,
        angle: None,
        until: Some(until),
    }
}

/// `solid` with its edges `edges` blended: refused where the kernel
/// says it cannot.
pub fn blended(solid: &Solid, edges: &[usize], shape: &BlendShape, corners: bool) -> Built {
    if edges.is_empty() {
        return Err(Grade::Crashed("setup: no edge to blend was found".into()));
    }
    blend_solid(solid, "blend", edges, shape, corners)
        .map_err(|why| Grade::Refused(format!("{why:#}")))
}

/// The faces of `solid` that are where `at` says: all along their
/// edges, and in their middle.
pub fn faces_at(solid: &Solid, at: impl Fn(Point3) -> bool) -> Vec<usize> {
    (0..solid.faces.len())
        .filter(|&f| {
            let face = &solid.faces[f];
            let mut seen = Vec::new();
            for step in face.loops.iter().flatten() {
                let (a, b) = solid.span(step);
                for k in [0.0, 0.3, 0.7, 1.0] {
                    seen.push(step.pcurve.point_at(a + (b - a) * k));
                }
            }
            let Some(&first) = seen.first() else {
                return false;
            };
            let middle = seen.iter().fold(first * 0.0, |sum, uv| sum + *uv) / seen.len() as f64;
            seen.push(middle);
            seen.iter().all(|uv| at(face.surface.point_at(uv.x, uv.y)))
        })
        .collect()
}

/// The L-shaped plate of the offset and shell cases, 8 high.
pub fn l_plate(s: &mut Scene) -> Built {
    let long = block(s, [0.0, 0.0, 0.0], [20.0, 5.0, 8.0])?;
    let short = block(s, [0.0, 5.0, 0.0], [5.0, 15.0, 8.0])?;
    apply(Op::Union, &long, &short)
}

/// Outlines to sweep, side by side.
pub mod hand {
    use workpiece_core::math::Point2;
    use workpiece_shape::swept::{Sides, Weighted};

    /// An outline to sweep, side after side.
    #[derive(Default)]
    pub struct Sided {
        /// Its sides.
        pub sides: Sides,
        /// Their control points.
        pub points: Weighted,
    }

    impl Sided {
        /// A straight side.
        pub fn line(&mut self, from: Point2, to: Point2) {
            self.sides.push((1, vec![0.0, 0.0, 1.0, 1.0], 2));
            self.points.extend([(from, 1.0), (to, 1.0)]);
        }

        /// An arc of less than half the circle of `radius` about
        /// `centre`, between the directions `from` and `to` from the
        /// centre (each of length 1).
        pub fn arc(&mut self, centre: Point2, radius: f64, from: Point2, to: Point2) {
            let cos = from.dot(to);
            self.sides.push((2, vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 3));
            self.points.extend([
                (centre + from * radius, 1.0),
                (
                    centre + (from + to) * (radius / (1.0 + cos)),
                    ((1.0 + cos) / 2.0).sqrt(),
                ),
                (centre + to * radius, 1.0),
            ]);
        }

        /// A Bézier side through its control points `hull`.
        pub fn bezier(&mut self, hull: &[Point2]) {
            let degree = hull.len().saturating_sub(1);
            let mut knots = vec![0.0; degree + 1];
            knots.extend(std::iter::repeat_n(1.0, degree + 1));
            self.sides.push((degree, knots, hull.len()));
            self.points.extend(hull.iter().map(|p| (*p, 1.0)));
        }
    }
}

/// The solid the outline with these `sides`, whose control points are
/// `at` each share of the way, makes carried straight from `from` to
/// `to` with its y along `up`.
pub fn carried(
    sides: &workpiece_shape::swept::Sides,
    at: &dyn Fn(f64) -> workpiece_shape::swept::Weighted,
    from: Point3,
    to: Point3,
    up: Point3,
    size: f64,
) -> Built {
    use workpiece_core::world::topo::Curve3;
    use workpiece_shape::swept::{Outline, swept};
    let path = Curve3::line(from, to).map_err(|e| Grade::Crashed(format!("setup: {e}")))?;
    let outline = Outline {
        sides: sides.clone(),
        at,
    };
    swept("carried", &outline, &path, (0.0, 1.0), up, size)
        .map_err(|why| Grade::Refused(format!("{why:#}")))
}

/// The block everything straight under `top` makes, down to the floor at
/// z = 0: the kernel's solid under a surface.
pub fn block_under(top: &workpiece_core::world::topo::NurbsSurface) -> Built {
    workpiece_boolean::under("block", top, Point3::ZERO, Point3::Z)
        .map_err(|why| Grade::Refused(why.to_string()))
}

/// What a kernel operation on a solid made, or how setting it up failed.
pub fn made(made: Result<Solid, workpiece_core::world::topo::NurbsError>) -> Built {
    made.map_err(|e| Grade::Crashed(format!("setup: {e}")))
}

/// The surface over an even or uneven grid: of `degrees` and `knots`
/// along x and y, its control point (i, j) at `xs[i]`, `ys[j]` and the
/// height `heights[i][j]`, with the weight `weights[j]` (the same along
/// x).
pub fn graph(
    degrees: (usize, usize),
    knots: (Vec<f64>, Vec<f64>),
    xs: &[f64],
    ys: &[f64],
    heights: &dyn Fn(usize, usize) -> f64,
    weights: Option<&[f64]>,
) -> Result<workpiece_core::world::topo::NurbsSurface, Grade> {
    let mut points = Vec::new();
    let mut all = Vec::new();
    for (i, x) in xs.iter().enumerate() {
        for (j, y) in ys.iter().enumerate() {
            points.push(Point3::new(*x, *y, heights(i, j)));
            all.push(weights.map_or(1.0, |w| w[j]));
        }
    }
    workpiece_core::world::topo::NurbsSurface::new(
        degrees.0,
        degrees.1,
        knots.0,
        knots.1,
        xs.len(),
        ys.len(),
        points,
        Some(all),
    )
    .map_err(|e| Grade::Crashed(format!("setup: {e}")))
}

/// The knots of one Bézier piece of `degree`.
pub fn bezier_knots(degree: usize) -> Vec<f64> {
    let mut knots = vec![0.0; degree + 1];
    knots.extend(std::iter::repeat_n(1.0, degree + 1));
    knots
}

/// The block under the bicubic Bézier dome of brep-bench's nurbs cases.
pub fn bezier_dome() -> Built {
    let heights = [
        [4.0, 6.0, 7.0, 5.0],
        [6.0, 14.0, 12.0, 7.0],
        [5.0, 13.0, 16.0, 8.0],
        [3.0, 6.0, 8.0, 6.0],
    ];
    let grid: Vec<f64> = (0..4).map(|k| 20.0 * f64::from(k) / 3.0).collect();
    let top = graph(
        (3, 3),
        (bezier_knots(3), bezier_knots(3)),
        &grid,
        &grid,
        &|i, j| heights[i][j],
        None,
    )?;
    block_under(&top)
}

/// The block on the square of half side 12 under a barrel vault: an
/// arch of radius 15 about the line y = 0, z = 1, as a surface straight
/// along x and one weighted quadratic arc along y.
pub fn barrel_vault() -> Built {
    let top = graph(
        (1, 2),
        (bezier_knots(1), bezier_knots(2)),
        &[-12.0, 12.0],
        &[-12.0, 0.0, 12.0],
        &|_, j| [10.0, 26.0, 10.0][j],
        Some(&[1.0, 0.6, 1.0]),
    )?;
    block_under(&top)
}
/// What a kernel operation made, or its refusal, in its own words.
pub fn done<T>(made: anyhow::Result<T>) -> Result<T, Grade> {
    made.map_err(|why| Grade::Refused(format!("{why:#}")))
}

/// What turns the z axis into the way `along`.
pub fn toward(along: [f64; 3]) -> DQuat {
    DQuat::from_rotation_arc(glam::DVec3::Z, glam::DVec3::from_array(along).normalize())
}

/// The cylinder of `radius` whose axis starts at `start` and runs `length` the way `along`.
pub fn rod_along(
    s: &mut Scene,
    start: [f64; 3],
    along: [f64; 3],
    length: f64,
    radius: f64,
) -> Built {
    setup(s.cylinder(start, radius, length, toward(along)))
}

/// The cone with its apex at `apex` and its base, a disk of `radius`, `height` from it the way
/// `along`.
pub fn cone_along(
    s: &mut Scene,
    apex: [f64; 3],
    along: [f64; 3],
    height: f64,
    radius: f64,
) -> Built {
    setup(s.turned(
        apex,
        toward(along) * upright(),
        &[[0.0, 0.0], [radius, height], [0.0, height]],
        None,
        None,
    ))
}
