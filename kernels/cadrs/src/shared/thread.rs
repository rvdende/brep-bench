//! A metric thread's ridge: its basic profile's trapezoid in the half-plane y = 0, screwed about
//! the z axis (cadrs's Screw feature).
use crate::bench::revolve;
use crate::shared::swept::z_axis;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Kernel, Loop, Plane, Profile, ScrewSpec};
use std::f64::consts::TAU;

/// The solid turned about the z axis from `outline` (points (ρ, z) in the half-plane y = 0).
pub fn turned_outline(k: &mut DefaultKernel, outline: &[[f64; 2]]) -> Result<BodyId, Refusal> {
    let p = Profile::of(Plane::xz(0.0), vec![Loop::polygon(outline)]);
    revolve(k, &p, z_axis(), None)
}

/// The ridge of the metric basic profile of `pitch` whose crest is on the radius `major` and root
/// on `minor` (an external thread), centred at height `z0` in the half-plane φ = 0 and rising a
/// pitch a turn (right-handed), turned through `turns`: at a radius ρ it spans
/// pitch/8 + (major − ρ)·2/√3.
pub fn ridge(
    k: &mut DefaultKernel,
    pitch: f64,
    major: f64,
    minor: f64,
    z0: f64,
    turns: f64,
) -> Result<BodyId, Refusal> {
    let crest = pitch / 16.0;
    let root = crest + (major - minor) / 3f64.sqrt();
    screwed_trapezoid(k, pitch, [(minor, root), (major, crest)], z0, turns)
}

/// A ridge whose section is the trapezoid between the radii `ends[0].0` and `ends[1].0`, of half
/// widths `ends[0].1` and `ends[1].1` there along the axis, centred at height `z0` in the
/// half-plane φ = 0, rising a pitch a turn (right-handed), turned through `turns`.
pub fn screwed_trapezoid(
    k: &mut DefaultKernel,
    pitch: f64,
    ends: [(f64, f64); 2],
    z0: f64,
    turns: f64,
) -> Result<BodyId, Refusal> {
    let [(ra, ha), (rb, hb)] = ends;
    let trapezoid = Loop::polygon(&[[ra, z0 - ha], [rb, z0 - hb], [rb, z0 + hb], [ra, z0 + ha]]);
    let p = Profile::of(Plane::xz(0.0), vec![trapezoid]);
    let spec = ScrewSpec { axis: z_axis(), rise: pitch / TAU, angle: turns * TAU };
    Ok(k.screw(&p, &spec)?.first()?)
}
