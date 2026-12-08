//! The solid the torus about (3, 0, 2) (radii 1 and 0.5) fills as it turns by t/4 about the
//! upright line through (2, 0, 0) and by −t about the line through (0, 0.5, 0.5) along x, for t
//! from −75° to 75°: the torus swept under the two turns at once (`Motion::Then`).
use springrep::topo::Brep;

use crate::shared::swept::{deg, tumbled, tumbling, v3};

pub fn build() -> Result<Brep, String> {
    tumbled(v3(3.0, 0.0, 2.0), 0.5, &tumbling(deg(-75.0), deg(75.0)))
}
