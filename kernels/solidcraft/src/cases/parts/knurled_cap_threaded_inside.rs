//! A bottle cap on the z axis: the panel, radius 14.75 from z = 10.4 to 11.6, over the skirt from
//! radius 13.85 to 14.75 down to z = 0, turned from its outline; 90 flat-topped teeth out to 15.05
//! round the skirt from z = 1 to 10.2, each on half its pitch, extruded from their level section;
//! and an internal thread of pitch 2.7, right-handed, its ridge from the skirt in to radius 12.8
//! (0.675 + (ρ − 12.8)·2/√3 along the axis at radius ρ, centred on z = 2 + 2.7(k + φ/2π)), carried
//! along the screw by the kernel's helical sweep and kept from z = 2 to 8.8.
use crate::solids::*;
use solidcore_record::Seg2;
use std::f64::consts::TAU;

const INSIDE: f64 = 13.85;
const OUTSIDE: f64 = 14.75;
const HEIGHT: f64 = 11.6;
const PANEL: f64 = 1.2;

/// The skirt's circle with the 90 teeth on every other half pitch, less the circle 0.15 inside the
/// skirt's outside, from z = 1 to 10.2.
fn knurl() -> R<Body> {
    let (teeth, peak) = (90, OUTSIDE + 0.3);
    let step = TAU / f64::from(teeth);
    let at = |r: f64, a: f64| v2(r * a.cos(), r * a.sin());
    let mut segs = Vec::new();
    for n in 0..teeth {
        let a = step * f64::from(n);
        segs.push(Seg2::Arc { center: Vec2::ZERO, radius: OUTSIDE, start: a, sweep: step / 2.0 });
        let tooth = [at(OUTSIDE, a + 0.5 * step), at(peak, a + 0.625 * step), at(peak, a + 0.875 * step), at(OUTSIDE, a + step)];
        for p in tooth.windows(2) {
            segs.push(Seg2::Line { a: p[0], b: p[1] });
        }
    }
    let ring = Region2 { outer: Loop2 { segs }, holes: vec![Loop2::circle(Vec2::ZERO, OUTSIDE - 0.15)] };
    let level = Plane { origin: Vec3::ZERO, x: Vec3::X, y: Vec3::Y };
    extrude(&level, ring, 1.0, HEIGHT - 1.4)
}

/// The ridge's trapezoid in the half-plane y = 0, centred on z = −0.7, reaching 0.25 into the
/// skirt, carried along the screw a turn past each end and kept between z = 2 and 8.8.
fn thread() -> R<Body> {
    let (pitch, crest, z0, z1) = (2.7, INSIDE - 1.05, 2.0, 8.8);
    let base = INSIDE + 0.25;
    let w = |r: f64| pitch / 4.0 + (r - crest) * 2.0 / 3f64.sqrt();
    let z = z0 - pitch;
    let section = polygon(&[(base, z - w(base) / 2.0), (crest, z - w(crest) / 2.0), (crest, z + w(crest) / 2.0), (base, z + w(base) / 2.0)]);
    let turns = (z1 - z0 + 2.0 * pitch) / pitch;
    let ridge = solidcraft_kernel::sweep_helix(&xz(), &section, Vec3::ZERO, Vec3::Z, pitch, turns)?;
    common(&ridge, &zcyl(0.0, 0.0, base + 1.0, z0, z1)?)
}

pub fn build() -> R<Body> {
    let under = HEIGHT - PANEL;
    let shell = revolve_z(polygon(&[(0.0, under), (INSIDE, under), (INSIDE, 0.0), (OUTSIDE, 0.0), (OUTSIDE, HEIGHT), (0.0, HEIGHT)]), 360.0)?;
    let cap = union(&shell, &knurl()?)?;
    union(&cap, &thread()?)
}
