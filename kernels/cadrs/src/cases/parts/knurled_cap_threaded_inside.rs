//! A bottle cap: a panel (the disc of radius 14.75 from z = 10.4 to 11.6) over a skirt (the tube
//! from radius 13.85 to 14.75, z = 0 to 10.4), 90 flat-topped knurl teeth round the skirt from
//! z = 1 to 10.2, and an internal thread (pitch 2.7, right-handed, its ridge from the wall at
//! 13.85 to its crest at 12.8, 0.675 wide there, centred on z = 2 + 2.7(k + φ/2π)) from z = 2 to
//! 8.8.
use crate::bench::{common, cylinder, extrude, p3, union, union_each, v3};
use crate::shared::thread::{screwed_trapezoid, turned_outline};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Loop, Plane, Profile};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let (inner, outer, tip) = (13.85, 14.75, 15.05);
    let shell = turned_outline(
        k,
        &[[0.0, 10.4], [inner, 10.4], [inner, 0.0], [outer, 0.0], [outer, 11.6], [0.0, 11.6]],
    )?;
    let pitch = 4f64.to_radians();
    let at = |r: f64, a: f64| [r * a.cos(), r * a.sin()];
    let mut teeth = Vec::new();
    for n in 0..90 {
        let n = n as f64;
        let quad = Loop::polygon(&[
            at(outer, (n + 0.5) * pitch),
            at(tip, (n + 0.625) * pitch),
            at(tip, (n + 0.875) * pitch),
            at(outer, (n + 1.0) * pitch),
        ]);
        teeth.push(extrude(k, &Profile::of(Plane::xy(1.0), vec![quad]), 9.2)?);
    }
    let cap = union_each(k, shell, &teeth)?;
    let (lead, crest) = (2.7, 12.8);
    let wall_half = 0.675 / 2.0 + (inner - crest) / 3f64.sqrt();
    // From its centre at z = −0.7 (k = −1), five turns: past both cuts.
    let thread = screwed_trapezoid(k, lead, [(inner, wall_half), (crest, 0.3375)], -0.7, 5.0)?;
    let span = cylinder(k, p3(0.0, 0.0, 2.0), v3(0.0, 0.0, 1.0), outer, 6.8)?;
    let thread = common(k, thread, span)?;
    union(k, cap, thread)
}
