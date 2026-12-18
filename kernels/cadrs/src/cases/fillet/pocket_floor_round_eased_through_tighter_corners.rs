//! A block (80 by 80 by 16) with a pocket cut 10 into its top (the square from (−25, −25) to
//! (25, 25), its corners rounded to radius 4), the rim of the pocket's floor rounded with a radius
//! that varies along it: 6 at the middle of each side, falling linearly to the corners' own 4 at
//! each end of the side, and 4 all round each corner.
//!
//! The block is a rectangle extruded; the pocket its rounded outline on the plane z = 6 extruded
//! 10, cut away; then one variable Fillet of the eight edges of the floor's rim, each side's law
//! 4 at its ends and 6 at its middle, each corner's 4 throughout.
use crate::bench::{block, cut, extrude, p3};
use crate::shared::fillet::{edges_at_height, fillet_variable, rounded_polygon};
use crate::Refusal;
use cadrs_kernel::{BodyId, CurveKind, DefaultKernel, FilletLaw, Kernel, Loop, Plane, Profile};

/// The corners' radius, and the round's at the middle of each side.
const CORNER: f64 = 4.0;
const MIDDLE: f64 = 6.0;

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let b = block(k, p3(-40.0, -40.0, 0.0), p3(40.0, 40.0, 16.0))?;
    let outline = rounded_polygon(&[(-25.0, -25.0), (25.0, -25.0), (25.0, 25.0), (-25.0, 25.0)], &[CORNER; 4]);
    let pocket = extrude(k, &Profile::of(Plane::xy(6.0), vec![Loop::new(outline)]), 10.0)?;
    let cut = cut(k, b, pocket)?;
    let rim = edges_at_height(k, cut, 6.0)?;
    let edges = k.edges(cut)?;
    let laws: Vec<FilletLaw> = rim
        .into_iter()
        .map(|edge| {
            let straight = edges.iter().any(|e| e.id == edge && e.curve == CurveKind::Line);
            let radii = if straight {
                vec![(0.0, CORNER), (0.5, MIDDLE), (1.0, CORNER)]
            } else {
                vec![(0.0, CORNER), (1.0, CORNER)]
            };
            FilletLaw { edge, radii, by_length: false }
        })
        .collect();
    fillet_variable(k, cut, &laws)
}
