//! Helpers for the swept cases: a revolve through part of a turn, and what an outline sweeps as it
//! is slid or screwed rigidly.

use crate::Grade;
use crate::scene::Piece;
use crate::shared::Built;
use glam::DQuat;
use workpiece_boolean::{Solid, read};
use workpiece_core::math::{Axis, Point2, Point3, rotation_z};
use workpiece_core::world::topo::Curve3;
use workpiece_core::world::{Datum, DatumFrame};
use workpiece_core::{Measure, Operation, Pose, Reference, Standalone};
use workpiece_ops_sketch::{Shape, Sketch};
use workpiece_ops_sweep::Revolve;
use workpiece_shape::swept::{Upright, along_path, helix};

/// What the kernel made, or its refusal in its own words.
pub fn kernel(made: anyhow::Result<Solid>) -> Built {
    made.map_err(|why| Grade::Refused(format!("{why:#}")))
}

/// All that `tool` passes through as `motion` moves it, where the sheet its contour sweeps folds
/// back inside that or comes back over itself: the kernel's sweep with that sheet trimmed, or its
/// refusal.
pub fn swept_whole(tool: &Solid, motion: &workpiece_shape::moved::Motion, id: &str) -> Built {
    kernel(workpiece_shape::moved::passed_trimmed(tool, motion, id))
}

/// A curve the case itself gives, or how setting it up failed.
pub fn given<T, E: std::fmt::Display>(made: Result<T, E>) -> Result<T, Grade> {
    made.map_err(|e| Grade::Crashed(format!("setup: {e}")))
}

/// What a closed outline (in a plane through the axis: distance from it, height along it, as
/// [`crate::scene::Scene::outlined`] takes it) sweeps turning about the vertical line through
/// `centre` (x, y): the revolve of the editor through `angle` degrees, from the half-plane at
/// `from` degrees about that line (right-handed about +z, from +x).
pub fn turned_through(
    centre: [f64; 2],
    start: [f64; 2],
    pieces: &[(Piece, [f64; 2])],
    from: f64,
    angle: f64,
) -> Built {
    let made = revolve(start, pieces, angle).map_err(|why| Grade::Refused(format!("{why:#}")))?;
    let middle = if angle < 360.0 {
        from + angle / 2.0
    } else {
        from
    };
    let turn = rotation_z(middle.to_radians());
    given(made.moved(&|p| turn * p + Point3::new(centre[0], centre[1], 0.0)))
}

/// The revolve about the z axis of the outline drawn in the half-plane y = 0, x ≥ 0, through
/// `angle` degrees, half of it to either side of that half-plane.
fn revolve(start: [f64; 2], pieces: &[(Piece, [f64; 2])], angle: f64) -> anyhow::Result<Solid> {
    let mut b = Standalone::new();
    let id = "turned".to_owned();
    // The sketch's plane is the xz plane, its x along x and its y along z: turned about its y
    // axis.
    let pose = Pose::from_rotation_translation(
        DQuat::from_rotation_x(std::f64::consts::FRAC_PI_2),
        Point3::ZERO,
    );
    b.world.datums.insert(
        format!("{id}-frame"),
        Datum::Frame(DatumFrame::from_pose(pose)?),
    );
    let mut sketch = Sketch::new(format!("{id}-sketch"));
    sketch.args.plane = Some(Reference::frame_axis(format!("{id}-frame"), Axis::Z));
    let first = sketch.args.add_point(Point2::from_array(start));
    let mut from = first;
    for (k, (piece, to)) in pieces.iter().enumerate() {
        let to = if k + 1 == pieces.len() {
            first
        } else {
            sketch.args.add_point(Point2::from_array(*to))
        };
        match piece {
            Piece::Line => {
                sketch.args.add_line(from, to);
            }
            Piece::Arc { center, clockwise } => {
                let center = sketch.args.add_point(Point2::from_array(*center));
                let (start, end) = if *clockwise { (to, from) } else { (from, to) };
                sketch.args.add(Shape::Arc { center, start, end });
            }
            Piece::Spline {
                between,
                degree,
                knots,
                weights,
            } => {
                let mut control = vec![from];
                for p in between {
                    control.push(sketch.args.add_point(Point2::from_array(*p)));
                }
                control.push(to);
                sketch.args.add(Shape::Spline {
                    control,
                    degree: *degree,
                    knots: knots.clone(),
                    weights: weights.clone(),
                });
            }
        }
        from = to;
    }
    let origin = sketch.args.add_point(Point2::ZERO);
    let v_axis = sketch.args.add_rotation_axis(origin, Point2::Y);
    sketch.apply(&mut b)?;
    let mut op = Revolve::of(id.clone(), Some(format!("{id}-sketch")), false);
    op.args.axis = Some(workpiece_core::Source::Datum(format!("{id}-sketch/e{v_axis}")).into());
    op.args.combine = workpiece_shape::Combine::NewBody;
    op.args.angle = Measure::new(angle);
    // Half to either side of the sketch: the same whichever way the revolve turns.
    op.args.symmetric = angle < 360.0;
    op.apply(&mut b)?;
    let body = b
        .world
        .topo
        .resolve(&id)
        .ok_or_else(|| anyhow::anyhow!("no body {id}"))?;
    Ok(read(&b.world.topo, body)?)
}

/// The straight sides of the closed polygon through `corners`.
pub fn polygon3(corners: &[Point3]) -> Result<Vec<Curve3>, Grade> {
    let n = corners.len();
    (0..n)
        .map(|k| given(Curve3::line(corners[k], corners[(k + 1) % n])))
        .collect()
}

/// The part of the flat polygon `corners` where `f` is at least nothing (`f` linear).
pub fn clipped(corners: &[Point3], f: impl Fn(Point3) -> f64) -> Vec<Point3> {
    let mut out = Vec::new();
    let n = corners.len();
    for k in 0..n {
        let (a, b) = (corners[k], corners[(k + 1) % n]);
        let (fa, fb) = (f(a), f(b));
        if fa >= 0.0 {
            out.push(a);
        }
        if (fa > 0.0 && fb < 0.0) || (fa < 0.0 && fb > 0.0) {
            out.push(a + (b - a) * (fa / (fa - fb)));
        }
    }
    out
}

/// What the closed outline `outline` (where it is in space) sweeps carried straight along `by`
/// without turning: the kernel's sweep of it along that line.
pub fn slid(id: &str, outline: &[Curve3], by: Point3) -> Built {
    let from = outline[0].point_at(outline[0].domain().0);
    let path = [given(Curve3::line(from, from + by))?];
    let up = if by.normalize().z.abs() > 0.9 {
        Point3::X
    } else {
        Point3::Z
    };
    kernel(along_path(
        id,
        outline,
        &path,
        false,
        Upright::Fixed(up),
        0.0,
        1.0,
    ))
}

/// A turn of `degrees` about the z axis, right-handed, and a rise of `rise` along it.
pub fn screw_of(degrees: f64, rise: f64) -> impl Fn(Point3) -> Point3 {
    let turn = rotation_z(degrees.to_radians());
    move |p| turn * p + Point3::Z * rise
}

/// What the closed flat outline through `corners` (as it is placed) sweeps carried along the screw
/// about the z axis that turns right-handed and rises `lead` a turn (none: a plain turn), from a
/// turn of `from` degrees to one of `to`: see [`screwed_outline`].
pub fn screwed(id: &str, corners: &[Point3], lead: f64, from: f64, to: f64) -> Built {
    screwed_outline(id, &polygon3(corners)?, lead, from, to)
}

/// `curve` carried by the rigid motion `to`.
pub fn moved_curve(curve: &Curve3, to: &dyn Fn(Point3) -> Point3) -> Result<Curve3, Grade> {
    given(Curve3::new(
        curve.degree(),
        curve.knots().to_vec(),
        curve.control_points().iter().map(|p| to(*p)).collect(),
        Some(curve.weights().to_vec()),
    ))
}

/// What the closed flat outline `outline` (as it is placed) sweeps carried along the screw about
/// the z axis that turns right-handed and rises `lead` a turn (none: a plain turn), from a turn of
/// `from` degrees to one of `to`: the kernel's sweep of it along the helix (or arc) a point of it
/// runs along, the outline kept in its place in the path's frame, which the screw carries rigidly
/// with it (its y as nearly up as the path allows).
pub fn screwed_outline(id: &str, outline: &[Curve3], lead: f64, from: f64, to: f64) -> Built {
    let start = screw_of(from, lead * from / 360.0);
    let placed: Vec<Curve3> = outline
        .iter()
        .map(|c| moved_curve(c, &start))
        .collect::<Result<_, _>>()?;
    // The control point farthest from the axis: its helix is the path.
    let far = placed
        .iter()
        .flat_map(|c| c.control_points().iter().copied())
        .fold(Point3::ZERO, |a, p| {
            if p.truncate().length() > a.truncate().length() {
                p
            } else {
                a
            }
        });
    let path = given(helix(
        Point3::ZERO,
        Point3::Z,
        far,
        lead,
        (to - from) / 360.0,
        0.0,
        false,
    ))?;
    kernel(along_path(
        id,
        &placed,
        &[path],
        false,
        Upright::Fixed(Point3::Z),
        0.0,
        1.0,
    ))
}

/// `solid` carried by `to`, a rigid motion.
pub fn placed(solid: &Solid, to: &dyn Fn(Point3) -> Point3) -> Built {
    given(solid.moved(to))
}

/// The part of the ring about the z axis between radii `inner` and `outer`, from height `low`
/// to `high`, at polar angles from `from` to `to` degrees.
pub fn ring_sector(inner: f64, outer: f64, low: f64, high: f64, from: f64, to: f64) -> Built {
    turned_through(
        [0.0, 0.0],
        [inner, low],
        &[
            (Piece::Line, [outer, low]),
            (Piece::Line, [outer, high]),
            (Piece::Line, [inner, high]),
            (Piece::Line, [inner, low]),
        ],
        from,
        to - from,
    )
}

/// The rectangle from (`a`, `b`) to (`c`, `d`) in a plane through an axis, as an outline to turn.
pub fn rectangle(a: f64, b: f64, c: f64, d: f64) -> ([f64; 2], Vec<(Piece, [f64; 2])>) {
    (
        [a, b],
        vec![
            (Piece::Line, [c, b]),
            (Piece::Line, [c, d]),
            (Piece::Line, [a, d]),
            (Piece::Line, [a, b]),
        ],
    )
}

/// The corners of the face of the box about `centre` with edges along `axes`, `half` of its size
/// along each, that faces `sign` (±1) along axis `k`.
pub fn box_face(
    centre: Point3,
    axes: [Point3; 3],
    half: [f64; 3],
    k: usize,
    sign: f64,
) -> Vec<Point3> {
    let (a, b) = ((k + 1) % 3, (k + 2) % 3);
    let at = |i: f64, j: f64| {
        centre + axes[k] * (half[k] * sign) + axes[a] * (half[a] * i) + axes[b] * (half[b] * j)
    };
    vec![at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)]
}

/// What a convex polyhedron slid along `by` without turning passes through, but for itself where
/// it starts: what its faces that lead (outward normal along the slide) sweep, joined. Each face
/// is its corners, and its outward normal.
pub fn led(faces: &[(Vec<Point3>, Point3)], by: Point3) -> Built {
    let mut all: Option<Solid> = None;
    for (k, (corners, normal)) in faces.iter().enumerate() {
        if normal.dot(by) <= 1e-12 {
            continue;
        }
        let prism = slid(&format!("led{k}"), &polygon3(corners)?, by)?;
        all = Some(match all {
            None => prism,
            Some(sofar) => crate::shared::apply(workpiece_boolean::Op::Union, &sofar, &prism)?,
        });
    }
    all.ok_or_else(|| Grade::Crashed("setup: no face leads".into()))
}

/// The six faces of the box about `centre` with edges along `axes`, `half` of its size along
/// each, with their outward normals.
pub fn box_faces(centre: Point3, axes: [Point3; 3], half: [f64; 3]) -> Vec<(Vec<Point3>, Point3)> {
    let mut all = Vec::new();
    for k in 0..3 {
        for sign in [-1.0, 1.0] {
            all.push((box_face(centre, axes, half, k, sign), axes[k] * sign));
        }
    }
    all
}

/// What the convex polyhedron with these faces (corners, outward normal) passes through carried
/// along the screw about the z axis that turns right-handed and rises `lead` a turn, from a turn
/// of `from` degrees to one of `to` (with no lead, turned about it), less itself where it starts: what the part of each face that
/// leads (where the screw moves it outward) sweeps, joined. The screw moves a point p at
/// ẑ × p + ẑ·lead/2π a radian, so the part of a face that leads is where the normal's share of
/// that is at least nothing: a flat cut of it.
pub fn screw_led(faces: &[(Vec<Point3>, Point3)], lead: f64, from: f64, to: f64) -> Built {
    screw_led_onto(None, faces, lead, from, to)
}

/// As [`screw_led`], joined onto `onto` (the solid where it starts, say) one face after another.
pub fn screw_led_onto(
    onto: Option<Solid>,
    faces: &[(Vec<Point3>, Point3)],
    lead: f64,
    from: f64,
    to: f64,
) -> Built {
    let rise = lead / std::f64::consts::TAU;
    let mut all = onto;
    for (k, (corners, n)) in faces.iter().enumerate() {
        let leads = clipped(corners, |p| n.dot(Point3::Z.cross(p) + Point3::Z * rise));
        let area = (1..leads.len().saturating_sub(1))
            .map(|i| {
                (leads[i] - leads[0])
                    .cross(leads[i + 1] - leads[0])
                    .length()
            })
            .sum::<f64>();
        if leads.len() < 3 || area < 1e-9 {
            continue;
        }
        let swept = screwed(&format!("led{k}"), &leads, lead, from, to)?;
        all = Some(match all {
            None => swept,
            Some(sofar) => crate::shared::apply(workpiece_boolean::Op::Union, &sofar, &swept)?,
        });
    }
    all.ok_or_else(|| Grade::Crashed("setup: no face leads".into()))
}

/// The box about `centre` with edges along the square directions `axes`, `half` of its size along
/// each.
pub fn box_along(
    s: &mut crate::scene::Scene,
    centre: Point3,
    axes: [Point3; 3],
    half: [f64; 3],
) -> Built {
    let [a, b, mut c] = axes;
    if a.cross(b).dot(c) < 0.0 {
        c = -c;
    }
    let turn = DQuat::from_mat3(&glam::DMat3::from_cols(a, b, c));
    crate::shared::setup(s.cube(centre.to_array(), half.map(|h| h * 2.0), turn))
}

/// What the closed flat outline through `corners` (as it is placed) sweeps as it turns about the z
/// axis, right-handed, from `from` degrees to `to`, rising `rise(θ)` when it has turned by θ: the
/// kernel's sweep of it along the circle a point of it runs along, turned with the circle's frame
/// (which the turn carries rigidly), its section raised along the frame's y (up) by the rise.
pub fn turned_rising(
    id: &str,
    corners: &[Point3],
    from: f64,
    to: f64,
    rise: &dyn Fn(f64) -> f64,
) -> Built {
    use workpiece_shape::swept::carried;
    let start = rotation_z(from.to_radians());
    let placed: Vec<Point3> = corners.iter().map(|p| start * *p).collect();
    let middle = placed.iter().copied().sum::<Point3>() / placed.len() as f64;
    let origin = Point3::new(middle.x, middle.y, 0.0);
    let path = given(helix(
        Point3::ZERO,
        Point3::Z,
        origin,
        0.0,
        (to - from) / 360.0,
        0.0,
        false,
    ))?;
    let (a, _) = path.domain();
    let along = path.derivative_at(a).1.normalize();
    let (x, y) = (Point3::Z.cross(along), Point3::Z);
    let n = placed.len();
    let sides = vec![(1, vec![0.0, 0.0, 1.0, 1.0], 2); n];
    let local: Vec<Point3> = placed
        .iter()
        .map(|p| {
            let d = *p - origin;
            Point3::new(d.dot(x), d.dot(y), d.dot(along))
        })
        .collect();
    let base = rise(from);
    let at = |share: f64| -> Vec<(Point3, f64)> {
        let up = Point3::Y * (rise(from + (to - from) * share) - base);
        (0..n)
            .flat_map(|k| [(local[k] + up, 1.0), (local[(k + 1) % n] + up, 1.0)])
            .collect()
    };
    let size = origin.length() * 2.0 + (rise(to) - base).abs();
    kernel(carried(
        id,
        &sides,
        &at,
        &path,
        path.domain(),
        (0.0, 1.0),
        Upright::Fixed(Point3::Z),
        size,
        false,
    ))
}

/// A thread's ridge about the z axis: the section `section` (distance from the axis, height, in
/// the half-plane through +x) carried along the screw that turns right-handed and rises `lead` a
/// turn, as far as it takes to fill every half-plane from the height `low` to `high`, and cut
/// square at both by the cylinder of radius `reach` between them.
pub fn thread_ridge(
    s: &mut crate::scene::Scene,
    id: &str,
    section: &[[f64; 2]],
    lead: f64,
    (low, high): (f64, f64),
    reach: f64,
) -> Built {
    let (bottom, top) = section
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p[1]), hi.max(p[1]))
        });
    // (A turn more at each end: every half-plane is filled past both heights.)
    let from = ((low - top) / lead - 1.0) * 360.0;
    let to = ((high - bottom) / lead + 1.0) * 360.0;
    let corners: Vec<Point3> = section
        .iter()
        .map(|p| Point3::new(p[0], 0.0, p[1]))
        .collect();
    let ridge = screwed(id, &corners, lead, from, to)?;
    let band = crate::shared::rod(s, 2, [0.0, 0.0], low, high, reach, 0.0)?;
    crate::shared::apply(workpiece_boolean::Op::Intersect, &ridge, &band)
}

/// The oriented line of a torus tumble, through q = (0, h cos ℓ, h sin ℓ) along
/// u = (cos α, sin α cos ℓ, sin α sin ℓ), from ℓ, α (degrees) and h.
pub fn tumble_line(l: f64, a: f64, h: f64) -> (Point3, Point3) {
    let (l, a) = (l.to_radians(), a.to_radians());
    (
        Point3::new(0.0, h * l.cos(), h * l.sin()),
        Point3::new(a.cos(), a.sin() * l.cos(), a.sin() * l.sin()),
    )
}

/// Everything the torus of radii 1 and `minor` about the vertical line through `centre` passes
/// through as it tumbles: at each roll t from `from` to `to` (degrees), turned by `rate`·t about
/// the vertical line through (2, 0, 0) and then by `sign`·t about the line `line`.
pub fn tumbled_torus(
    s: &mut crate::scene::Scene,
    centre: [f64; 3],
    minor: f64,
    rate: f64,
    line: (Point3, Point3),
    sign: f64,
    (from, to): (f64, f64),
) -> Built {
    use workpiece_shape::moved::{Motion, passed};
    let ring = crate::shared::torus(s, 1.0, minor, 0.0)?;
    let ring = placed(&ring, &|p| p + Point3::from_array(centre))?;
    let (from, to) = (from.to_radians(), to.to_radians());
    let tumble = Motion::Both(
        Box::new(Motion::turn(
            Point3::new(2.0, 0.0, 0.0),
            Point3::Z,
            rate * from,
            rate * to,
        )),
        Box::new(Motion::turn(line.0, line.1, sign * from, sign * to)),
    );
    kernel(passed(&ring, &tumble, "tumbled"))
}

/// Everything `tool` passes through as it turns rigidly about the z axis, right-handed, from a turn
/// of `from` degrees to one of `to`: the kernel's sweep of the solid.
pub fn swung(tool: &Solid, from: f64, to: f64, id: &str) -> Built {
    let turn = workpiece_shape::moved::Motion::turn(
        Point3::ZERO,
        Point3::Z,
        from.to_radians(),
        to.to_radians(),
    );
    kernel(workpiece_shape::moved::passed(tool, &turn, id))
}

/// Everything `tool` passes through as it slides without turning along `by`: the kernel's sweep of
/// the solid.
pub fn pushed(tool: &Solid, by: Point3, id: &str) -> Built {
    let slide = workpiece_shape::moved::Motion::Slide { by };
    kernel(workpiece_shape::moved::passed(tool, &slide, id))
}
