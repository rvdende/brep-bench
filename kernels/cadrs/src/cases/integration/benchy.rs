//! #3DBenchy from measured dimensions and nets (`shared/benchy`), after the construction of
//! next.BREP's runner (`kernels/next.BREP/src/solids/benchy`).
use crate::bench::{cut_each, union, union_each};
use crate::shared::benchy as boat;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    match boat::stage(k) {
        Some(part) => Err(part),
        None => assemble(k),
    }
}

pub fn assemble(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    // The hull with its rails and hawse pads, less its well.
    let hull = boat::shell(k)?;
    let wheelhouse = boat::wheelhouse(k)?;
    let (chimney, flue) = boat::chimney(k)?;
    let (coaming, hold) = boat::hold(k)?;
    let (frames, openings) = boat::openings(k)?;
    let built = union_each(k, hull, &[vec![wheelhouse, chimney, coaming], frames].concat())?;
    let room = boat::cabin_room(k)?;
    let hollow = cut_each(k, built, &[vec![room, flue, hold], openings].concat())?;
    let fittings = boat::fittings(k)?;
    let fitted = union_each(k, hollow, &fittings)?;
    let engravings = boat::engravings(k)?;
    let lettered = cut_each(k, fitted, &engravings)?;
    let plaque = boat::plaque(k)?;
    let boat = union(k, lettered, plaque)?;
    boat::stern_base_round(k, boat)
}
