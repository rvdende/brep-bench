//! A bevel gear blank with one tooth space cut by a pinion tooth on a shaft 12 from the gear's,
//! turning in mesh.
use springrep::boolean::difference;
use springrep::math::{Point3, Vec3};
use springrep::sweep::{Motion, solid};
use springrep::topo::Brep;

use crate::cases::swept::straight_bevel_gear_cut_by_its_pinion::{blank, tooth};
use crate::shared::e;
use crate::shared::swept::{deg, v3};

pub fn build() -> Result<Brep, String> {
    let blank = blank()?;
    // The straight bevel case's tooth, turned about the z axis to where the pinion's axis can
    // carry it: sin φ = 24/(75 − 5√5).
    let phi = (24.0 / (75.0 - 5.0 * 5f64.sqrt())).asin();
    let tooth = tooth(phi)?;
    // Seen from the blank the tooth is turned by t about the pinion's axis (through (0, 12, 0)
    // along x), then carried by 7t/15 about the gear's (z), as t runs from −70° to 70°.
    let mesh = Motion::Then(
        Box::new(Motion::Turn {
            origin: v3(0.0, 12.0, 0.0),
            axis: Vec3::X,
            from: deg(-70.0),
            to: deg(70.0),
        }),
        Box::new(Motion::Turn {
            origin: Point3::ZERO,
            axis: Vec3::Z,
            from: deg(-70.0 * 7.0 / 15.0),
            to: deg(70.0 * 7.0 / 15.0),
        }),
    );
    let space = solid(&tooth, &mesh, "space").map_err(e)?;
    difference(&blank, &space).map_err(e)
}
