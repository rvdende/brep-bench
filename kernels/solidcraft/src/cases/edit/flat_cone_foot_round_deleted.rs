//! A flat cone on the z axis, its base the disk of radius 6.5 at z = 0 and its apex at
//! (0, 0, 3.5), its foot rounded to radius 0.15; then the round deleted, the base and the side
//! run on until they meet in the rim again.
use crate::shared::edit::{delete_rounds, rounded};
use crate::Refusal;
use solidcore_ops::{make_cone, Body};

pub fn build() -> Result<Body, Refusal> {
    let foot = [0.0, 6.5, 0.0];
    let cone = rounded(&make_cone([0.0; 3], 6.5, 0.0, 3.5)?, &[foot], 0.15)?;
    // the round: the face nearest where the foot's rim was
    delete_rounds(&cone, &[foot])
}
