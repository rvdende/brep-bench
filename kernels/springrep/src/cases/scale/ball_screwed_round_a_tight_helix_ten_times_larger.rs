//! `swept/ball-screwed-round-a-tight-helix` ten times larger: a ball of radius 20 screwed two
//! turns along the helix of radius 15 about the z axis rising 30 a turn, from (15, 0, 0).
use springrep::topo::Brep;

use crate::shared::swept::ball_on_a_tight_helix;

pub fn build() -> Result<Brep, String> {
    ball_on_a_tight_helix(10.0, [1., 0., 0.], [0., 0., 1.])
}
