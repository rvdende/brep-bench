//! A short tapered worm thread turned once in mesh: the spiroid's worm thread on the cone of radius
//! 6 + x·tan 5° about the line through (0, 30, 6) along x, cut to x = 30..40, turned once about
//! that line while it turns a thirtieth as far back about the z axis, swept whole.
//!
//! The thread is carried onto itself by the conical screw that turns it by φ about its axis while
//! moving it φ along the axis and φ·tan 5° outward, for its section by a half-plane through the
//! axis is one trapezoid (four straight sides) moved along x and outward with the half-plane's
//! angle. So it is the loft between two such sections along the conical spirals of their four
//! corners (`Helix::spiral`), each side ruled between two spirals, exactly as its flanks, tips and
//! roots are; long enough to cover the stretch and cut there by a slab. What it passes through is
//! springrep's sweep of a solid (`sweep::solid`) under the two turns one after the other.
//!
//! springrep refuses that sweep: under a motion whose velocity on the body changes as it runs it
//! sweeps only planes, cylinders, cones, extrusions and tori, and the thread's sides are splines.
use std::f64::consts::{PI, TAU};

use springrep::boolean::intersection;
use springrep::loft::{Guide, Section, loft_guided};
use springrep::math::{Vec2, Vec3};
use springrep::profile::Profile;
use springrep::sweep::{Helix, Motion, solid};
use springrep::topo::Brep;

use crate::shared::swept::{boxed, deg, v3};
use crate::shared::{e, frame};

pub fn build() -> Result<Brep, String> {
    solid(&thread(30.0, 40.0)?, &in_mesh(TAU), "mesh").map_err(e)
}

/// The worm's axis, through (0, 30, 6) along x.
const AXIS: [f64; 3] = [0.0, 30.0, 6.0];

/// The worm's thread between `x0` and `x1`: one start of lead 2π, right-handed, on the pitch cone
/// R(x) = 6 + x·tan 5°, its axial section a trapezoid π wide at the cone, 2.5 deep either side of
/// it, its sides 20° from square to the axis.
pub fn thread(x0: f64, x1: f64) -> Result<Brep, String> {
    let axis = Vec3::from_array(AXIS);
    let slope = deg(5.0).tan();
    let pitch = |x: f64| 6.0 + x * slope;
    let flank = deg(20.0).tan();
    // The thread's centre at x = θ, its corners at r − R(x) = ∓2.5, half as wide as the trapezoid
    // at that depth: (along x from the centre, depth).
    let reach = PI / 2.0 + 2.5 * flank;
    let corners = [
        (-reach, -2.5),
        (reach, -2.5),
        (PI / 2.0 - 2.5 * flank, 2.5),
        (-(PI / 2.0 - 2.5 * flank), 2.5),
    ];
    // The centre of the section by the half-plane at angle θ, and the plane's normal, along θ.
    let centre = |theta: f64| {
        let r = pitch(theta);
        axis + v3(theta, r * theta.cos(), r * theta.sin())
    };
    let normal = |theta: f64| v3(0.0, -theta.sin(), theta.cos());
    // The section by the half-plane at angle θ, drawn in (x, r): the frame's origin is the axis's
    // point at x = 0 and its y the half-plane's outward direction.
    let section = |theta: f64| -> Result<Section, String> {
        let n = normal(theta);
        let plane = frame(AXIS, [n.x, n.y, n.z], [1.0, 0.0, 0.0])?;
        let points: Vec<Vec2> = corners
            .iter()
            .map(|&(dx, d)| {
                let x = theta + dx;
                Vec2::new(x, pitch(x) + d)
            })
            .collect();
        let profile = Profile::polygon(&points, &["root", "trailing", "tip", "leading"]);
        Ok(Section::new(profile, plane))
    };
    // A point at x is in the thread only if the thread's centre there lies within `reach` of it,
    // so centres from x0 − reach to x1 + reach cover the stretch. A loft faces each section along
    // the line from the first section's centre to the last's, so the ends are moved out until both
    // planes face along it.
    let faces = |a: f64, b: f64| {
        let Some(along) = (centre(b) - centre(a)).unit() else {
            return false;
        };
        normal(a).dot(along) > 0.1 && normal(b).dot(along) > 0.1
    };
    let (mut from, mut to) = (x0 - reach - 0.1, x1 + reach + 0.1);
    for k in 0..2000 {
        if faces(from, to) {
            break;
        }
        if k % 2 == 0 {
            to += 0.01;
        } else {
            from -= 0.01;
        }
    }
    let screw = Helix {
        origin: axis,
        axis: Vec3::X,
        rise: 1.0,
        sign: 1.0,
    };
    let guides = corners
        .iter()
        .map(|&(dx, d)| {
            let x = from + dx;
            let r = pitch(x) + d;
            let p = axis + v3(x, r * from.cos(), r * from.sin());
            Ok(Guide {
                curve: screw.spiral(p, to - from, slope).map_err(e)?,
                range: (0.0, to - from),
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let long = loft_guided(&[section(from)?, section(to)?], &guides, None, "thread").map_err(e)?;
    let slab = boxed([x0, 10.0, -14.0], [x1, 50.0, 26.0], "slab")?;
    intersection(&long, &slab).map_err(e)
}

/// The worm turned by t about its axis, then by −t/30 about the z axis, t from 0 to `turn`: the
/// worm seen from the gear it meshes with.
pub fn in_mesh(turn: f64) -> Motion {
    Motion::Then(
        Box::new(Motion::Turn {
            origin: Vec3::from_array(AXIS),
            axis: Vec3::X,
            from: 0.0,
            to: turn,
        }),
        Box::new(Motion::Turn {
            origin: v3(0.0, 0.0, 0.0),
            axis: Vec3::Z,
            from: 0.0,
            to: -turn / 30.0,
        }),
    )
}
