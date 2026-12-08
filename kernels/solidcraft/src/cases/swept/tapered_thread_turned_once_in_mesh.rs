//! Refused, as the spiroid is. Seen from the gear the tapered thread turns about the worm's axis
//! while that axis turns about the gear's, and the walls it sweeps are the envelope of its conical
//! flanks over that motion. solidcraft-kernel has no sweep of a solid under this motion (solidcore's
//! swept volume takes a slide, a turn or a screw, one at a time) and no envelope, and its sweeps of a
//! profile follow a line, a screw, a revolve or a path's own frame, none of which is this motion; an
//! envelope computed here would be geometry made outside the kernel.
use crate::Refusal;
use crate::solids::Body;

pub fn build() -> Result<Body, Refusal> {
    Err("no layer (solidcraft-kernel, solidcore-ops, solidcore) has an envelope, and the swept volume of a solid \
         takes one slide, turn or screw, not two turns about skew axes at once: the walls are \
         the envelope of the tapered worm's thread under that motion, which no sweep of a \
         profile along a line, a screw, a revolve or a path makes"
        .into())
}
