//! An M6 hex nut: the hexagon 10 across its flats, its corners on the x axis and every 60°, from
//! z = 0 to 5.2, bored at radius 3, joined to its internal thread of pitch 1, right-handed, of the
//! metric basic profile (its ridge from the bore in to r₁ = 3 − 5√3/16, 1/4 + (ρ − r₁)·2/√3 along
//! the axis at radius ρ, centred on z = k + φ/2π), carried along the screw by the kernel's helical
//! sweep and kept between the faces; both ends countersunk at 120° to radius 3.24 at the face.
use crate::solids::*;

const HEIGHT: f64 = 5.2;
const PITCH: f64 = 1.0;
const BORE: f64 = 3.0;
const SINK: f64 = 3.24;

/// The thread's ridge: its trapezoid in the half-plane y = 0 centred on z = −1, reaching 0.05 past
/// the bore into the wall, carried along the screw a turn past each face, kept between the faces.
fn ridge() -> R<Body> {
    let minor = BORE - 5.0 / 16.0 * 3f64.sqrt() * PITCH;
    let base = BORE + 0.05 * PITCH;
    let w = |r: f64| PITCH / 4.0 + (r - minor) * 2.0 / 3f64.sqrt();
    let z = -PITCH;
    let section = polygon(&[(base, z - w(base) / 2.0), (minor, z - w(minor) / 2.0), (minor, z + w(minor) / 2.0), (base, z + w(base) / 2.0)]);
    let turns = (HEIGHT + 2.0 * PITCH) / PITCH;
    let swept = solidcraft_kernel::sweep_helix(&xz(), &section, Vec3::ZERO, Vec3::Z, PITCH, turns)?;
    common(&swept, &zcyl(0.0, 0.0, base + 1.0, 0.0, HEIGHT)?)
}

/// The 120° countersink at the face z = `face_z`, opening away from the nut along `out` (±1): the
/// cone turned about the axis from its apex, SINK in radius at the face, reaching 1 past it.
fn countersink(face_z: f64, out: f64) -> R<Body> {
    let t = 3f64.sqrt();
    let apex = face_z - out * SINK / t;
    revolve_z(polygon(&[(0.0, apex), (SINK + t, face_z + out), (0.0, face_z + out)]), 360.0)
}

pub fn build() -> R<Body> {
    let rc = 10.0 / 3f64.sqrt();
    let corners: Vec<(f64, f64)> = (0..6).map(|i| f64::from(i) * std::f64::consts::PI / 3.0).map(|a| (rc * a.cos(), rc * a.sin())).collect();
    let level = Plane { origin: Vec3::ZERO, x: Vec3::X, y: Vec3::Y };
    let body = extrude(&level, polygon(&corners), 0.0, HEIGHT)?;
    let mut nut = cut(&body, &zcyl(0.0, 0.0, BORE, -1.0, HEIGHT + 1.0)?)?;
    nut = union(&nut, &ridge()?)?;
    for (face_z, out) in [(HEIGHT, 1.0), (0.0, -1.0)] {
        nut = cut(&nut, &countersink(face_z, out)?)?;
    }
    Ok(nut)
}
