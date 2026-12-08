//! The solid the torus about (3, 0, 2) (radii 1 and 0.16) fills as it tumbles about two skew
//! axes, for t from −90° to 90°: turned by 0.375 t about the upright line through (2, 0, 0), then
//! by −t about the line through (0, h cos 30°, h sin 30°) along (cos 20°, sin 20° cos 30°,
//! sin 20° sin 30°), h = 0.7071, swept under the two turns at once (`Motion::Then`).
use springrep::topo::Brep;

use crate::shared::swept::{deg, tumble, tumbled, v3};

pub fn build() -> Result<Brep, String> {
    let motion = tumble(
        0.375,
        -1.0,
        (deg(30.0), deg(20.0), 0.7071),
        deg(-90.0),
        deg(90.0),
    );
    tumbled(v3(3.0, 0.0, 2.0), 0.16, &motion)
}
