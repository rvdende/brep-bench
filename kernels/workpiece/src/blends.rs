//! Helpers the chamfer and fillet cases share.

use crate::Grade;
use crate::shared::{Built, blended, faces_at, first_face, flat, hand, made, near};
use workpiece_boolean::Solid;
use workpiece_core::math::{Point2, Point3};
use workpiece_shape::BlendShape;

/// `solid` stretched along x, y and z about the origin.
pub fn stretched(solid: &Solid, by: [f64; 3]) -> Built {
    let most = by.into_iter().fold(1.0, f64::max);
    made(solid.mapped(&|p| p * Point3::from_array(by), false, most))
}

/// The prism the outline `outline` (in the xy plane) makes carried
/// straight up the z axis from `from` to `to`.
pub fn prism(outline: hand::Sided, from: f64, to: f64, size: f64) -> Built {
    let points = outline.points;
    crate::shared::carried(
        &outline.sides,
        &|_| points.clone(),
        Point3::new(0.0, 0.0, from),
        Point3::new(0.0, 0.0, to),
        Point3::Y,
        size,
    )
}

/// The closed outline through the straight sides between `corners`.
pub fn polygon(corners: &[[f64; 2]]) -> hand::Sided {
    let mut outline = hand::Sided::default();
    for k in 0..corners.len() {
        outline.line(
            Point2::from_array(corners[k]),
            Point2::from_array(corners[(k + 1) % corners.len()]),
        );
    }
    outline
}

/// The periodic uniform cubic B-spline on the control polygon `hull`,
/// its spans as Bézier pieces.
pub fn periodic_cubic(hull: &[[f64; 2]]) -> hand::Sided {
    let hull: Vec<Point2> = hull.iter().map(|p| Point2::from_array(*p)).collect();
    let mut outline = hand::Sided::default();
    for k in 0..hull.len() {
        let p: [Point2; 4] = std::array::from_fn(|i| hull[(k + i) % hull.len()]);
        outline.bezier(&[
            (p[0] + p[1] * 4.0 + p[2]) / 6.0,
            (p[1] * 2.0 + p[2]) / 3.0,
            (p[1] + p[2] * 2.0) / 3.0,
            (p[1] + p[2] * 4.0 + p[3]) / 6.0,
        ]);
    }
    outline
}

/// `solid` with `edges` chamfered `on_ball` across the faces on the ball
/// of `radius` about `centre` and `other` across the other face.
pub fn chamfered_by_ball(
    solid: &Solid,
    edges: &[usize],
    (centre, radius): (Point3, f64),
    other: f64,
    on_ball: f64,
) -> Built {
    let balls = faces_at(solid, |p| near(p.distance(centre), radius));
    let shape = |e: usize| -> BlendShape {
        if balls.contains(&first_face(solid, e)) {
            flat(on_ball, other)
        } else {
            flat(other, on_ball)
        }
    };
    if edges.is_empty() {
        return Err(Grade::Crashed("setup: no edge to blend was found".into()));
    }
    let first = shape(edges[0]);
    if edges.iter().all(|&e| shape(e) == first) {
        return blended(solid, edges, &first, true);
    }
    let each: Vec<(usize, BlendShape)> = edges.iter().map(|&e| (e, shape(e))).collect();
    workpiece_shape::blend_each(solid, "blend", &each)
        .map_err(|why| Grade::Refused(format!("{why:#}")))
}

/// `solid` with `edges` chamfered by a distance and an angle: `distance`
/// across the face off the ball of `radius` about `centre`, the chamfer
/// leaving that face at `angle` (degrees) to it until it meets the ball
/// (the kernel's angled chamfer).
pub fn angled_off_ball(
    solid: &Solid,
    edges: &[usize],
    (centre, radius): (Point3, f64),
    distance: f64,
    angle: f64,
) -> Built {
    let balls = faces_at(solid, |p| near(p.distance(centre), radius));
    let shape = |e: usize| -> BlendShape {
        // (Which of the edge's two faces, in the kernel's order, the
        // distance is across and the angle is with.)
        let off = if balls.contains(&first_face(solid, e)) {
            1
        } else {
            0
        };
        BlendShape::Chamfer {
            first: distance,
            second: distance,
            angle: Some((angle.to_radians(), off)),
            until: None,
        }
    };
    if edges.is_empty() {
        return Err(Grade::Crashed("setup: no edge to blend was found".into()));
    }
    let first = shape(edges[0]);
    if edges.iter().all(|&e| shape(e) == first) {
        return blended(solid, edges, &first, true);
    }
    let each: Vec<(usize, BlendShape)> = edges.iter().map(|&e| (e, shape(e))).collect();
    workpiece_shape::blend_each(solid, "blend", &each)
        .map_err(|why| Grade::Refused(format!("{why:#}")))
}

/// The distance of `p` from the z axis.
pub fn rho(p: Point3) -> f64 {
    libm::hypot(p.x, p.y)
}

/// The control points of the bean of `fillet/spline-boss-rim`, in order
/// round it.
pub const BEAN: [[f64; 2]; 8] = [
    [-10.0, -5.0],
    [0.0, -7.0],
    [10.0, -5.0],
    [12.0, 4.0],
    [4.0, 7.0],
    [0.0, 3.0],
    [-4.0, 7.0],
    [-12.0, 4.0],
];

/// A conic blend of fullness `rho`, leaving each face `distance` from
/// the edge.
pub fn conic(distance: f64, rho: f64) -> BlendShape {
    BlendShape::Fillet {
        by: workpiece_shape::By::Distance,
        size: distance,
        until: None,
        section: workpiece_shape::Section::Conic,
        rho,
        second: None,
    }
}

/// The edges of `solid` that lie in the plane z = `z` all along.
pub fn level(solid: &Solid, z: f64) -> Vec<usize> {
    crate::shared::pick(solid, |a, m, b| {
        near(a.z, z) && near(m.z, z) && near(b.z, z)
    })
}

/// The arc of the circle of `radius` about the z axis at the height
/// `z`, from the angle `from` to `to` (radians, less than a whole turn
/// apart), as two rational quadratic pieces.
pub fn arc_about_z(
    radius: f64,
    z: f64,
    from: f64,
    to: f64,
) -> Result<workpiece_core::world::topo::Curve3, Grade> {
    let at = |phi: f64| Point3::new(radius * phi.cos(), radius * phi.sin(), z);
    let w = ((to - from) / 4.0).cos();
    let mid = |a: f64, b: f64| at((a + b) / 2.0) * Point3::new(1.0 / w, 1.0 / w, 1.0);
    let half = (from + to) / 2.0;
    workpiece_core::world::topo::Curve3::new(
        2,
        vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
        vec![at(from), mid(from, half), at(half), mid(half, to), at(to)],
        Some(vec![1.0, w, 1.0, w, 1.0]),
    )
    .map_err(|e| Grade::Crashed(format!("setup: {e}")))
}
