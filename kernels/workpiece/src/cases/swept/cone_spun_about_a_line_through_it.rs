//! The solid a cone fills as it is spun partway about a line that crosses its axis aslant, inside
//! it.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::Motion;

pub fn build(s: &mut Scene) -> Built {
    swept_whole(&cone_on_w(s, 1.0)?, &spin(), "spun")
}

/// The cone along w = (cos 30°, 0, sin 30°), its point at −2w, opening at 50° to its base at +5w,
/// all `scale` times as large.
pub fn cone_on_w(s: &mut Scene, scale: f64) -> Built {
    // (Its seam turned off the plane y = 0 it is symmetric about, which the contact runs down to
    // its point in.)
    let (tip, base, radius) = (-2.0 * scale, 5.0 * scale, 7.0 * scale * 25f64.to_radians().tan());
    let made = setup(s.turned(
        [0.0, 0.0, tip],
        upright() * rotation_y(1.0),
        &[[0.0, 0.0], [radius, base - tip], [0.0, base - tip]],
        None,
        None,
    ))?;
    // The z axis turned to w: about y by 60°.
    let to_w = rotation_y(60f64.to_radians());
    placed(&made, &|p| to_w * p)
}

/// The turn by 150° about the z axis.
pub fn spin() -> Motion {
    Motion::turn(Point3::ZERO, Point3::Z, 0.0, 150f64.to_radians())
}
