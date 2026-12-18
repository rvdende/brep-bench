//! An M6 hex nut: the hexagon 10 across its flats (corners on the x axis and every 60°), 5.2
//! thick, bored at radius 3, its internal thread's ridge (pitch 1, the metric basic profile,
//! right-handed, centred on z = k + φ/2π, from the wall to the minor radius r₁ = 3 − 5√3/16) cut
//! off by its faces, both ends of the bore countersunk at 120° to radius 3.24.
use crate::bench::{common, cone, cut, cut_each, cylinder, extrude, p3, union, v3};
use crate::shared::thread::screwed_trapezoid;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Loop, Plane, Profile};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let (h, bore) = (5.2, 3.0);
    let minor = bore - 5.0 * 3f64.sqrt() / 16.0;
    let corner = 10.0 / 3f64.sqrt();
    let hex: Vec<[f64; 2]> = (0..6)
        .map(|i| {
            let a = (i as f64 * 60.0f64).to_radians();
            [corner * a.cos(), corner * a.sin()]
        })
        .collect();
    let nut = extrude(k, &Profile::of(Plane::xy(0.0), vec![Loop::polygon(&hex)]), h)?;
    let hole = cylinder(k, p3(0.0, 0.0, -1.0), v3(0.0, 0.0, 1.0), bore, h + 2.0)?;
    let nut = cut(k, nut, hole)?;
    // At the wall 7/8 wide, at the crest 1/4: from its centre at z = −1, eight turns.
    let thread = screwed_trapezoid(k, 1.0, [(bore, 7.0 / 16.0), (minor, 1.0 / 8.0)], -1.0, 8.0)?;
    let span = cylinder(k, p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), bore + 0.5, h)?;
    let thread = common(k, thread, span)?;
    let nut = union(k, nut, thread)?;
    // The countersinks: cones of half-angle 60° from their apices on the axis, through radius
    // 3.24 at the faces, run on a little past them.
    let (r, run) = (3.24, 1.0);
    let depth = r / 3f64.sqrt();
    let len = depth + run;
    let top = cone(k, p3(0.0, 0.0, h - depth), v3(0.0, 0.0, 1.0), 0.0, len * 3f64.sqrt(), len)?;
    let bottom = cone(k, p3(0.0, 0.0, depth), v3(0.0, 0.0, -1.0), 0.0, len * 3f64.sqrt(), len)?;
    cut_each(k, nut, &[top, bottom])
}
