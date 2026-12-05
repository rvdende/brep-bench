//! An M6 hex nut on the z axis: the hexagon 10 across its flats from z = 0 to 5.2, bored at radius
//! 3, its internal thread of pitch 1 (the metric basic profile, right-handed) joined to the bore's
//! wall, and both ends countersunk at 120° to radius 3.24.
use crate::sketch::polygon;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, kept, prism, revolve, screwed};
use cad_kernel::geom::V;
use cad_kernel::topo::Brep;
use std::f64::consts::{PI, TAU};

const HEIGHT: f64 = 5.2;
const PITCH: f64 = 1.;
const BORE: f64 = 3.;
const SINK: f64 = 3.24;

/// The thread's ridge between the nut's faces: its trapezoid in the half-plane y = 0, x > 0,
/// centred on z = −1 (the heights k + φ/2π there), screwed a turn past each face and cut to them.
/// It reaches 0.1 past the bore into the wall, so that the join does not meet it face to face.
fn ridge() -> Result<Brep, String> {
    let minor = BORE - 5. / 16. * 3f64.sqrt() * PITCH;
    let base = BORE + 0.1 * PITCH;
    let w = |r: f64| PITCH / 4. + (r - minor) * 2. / 3f64.sqrt();
    let z = -PITCH;
    let section = polygon(&[[base, 0., z - w(base) / 2.], [minor, 0., z - w(minor) / 2.],
                            [minor, 0., z + w(minor) / 2.], [base, 0., z + w(base) / 2.]]);
    let turns = (HEIGHT + 2. * PITCH) / PITCH;
    let ridge = screwed(&section, [0.; 3], [0., 0., 1.], TAU * turns, PITCH * turns)?;
    let ridge = kept(&ridge, [0., 0., 0.], [0., 0., 1.], 0.)?;
    Ok(kept(&ridge, [0., 0., HEIGHT], [0., 0., -1.], 0.)?)
}

/// The 120° countersink at the face z = `face`, opening away from the nut (`out`, ±1): the cone
/// of radius `SINK` at the face, its apex on the axis, as a solid reaching 1 past the face.
fn countersink(face: f64, out: f64) -> Result<Brep, String> {
    let t = (PI / 3.).tan();
    let at = |r: f64, z: f64| -> V { [r, 0., face + out * z] };
    let mut section = vec![at(0., 1.), at(SINK + t, 1.), at(0., -SINK / t)];
    if out < 0. { section.reverse(); }
    Ok(revolve(&polygon(&section), [0.; 3], [0., 0., 1.], TAU)?)
}

pub fn build() -> Result<Brep, String> {
    let rc = 10. / 3f64.sqrt();
    let hexagon: Vec<V> = (0..6).map(|i| { let a = PI / 3. * i as f64; [rc * a.cos(), rc * a.sin(), 0.] }).collect();
    let body = prism(&polygon(&hexagon), 0., HEIGHT)?;
    // the bore, its drill past both faces
    let drill = prism(&disc([0., 0., -1.], [0., 0., 1.], BORE), 0., HEIGHT + 2.)?;
    let mut nut = combined(&body, &drill, Op::Cut, 0.)?;
    nut = combined(&nut, &ridge()?, Op::Union, 0.)?;
    for (face, out) in [(HEIGHT, 1.), (0., -1.)] {
        nut = combined(&nut, &countersink(face, out)?, Op::Cut, 0.)?;
    }
    Ok(nut)
}
