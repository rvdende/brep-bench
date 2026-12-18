//! A flat cone (base the disc of radius 6.5 at z = 0, apex (0, 0, 3.5)) whose foot, the rim at
//! z = 0, is rounded to radius 0.15, then the round deleted: the base and side run on to meet
//! again, the cone as it was.
//!
//! The cone is cadrs's cone primitive; the rim is filleted, and the round deleted by cadrs's
//! Delete Face, picked by its point midway between its contacts.
use crate::bench::{cone, p3, v3};
use crate::shared::edit::deleted;
use crate::shared::fillet::fillet;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Pick};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let c = cone(k, p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), 6.5, 0.0, 3.5)?;
    let rim = k.edge_at(c, p3(6.5, 0.0, 0.0))?;
    let r = 0.15;
    let rounded = fillet(k, c, &[rim], r)?;
    // The tube's centre circle, and the round's point between its contacts: from the centre along
    // the bisector of the base's normal (0, 0, −1) and the side's (3.5, 0, 6.5)/|…|.
    let big = 6.5 - r * (6.5 + 54.5f64.sqrt()) / 3.5;
    let side = v3(3.5, 0.0, 6.5).normalize();
    let mid = (side + v3(0.0, 0.0, -1.0)).normalize();
    let at = p3(big, 0.0, r) + mid * r;
    let round = k.faces_at(rounded, &[at])?;
    deleted(k, rounded, &round)
}
